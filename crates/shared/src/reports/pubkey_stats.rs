use crate::StatObject;
use anyhow::Result;
use async_trait::async_trait;
use log::info;
use nostr_archive_cursor::NostrEventBorrowed;
use rmp_serde::config::BytesMode;
use serde::Serialize;
use std::collections::HashMap;
use std::fmt;
use std::path::Path;
use std::time::Instant;
use thousands::Separable;

/// Report tracking event timeline for each pubkey organized by kind
pub struct PubkeyStatsReport {
    should_save: bool,
    /// pubkey -> date -> kind -> count
    data: HashMap<[u8; 32], HashMap<u64, HashMap<u32, u64>>>,
}

impl Default for PubkeyStatsReport {
    fn default() -> Self {
        Self::new()
    }
}

impl PubkeyStatsReport {
    pub fn new() -> Self {
        Self {
            should_save: false,
            data: HashMap::new(),
        }
    }

    pub fn from_slice(data: &[u8]) -> Result<Self> {
        let data = rmp_serde::from_slice(data)?;
        Ok(Self {
            should_save: false,
            data,
        })
    }

    pub fn to_slice(&self) -> Result<Vec<u8>> {
        let mut buf = Vec::new();
        let mut ser = rmp_serde::Serializer::new(&mut buf).with_bytes(BytesMode::ForceAll);
        self.data.serialize(&mut ser)?;
        Ok(buf)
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

    async fn incr(&mut self, ev: &NostrEventBorrowed<'_>) {
        const DAY: u64 = 60 * 60 * 24;

        // Round timestamp to day boundary
        let date = ev.created_at - (ev.created_at % DAY);

        let pubkey: [u8; 32] = if let Some(p) = hex::decode(ev.pubkey)
            .ok()
            .and_then(|p| p.as_slice().try_into().ok())
        {
            p
        } else {
            return;
        };

        // Get or create the pubkey's timeline
        let timeline = self.data.entry(pubkey).or_insert_with(|| {
            self.should_save = true;
            HashMap::new()
        });

        // Get or create the day's kind stats
        let kinds = timeline.entry(date).or_default();

        // Increment the count for this kind
        *kinds.entry(ev.kind).or_insert(0) += 1;
        self.should_save = true;
    }

    async fn save(&mut self, base: &Path) -> Result<()> {
        if !self.should_save {
            return Ok(());
        }

        let start = Instant::now();
        let out_path = base.join(format!("{}.dat", self.name()));
        let data = self.to_slice()?;
        tokio::fs::write(&out_path, &data).await?;
        info!(
            "Saved {} to {} in {} ms",
            self.name(),
            out_path.display(),
            start.elapsed().as_millis()
        );
        self.should_save = false;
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
