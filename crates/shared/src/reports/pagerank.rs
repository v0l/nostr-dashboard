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
pub struct PageRankEntry {
    pub pubkey: String,
    pub score: f64,
    pub follower_count: usize,
}

pub struct PageRankReport {
    precursor: PreCursor,
}

impl PageRankReport {
    pub fn new(precursor: PreCursor) -> Self {
        Self { precursor }
    }
}

#[async_trait]
impl StatObject for PageRankReport {
    fn name(&self) -> &'static str {
        "pagerank"
    }

    async fn incr(&mut self, _ev: &NostrEventBorrowed<'_>) {
        // No incremental processing needed, we just export precursor data
    }

    async fn save(&mut self, base: &Path) -> anyhow::Result<()> {
        let start = Instant::now();
        let path = base.join("pagerank.json");

        // Get top 1000 pubkeys by PageRank
        let top_entries = self.precursor.top_pagerank(10_000).await;

        let mut entries = vec![];
        for (pubkey, score) in top_entries {
            // Convert hex string back to [u8; 32] to get follower count
            let pubkey_bytes: [u8; 32] = if let Some(p) = hex::decode(&pubkey)
                .ok()
                .and_then(|v| v.as_slice().try_into().ok())
            {
                p
            } else {
                continue;
            };

            let follower_count = self.precursor.follower_count(pubkey_bytes).await;
            entries.push(PageRankEntry {
                pubkey,
                score,
                follower_count,
            })
        }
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
        // PageRank report doesn't need to load any state
        Ok(())
    }
}

impl fmt::Display for PageRankReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total = Handle::current().block_on(async { self.precursor.pagerank_len().await });
        write!(f, "exported=10k, total={}", total.separate_with_commas())
    }
}
