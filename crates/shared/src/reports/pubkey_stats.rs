use crate::StatObject;
use anyhow::Result;
use async_trait::async_trait;
use nostr_archive_cursor::NostrEvent;
use serde_bytes::ByteArray;
use std::collections::HashMap;
use std::fmt;
use std::path::Path;
use thousands::Separable;

/// Report tracking event timeline for each pubkey organized by kind
pub struct PubkeyStatsReport {
    /// pubkey -> date -> kind -> count
    data: HashMap<ByteArray<32>, HashMap<u64, HashMap<u32, u64>>>,
}

impl PubkeyStatsReport {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn from_slice(data: &[u8]) -> Result<Self> {
        let data = rmp_serde::from_slice(data)?;
        Ok(Self { data })
    }

    pub fn to_slice(&self) -> Result<Vec<u8>> {
        Ok(rmp_serde::to_vec(&self.data)?)
    }

    pub fn for_pubkey(&self, pk: [u8; 32]) -> Option<&HashMap<u64, HashMap<u32, u64>>> {
        self.data.get(&pk)
    }
}

#[async_trait]
impl StatObject for PubkeyStatsReport {
    fn name(&self) -> &'static str {
        "pubkey_stats"
    }

    fn incr(&mut self, ev: &NostrEvent) {
        const DAY: u64 = 60 * 60 * 24;

        // Round timestamp to day boundary
        let date = ev.created_at - (ev.created_at % DAY);

        let pubkey: [u8; 32] = if let Some(p) = hex::decode(&ev.pubkey)
            .ok()
            .and_then(|p| p.as_slice().try_into().ok())
        {
            p
        } else {
            return;
        };

        // Get or create the pubkey's timeline
        let timeline = self
            .data
            .entry(ByteArray::new(pubkey))
            .or_insert_with(HashMap::new);

        // Get or create the day's kind stats
        let kinds = timeline.entry(date).or_insert_with(HashMap::new);

        // Increment the count for this kind
        *kinds.entry(ev.kind).or_insert(0) += 1;
    }

    async fn save(&mut self, base: &Path) -> Result<()> {
        let out_path = base.join(format!("{}.dat", self.name()));
        let data = self.to_slice()?;
        tokio::fs::write(out_path, &data).await?;
        Ok(())
    }

    async fn load(&mut self, base: &Path) -> Result<()> {
        let out_path = base.join(format!("{}.dat", self.name()));
        if !out_path.exists() {
            anyhow::bail!("{} does not exist", out_path.display());
        }
        let data = tokio::fs::read(&out_path).await?;
        self.data = PubkeyStatsReport::from_slice(&data)?.data;
        Ok(())
    }
}

impl fmt::Display for PubkeyStatsReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total_pubkeys = self.data.len();
        let total_events: u64 = self
            .data
            .values()
            .flat_map(|timeline| timeline.values())
            .flat_map(|kinds| kinds.values())
            .sum();
        write!(
            f,
            "pubkeys={}, events={}",
            total_pubkeys.separate_with_commas(),
            total_events.separate_with_commas()
        )
    }
}
