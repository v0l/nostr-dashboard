use anyhow::Result;
use clap::Parser;
use indicatif::ProgressBar;
use log::{error, info, warn};
use nostr_archive_cursor::JsonFilesDatabase;
use nostr_sdk::prelude::{NostrDatabase, SyncProgress};
use nostr_sdk::{Client, Filter, RelayPoolNotification, SyncOptions, Timestamp};
use std::path::PathBuf;
use thousands::Separable;

/// Sync data with negentropy to fill in the gaps
#[derive(Parser)]
#[command(about, version)]
struct Args {
    /// Input paths to load events from
    #[arg(short, long)]
    pub input: PathBuf,

    /// Output directory to write reports to
    #[arg(short, long, default_value = ".")]
    pub output: PathBuf,

    /// Number of files to read in parallel
    #[arg(short, long, default_value_t = 4)]
    pub parallelism: usize,

    /// Enable deduplication checks
    #[arg(long, default_value_t = false)]
    pub dedupe: bool,

    /// Time window to use for sync (in seconds)
    #[arg(long, default_value_t = 60 * 60 * 24)]
    pub window_size: u64,

    /// Maximum age to sync backwards (in seconds, 0 = no limit)
    #[arg(long, default_value_t = 60 * 60 * 24 * 365)]
    pub max_age: u64,

    /// Relays to sync from
    #[arg(long, short)]
    pub relay: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    let args = Args::parse();

    info!("Starting sync process...");
    let mut db = JsonFilesDatabase::new(args.input.clone())?;
    info!("Database loaded.");

    // rebuild index if opening a directory with empty index
    if db.is_index_empty()
        && let Ok(files) = db.list_files().await
        && !files.is_empty()
    {
        info!("No index found, building...");
        db.rebuild_index().await?;
    }

    let default_relays = vec![
        "wss://relay.snort.social".to_string(),
        "wss://relay.damus.io".to_string(),
        "wss://nostr.bitcoiner.social".to_string(),
        "wss://nostr.oxtr.dev".to_string(),
        "wss://offchain.pub/".to_string(),
    ];
    let add_relays = if args.relay.is_empty() {
        &default_relays
    } else {
        &args.relay
    };
    let client = Client::builder().build();
    for r in add_relays {
        client.add_relay(r).await?;
    }
    client.connect().await;

    // start sync process
    let (tx, mut rx) = SyncProgress::channel();
    tokio::spawn(async move {
        let px = ProgressBar::no_length();
        while let Ok(_) = rx.changed().await {
            let p = rx.borrow();
            if let Some(l) = px.length()
                && l != p.total
            {
                px.set_length(p.total);
            } else if px.length().is_none() {
                px.set_length(p.total);
            }
            px.set_position(p.current);
        }
    });
    // Calculate time windows starting from current timestamp
    let now = Timestamp::now().as_secs();
    let window_size = args.window_size;
    let max_age = args.max_age;

    // Calculate number of windows based on max_age
    let num_windows = if max_age > 0 {
        (max_age / window_size) + 1
    } else {
        // If max_age is 0, sync only the current window
        1
    };

    let client_sub = client.clone();
    let db_sub = db.clone();
    tokio::spawn(async move {
        let mut notifications = client_sub.notifications();
        while let Ok(msg) = notifications.recv().await {
            match msg {
                RelayPoolNotification::Event { event, .. } => {
                    if let Err(e) = db_sub.save_event(&event).await {
                        error!("Error writing event: {}", e);
                    }
                }
                RelayPoolNotification::Message { .. } => {}
                RelayPoolNotification::Shutdown => {}
            }
        }
    });

    info!(
        "Syncing {} windows of {} seconds each",
        num_windows, window_size
    );

    for window_idx in 0..num_windows {
        let until = now - (window_idx * window_size);
        let since = until.saturating_sub(window_size);

        info!(
            "Syncing window {}/{}: {} to {} (range: {} seconds)",
            window_idx + 1,
            num_windows,
            since,
            until,
            until - since
        );

        let filter_base = Filter::new()
            .since(Timestamp::from(since))
            .until(Timestamp::from(until));

        let ids = db.list_ids(since, until);
        if ids.is_empty() {
            warn!("No ids in database for range, full sync started..")
        } else {
            info!("Have {} events", ids.len().separate_with_commas());
        }
        let opts = SyncOptions::default().progress(tx.clone());
        let targets = client
            .relays()
            .await
            .into_iter()
            .map(|r| (r.0, (filter_base.clone(), ids.clone())));

        match client.pool().sync_targeted(targets, &opts).await {
            Err(e) => error!("Failed to sync window {}: {}", window_idx + 1, e),
            Ok(n) => {
                let received = n.received.len();
                let missing = n.remote.len();
                info!(
                    "Window {}/{} complete, {} events received ({:.2}%), {} errors",
                    window_idx + 1,
                    num_windows,
                    received.separate_with_commas(),
                    100.0 * (received as f64 / missing as f64),
                    n.failed
                        .iter()
                        .map(|(r, e)| format!("{}={}", r, e))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
        }
    }

    info!("Sync complete!");

    Ok(())
}
