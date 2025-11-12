use crate::cors::CORS;
use anyhow::{Result, bail};
use config::Config;
use log::info;
use rocket::fs::FileServer;
use rocket::http::Method;
use rocket::response::Responder;
use rocket::serde::json::Json;
use rocket::shield::Shield;
use rocket::{Request, Rocket, State, routes};
use serde::{Deserialize, Serialize};
use shared::PubkeyStatsReport;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;

mod cors;

#[derive(Deserialize)]
struct Settings {
    #[serde(default = "PathBuf::default")]
    pub data_dir: PathBuf,
}

#[rocket::main]
async fn main() -> Result<()> {
    env_logger::init();

    let builder = Config::builder()
        .add_source(config::File::with_name("config.yaml").required(false))
        .add_source(config::Environment::with_prefix("APP"))
        .build()?;

    let settings: Settings = builder.try_deserialize()?;

    let stats = AllStats::new(&settings.data_dir).await?;
    let fs = FileServer::from(&settings.data_dir);

    let rocket = Rocket::build()
        .manage(settings)
        .manage(stats)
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

    rocket.launch().await?;

    Ok(())
}

/// Struct containing access to the parsed report data
struct AllStats {
    pub pubkey_stats: Arc<RwLock<PubkeyStatsReport>>,
}

impl AllStats {
    pub async fn new(base: &Path) -> Result<Self> {
        info!("Initializing all stats...");
        let pubkey_stats =
            PubkeyStatsReport::from_slice(&tokio::fs::read(&base.join("pubkey_stats.dat")).await?)?;

        info!("Loaded public key stats {}", pubkey_stats);
        Ok(Self {
            pubkey_stats: Arc::new(RwLock::new(pubkey_stats)),
        })
    }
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
    all_stats: &State<AllStats>,
) -> ApiResponse<PerPubkeyStats> {
    let pk_slice: [u8; 32] =
        if let Some(p) = hex::decode(pubkey).ok().and_then(|x| x.try_into().ok()) {
            p
        } else {
            return ApiResponse::Error {
                message: "invalid pubkey".to_string(),
            };
        };

    let stats = all_stats.pubkey_stats.read().await;
    if let Some(s) = stats.for_pubkey(pk_slice) {
        ApiResponse::Json(Json(s.clone()))
    } else {
        ApiResponse::Error {
            message: format!("No stats found for pubkey {}", pubkey),
        }
    }
}
