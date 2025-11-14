use crate::cors::CORS;
use crate::ingest::Ingest;
use crate::stats::AllApiStats;
use anyhow::{Result};
use config::Config;
use nostr_sdk::Client;
use rocket::fs::FileServer;
use rocket::http::Method;
use rocket::response::Responder;
use rocket::serde::json::Json;
use rocket::shield::Shield;
use rocket::{Rocket, State, routes};
use serde::Deserialize;
use shared::StatObject;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration};
use tokio_util::sync::CancellationToken;

mod cors;
mod ingest;
mod stats;

#[derive(Deserialize, Clone)]
struct Settings {
    /// Data directory of reports
    #[serde(default = "PathBuf::default")]
    pub data_dir: PathBuf,

    /// List of relays to pull events from
    #[serde(default = "Vec::new")]
    pub relay: Vec<String>,
}

#[rocket::main]
async fn main() -> Result<()> {
    env_logger::init();

    let builder = Config::builder()
        .add_source(config::File::with_name("config.yaml").required(false))
        .add_source(config::Environment::with_prefix("APP"))
        .build()?;

    let settings: Settings = builder.try_deserialize()?;

    let mut stats = AllApiStats::new(&settings.data_dir).await?;
    let fs = FileServer::from(&settings.data_dir);

    let client = Client::builder().build();
    for r in &settings.relay {
        client.add_relay(r).await?;
    }
    if settings.relay.is_empty() {
        for r in ["wss://relay.snort.social",
            "wss://relay.primal.net",
            "wss://relay.nostr.band",
            "wss://nos.lol",
            "wss://nostr.wine",
            "wss://nostr.bitcoiner.social",
            "wss://nostr.oxtr.dev",
            "wss://offchain.pub/"] {
            client.add_relay(r).await?;
        }
    }
    client.connect().await;

    let rocket = Rocket::build()
        .manage(settings.clone())
        .manage(stats.clone())
        .attach(CORS)
        .attach(Shield::new())
        .mount("/", routes![get_pubkey_stats])
        .mount("/", fs)
        .mount(
            "/",
            vec![rocket::Route::ranked(
                isize::MAX,
                Method::Options,
                "/<catch_all_options_route..>",
                CORS,
            )],
        );

    let ingest = Ingest::new(client, stats.clone());
    let token = CancellationToken::new();
    let t_saver = token.clone();
    let saver = tokio::spawn(async move {
        let mut timer = tokio::time::interval(Duration::from_secs(60));
        loop {
            tokio::select! {
                _ = t_saver.cancelled() => {
                    break;
                }
                _ = timer.tick() => {
                    stats.save(&settings.data_dir).await?;
                }
            }
        }
        Ok::<_, anyhow::Error>(())
    });

    let t_rocket = token.clone();
    let t_ingest = token.clone();
    futures::future::try_join3(
        async move {
            rocket.launch().await?;
            t_rocket.cancel();
            Ok::<(), anyhow::Error>(())
        },
        async move {
            ingest.start(t_ingest).await??;
            Ok(())
        },
        async move {
            saver.await??;
            Ok(())
        },
    )
    .await?;
    Ok(())
}

type PerPubkeyStats = HashMap<u64, HashMap<u32, u64>>;

#[derive(Responder)]
enum ApiResponse<T> {
    #[response(status = 200)]
    Json(Json<T>),
    #[response(status = 500)]
    Error { message: String },
}

#[rocket::get("/api/pubkey_stats/<pubkey>")]
async fn get_pubkey_stats(
    pubkey: &str,
    all_stats: &State<AllApiStats>,
) -> ApiResponse<PerPubkeyStats> {
    let pk_slice: [u8; 32] =
        if let Some(p) = hex::decode(pubkey).ok().and_then(|x| x.try_into().ok()) {
            p
        } else {
            return ApiResponse::Error {
                message: "invalid pubkey".to_string(),
            };
        };

    if let Some(s) = all_stats.pubkey_stats(pk_slice).await {
        ApiResponse::Json(Json(s))
    } else {
        ApiResponse::Error {
            message: format!("No stats found for pubkey {}", pubkey),
        }
    }
}
