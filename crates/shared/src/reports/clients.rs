use crate::{StatObject, load_json, save_json};
use async_trait::async_trait;
use nostr_archive_cursor::NostrEvent;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::path::Path;
use thousands::Separable;

#[derive(Serialize, Deserialize)]
pub struct ClientStats {
    pub sum: u64,
    pub last_note: u64,
    pub kinds: HashMap<u32, u64>,
}

/// Recording stats about client tags
pub struct ClientStatsReport(HashMap<String, ClientStats>);

impl ClientStatsReport {
    pub fn new() -> Self {
        Self(HashMap::new())
    }
}

#[async_trait]
impl StatObject for ClientStatsReport {
    fn name(&self) -> &'static str {
        "client_tags"
    }

    fn incr(&mut self, ev: &NostrEvent) {
        const NO_CLIENT: &str = "N/A";
        let client_name = if let Some(ref client) = ev
            .tags
            .iter()
            .find(|a| a.get(0).map_or(false, |v| v == "client"))
            .and_then(|r| r.get(1))
        {
            if client.starts_with("more-speech") {
                client.split(" - ").next().unwrap()
            } else {
                client.as_str()
            }
        } else {
            NO_CLIENT
        };

        let stats = self.0.entry(client_name.to_string()).or_insert_with(|| ClientStats {
            sum: 0,
            last_note: 0,
            kinds: HashMap::new(),
        });

        stats.sum += 1;
        if stats.last_note < ev.created_at {
            stats.last_note = ev.created_at;
        }
        *stats.kinds.entry(ev.kind).or_insert(0) += 1;
    }

    async fn save(&mut self, base: &Path) -> anyhow::Result<()> {
        let out_path = base.join(&format!("{}.json", self.name()));
        save_json(&self.0, &out_path).await
    }

    async fn load(&mut self, base: &Path) -> anyhow::Result<()> {
        let out_path = base.join(&format!("{}.json", self.name()));
        load_json(&mut self.0, &out_path).await
    }
}

impl fmt::Display for ClientStatsReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total_clients = self.0.len();
        let total_events: u64 = self.0.values().map(|s| s.sum).sum();
        write!(
            f,
            "clients={}, events={}",
            total_clients.separate_with_commas(),
            total_events.separate_with_commas()
        )
    }
}
