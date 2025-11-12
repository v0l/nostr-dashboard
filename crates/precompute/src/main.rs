use anyhow::Result;
use clap::Parser;
use log::{error, info};
use nostr_archive_cursor::NostrCursor;
use shared::{
    ActiveUsersReport, ActivityReport, ClientStatsReport, FollowersReport, PageRankReport,
    PerformanceTracker, PreCursor, PubkeyStatsReport, StatObject,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use thousands::Separable;
use tokio::sync::Mutex;

#[derive(Parser)]
#[command(about, version)]
struct Args {
    /// Input paths to load events from
    #[arg(short, long)]
    pub input: PathBuf,

    /// Output directory to write reports to
    #[arg(short, long, default_value = ".")]
    pub output: PathBuf,

    /// Resume stats by first loading the report.json
    #[arg(short, long, default_value_t = false)]
    pub resume: bool,

    /// Number of files to read in parallel
    #[arg(short, long, default_value_t = 4)]
    pub parallelism: usize,

    /// Enable deduplication checks
    #[arg(long, default_value_t = false)]
    pub dedupe: bool,

    /// Generate precursor file
    #[arg(long, default_value_t = false)]
    pub precursor: bool,

    /// Rebuild PageRank calc
    #[arg(long, default_value_t = false)]
    pub rebuild_pagerank: bool,
}

fn main() -> Result<()> {
    env_logger::init();
    let args = Args::parse();

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(args.parallelism)
        .build()?;

    let mut all_stats: Vec<Box<dyn StatObject>> = vec![];
    if args.precursor {
        all_stats.push(Box::new(PreCursor::new()))
    } else {
        let mut pre_cursor = PreCursor::new();
        info!("Loading precursor...");
        runtime.block_on(async { pre_cursor.load(&args.output).await })?;
        info!("Loaded precursor: {}", pre_cursor);
        if args.rebuild_pagerank {
            pre_cursor.rebuild();
            runtime.block_on(async { pre_cursor.save(&args.output).await })?;
        }
        let pre_cursor = Arc::new(pre_cursor);
        all_stats.push(Box::new(ClientStatsReport::new()));
        all_stats.push(Box::new(PubkeyStatsReport::new()));
        all_stats.push(Box::new(ActivityReport::new(pre_cursor.clone())));
        all_stats.push(Box::new(PageRankReport::new(pre_cursor.clone())));
        all_stats.push(Box::new(FollowersReport::new(pre_cursor.clone())));
        all_stats.push(Box::new(ActiveUsersReport::new(pre_cursor.clone())));
    }

    // Shared stats storage with async mutex
    let thread_stats: Arc<Mutex<Vec<Box<dyn StatObject>>>> = Arc::new(Mutex::new(all_stats));

    // Initialize performance tracker with 1 second report interval (atomics enable lock-free counting)
    let perf_tracker = Arc::new(PerformanceTracker::new(Duration::from_secs(1)));

    let stats_clone = thread_stats.clone();
    let perf_clone = perf_tracker.clone();

    runtime.block_on(async move {
        NostrCursor::new(args.input)
            .with_parallelism(args.parallelism)
            .with_dedupe(args.dedupe)
            .walk_with(move |e| {
                let stats_clone = stats_clone.clone();
                let perf_clone = perf_clone.clone();
                async move {
                    // skip ephemeral
                    if e.kind >= 20_000 && e.kind < 30_000 {
                        return;
                    }
                    // Acquire lock and increment all stats
                    let mut stats = stats_clone.lock().await;
                    for stat in stats.iter_mut() {
                        stat.incr(&e);
                    }
                    drop(stats); // Release lock early

                    // Update performance tracker (lock-free)
                    perf_clone.record_event();

                    if perf_clone.should_report() {
                        perf_clone.report();
                    }
                }
            })
            .await;
    });

    // Print final performance statistics
    perf_tracker.final_report();

    runtime.block_on(async move {
        let mut stats = thread_stats.lock().await;

        for stat in stats.iter_mut() {
            info!("Saving {}: {}", stat.name(), stat);
            if let Err(e) = stat.save(&args.output).await {
                error!("Failed to save statistics {}: {}", stat.name(), e);
            }
        }
        Ok::<(), anyhow::Error>(())
    })?;

    Ok(())
}
