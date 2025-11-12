use anyhow::Result;
use clap::Parser;
use log::{error, info};
use nostr_archive_cursor::JsonFilesDatabase;
use nostr_sdk::prelude::SyncProgress;
use nostr_sdk::{Client, Filter, SyncOptions, Timestamp};
use std::path::PathBuf;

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
    #[arg(long, default_value_t = 60 * 60 * 24 * 90)]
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

    // rebuild index if opening a directory with empty index
    if db.count_keys() == 0
        && let Ok(files) = db.list_files().await
        && !files.is_empty()
    {
        info!("No index found, building...");
        db.rebuild_index().await?;
    }

    let client = Client::builder().build();
    for r in args.relay {
        client.add_relay(r).await?;
    }
    client.connect().await;

    // start sync process
    let (tx, mut rx) = SyncProgress::channel();
    tokio::spawn(async move {
        while let Ok(_) = rx.changed().await {
            let p = rx.borrow();
            info!(
                "Sync progress: {}/{} {:.2}%",
                p.current,
                p.total,
                100.0 * (p.current as f64 / p.total as f64)
            );
        }
    });
    // Calculate time windows starting from current timestamp
    let now = Timestamp::now().as_secs();
    let window_size = args.window_size;
    let max_age = args.max_age;

    let ids = db.list_ids();

    // Calculate number of windows based on max_age
    let num_windows = if max_age > 0 {
        (max_age / window_size) + 1
    } else {
        // If max_age is 0, sync only the current window
        1
    };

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

        let opts = SyncOptions::default().progress(tx.clone());
        let targets = client
            .relays()
            .await
            .into_iter()
            .map(|r| (r.0, (filter_base.clone(), ids.clone())));

        if let Err(e) = client.pool().sync_targeted(targets, &opts).await {
            error!("Failed to sync window {}: {}", window_idx + 1, e);
        } else {
            info!("Window {}/{} complete", window_idx + 1, num_windows);
        }
    }

    info!("Sync complete!");

    Ok(())
}
