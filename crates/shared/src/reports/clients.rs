use crate::{StatObject, load_json, save_json};
use async_trait::async_trait;
use log::info;
use nostr_archive_cursor::NostrEventBorrowed;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::path::Path;
use std::time::Instant;
use thousands::Separable;

#[derive(Serialize, Deserialize)]
pub struct ClientStats {
    pub sum: u64,
    pub last_note: u64,
    pub kinds: HashMap<u32, u64>,
}

/// Recording stats about client tags
pub struct ClientStatsReport {
    should_save: bool,
    data: HashMap<String, ClientStats>,
}

impl Default for ClientStatsReport {
    fn default() -> Self {
        Self::new()
    }
}

impl ClientStatsReport {
    pub fn new() -> Self {
        Self {
            should_save: false,
            data: HashMap::new(),
        }
    }
}

#[async_trait]
impl StatObject for ClientStatsReport {
    fn name(&self) -> &'static str {
        "client_tags"
    }

    async fn incr(&mut self, ev: &NostrEventBorrowed<'_>) {
        const NO_CLIENT: &str = "N/A";
        let client_name = if let Some(ref client) = ev
            .tags
            .iter()
            .find(|a| a.first().is_some_and(|v| *v == "client"))
            .and_then(|r| r.get(1))
        {
            if client.starts_with("more-speech") {
                client.split(" - ").next().unwrap()
            } else {
                client
            }
        } else {
            NO_CLIENT
        };

        let stats = self
            .data
            .entry(client_name.to_string())
            .or_insert_with(|| {
                self.should_save = true;
                ClientStats {
                    sum: 0,
                    last_note: 0,
                    kinds: HashMap::new(),
                }
            });

        stats.sum += 1;
        if stats.last_note < ev.created_at {
            stats.last_note = ev.created_at;
        }
        *stats.kinds.entry(ev.kind).or_insert(0) += 1;
        self.should_save = true;
    }

    async fn save(&mut self, base: &Path) -> anyhow::Result<()> {
        if !self.should_save {
            return Ok(());
        }

        let start = Instant::now();
        let out_path = base.join(format!("{}.json", self.name()));
        save_json(&self.data, &out_path).await?;
        info!(
            "Saved {} to {} in {} ms",
            self.name(),
            out_path.display(),
            start.elapsed().as_millis()
        );
        self.should_save = false;
        Ok(())
    }

    async fn load(&mut self, base: &Path) -> anyhow::Result<()> {
        let out_path = base.join(format!("{}.json", self.name()));
        load_json(&mut self.data, &out_path).await
    }
}

impl fmt::Display for ClientStatsReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total_clients = self.data.len();
        let total_events: u64 = self.data.values().map(|s| s.sum).sum();
        write!(
            f,
            "clients={}, events={}",
            total_clients.separate_with_commas(),
            total_events.separate_with_commas()
        )
    }
}
