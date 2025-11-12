use crate::{PreCursor, StatObject};
use async_trait::async_trait;
use nostr_archive_cursor::NostrEvent;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::Path;
use std::sync::Arc;
use thousands::Separable;

#[derive(Serialize, Deserialize, Debug)]
pub struct PageRankEntry {
    pub pubkey: String,
    pub score: f64,
    pub follower_count: usize,
}

pub struct PageRankReport {
    precursor: Arc<PreCursor>,
}

impl PageRankReport {
    pub fn new(precursor: Arc<PreCursor>) -> Self {
        Self { precursor }
    }
}

#[async_trait]
impl StatObject for PageRankReport {
    fn name(&self) -> &'static str {
        "pagerank"
    }

    fn incr(&mut self, _ev: &NostrEvent) {
        // No incremental processing needed, we just export precursor data
    }

    async fn save(&mut self, base: &Path) -> anyhow::Result<()> {
        let path = base.join("pagerank.json");

        // Get top 1000 pubkeys by PageRank
        let top_entries = self.precursor.top_pagerank(10_000);

        let entries: Vec<PageRankEntry> = top_entries
            .into_iter()
            .filter_map(|(pubkey, score)| {
                // Convert hex string back to [u8; 32] to get follower count
                let pubkey_bytes: [u8; 32] = hex::decode(&pubkey)
                    .ok()
                    .and_then(|v| v.as_slice().try_into().ok())?;

                let follower_count = self.precursor.follower_count(pubkey_bytes);

                Some(PageRankEntry {
                    pubkey,
                    score,
                    follower_count,
                })
            })
            .collect();

        let json = serde_json::to_string_pretty(&entries)?;
        tokio::fs::write(path, json).await?;
        Ok(())
    }

    async fn load(&mut self, _base: &Path) -> anyhow::Result<()> {
        // PageRank report doesn't need to load any state
        Ok(())
    }
}

impl fmt::Display for PageRankReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total = self.precursor.pagerank_len();
        write!(
            f,
            "exported=10k, total={}",
            total.separate_with_commas()
        )
    }
}