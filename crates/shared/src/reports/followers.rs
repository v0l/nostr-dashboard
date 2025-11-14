use crate::{PreCursor, StatObject};
use async_trait::async_trait;
use log::info;
use nostr_archive_cursor::NostrEventBorrowed;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::Path;
use std::time::Instant;
use thousands::Separable;
use tokio::runtime::Handle;

#[derive(Serialize, Deserialize, Debug)]
pub struct FollowersEntry {
    pub pubkey: String,
    pub follower_count: usize,
}

pub struct FollowersReport {
    precursor: PreCursor,
}

impl FollowersReport {
    pub fn new(precursor: PreCursor) -> Self {
        Self { precursor }
    }
}

#[async_trait]
impl StatObject for FollowersReport {
    fn name(&self) -> &'static str {
        "followers"
    }

    async fn incr(&mut self, _ev: &NostrEventBorrowed<'_>) {
        // No incremental processing needed, we just export precursor data
    }

    async fn save(&mut self, base: &Path) -> anyhow::Result<()> {
        let start = Instant::now();
        let path = base.join("followers.json");

        // Get top 10,000 pubkeys by follower count
        let top_entries = self.precursor.top_by_followers(10_000).await;

        let entries: Vec<FollowersEntry> = top_entries
            .into_iter()
            .map(|(pubkey, follower_count)| FollowersEntry {
                pubkey,
                follower_count,
            })
            .collect();

        let json = serde_json::to_string_pretty(&entries)?;
        tokio::fs::write(&path, json).await?;
        info!(
            "Saved {} to {} in {} ms",
            self.name(),
            path.display(),
            start.elapsed().as_millis()
        );
        Ok(())
    }

    async fn load(&mut self, _base: &Path) -> anyhow::Result<()> {
        // Followers report doesn't need to load any state
        Ok(())
    }
}

impl fmt::Display for FollowersReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total = Handle::current().block_on(async { self.precursor.follows_len().await });
        write!(f, "exported=10k, total={}", total.separate_with_commas())
    }
}
