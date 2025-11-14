use anyhow::Result;
use log::info;
use shared::{
    ActiveUsersReport, ActivityReport, ClientStatsReport, NostrEventBorrowed, PreCursor,
    PubkeyStatsReport, StatObject, async_trait,
};
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Struct containing access to the parsed report data
#[derive(Clone)]
pub struct AllApiStats {
    inner: Arc<RwLock<AllStatsData>>,
}

struct AllStatsData {
    pre_cursor: PreCursor,

    // raw stats objects to be resumed
    pubkey_stats_report: PubkeyStatsReport,
    client_stats_report: ClientStatsReport,
    activity_report: ActivityReport,
    active_users_report: ActiveUsersReport,
    // raw stats objects dumped from the precursor
    // page_rank_report: PageRankReport,
    // followers_report: FollowersReport,
}

impl AllStatsData {
    async fn new(base: &Path) -> Result<Self> {
        info!("Initializing all stats...");

        info!("Loading precursor...");
        let mut pre_cursor = PreCursor::new();
        pre_cursor.load(base).await?;

        info!("Loading pubkey_stats_report...");
        let mut pubkey_stats_report = PubkeyStatsReport::new();
        pubkey_stats_report.load(base).await?;

        info!("Loading client_stats_report...");
        let mut client_stats_report = ClientStatsReport::new();
        client_stats_report.load(base).await?;

        info!("Loading activity_report...");
        let mut activity_report = ActivityReport::new(pre_cursor.clone());
        activity_report.load(base).await?;

        info!("Loading active_users_report...");
        let mut active_users_report = ActiveUsersReport::new(pre_cursor.clone());
        active_users_report.load(base).await?;

        Ok(Self {
            pre_cursor,
            pubkey_stats_report,
            client_stats_report,
            activity_report,
            active_users_report,
        })
    }
}

impl AllApiStats {
    pub async fn new(base: &Path) -> Result<Self> {
        Ok(Self {
            inner: Arc::new(RwLock::new(AllStatsData::new(base).await?)),
        })
    }

    pub async fn pubkey_stats(&self, pk: [u8; 32]) -> Option<HashMap<u64, HashMap<u32, u64>>> {
        let r = self.inner.read().await;
        r.pubkey_stats_report.for_pubkey(pk).cloned()
    }
}

#[async_trait]
impl StatObject for AllStatsData {
    fn name(&self) -> &'static str {
        "all_stats"
    }

    async fn incr(&mut self, ev: &NostrEventBorrowed<'_>) {
        self.pre_cursor.incr(ev).await;
        self.activity_report.incr(ev).await;
        self.client_stats_report.incr(ev).await;
        self.active_users_report.incr(ev).await;
        self.pubkey_stats_report.incr(ev).await;
    }

    async fn save(&mut self, base: &Path) -> Result<()> {
        self.pre_cursor.save(base).await?;
        self.activity_report.save(base).await?;
        self.client_stats_report.save(base).await?;
        self.pubkey_stats_report.save(base).await?;
        self.active_users_report.save(base).await?;
        Ok(())
    }

    async fn load(&mut self, _base: &Path) -> Result<()> {
        // do nothing, loaded externally
        Ok(())
    }
}

impl Display for AllStatsData {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "All stats")
    }
}

#[async_trait]
impl StatObject for AllApiStats {
    fn name(&self) -> &'static str {
        "all_stats"
    }

    async fn incr(&mut self, ev: &NostrEventBorrowed<'_>) {
        let mut inner = self.inner.write().await;
        inner.incr(ev).await;
    }

    async fn save(&mut self, base: &Path) -> Result<()> {
        let mut inner = self.inner.write().await;
        inner.save(base).await
    }

    async fn load(&mut self, base: &Path) -> Result<()> {
        let mut inner = self.inner.write().await;
        inner.load(base).await
    }
}

impl Display for AllApiStats {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "All stats")
    }
}
