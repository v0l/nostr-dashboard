use crate::{CounterTrusted, PreCursor, StatObject};
use async_trait::async_trait;
use log::info;
use nostr_archive_cursor::NostrEventBorrowed;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::path::Path;
use std::time::Instant;
use thousands::Separable;

fn parse_invoice_amount(bolt11: &str) -> Option<u64> {
    // Parse lightning invoice (bolt11) to extract amount in millisats
    // Format: ln[network][amount][multiplier]...
    let invoice = bolt11.to_lowercase();
    if !invoice.starts_with("ln") {
        return None;
    }

    // Skip "ln" prefix and network part (bc/tb/bcrt)
    let rest = invoice
        .strip_prefix("lnbc")
        .or_else(|| invoice.strip_prefix("lntb"))
        .or_else(|| invoice.strip_prefix("lnbcrt"))?;

    // Find where the amount ends (at the first 'p' which starts the timestamp)
    let amount_str = rest.split('p').next()?;
    if amount_str.is_empty() {
        return None;
    }

    // Parse the numeric part and multiplier
    let (num_str, multiplier) = if let Some(stripped) = amount_str.strip_suffix('m') {
        (stripped, 100_000.0) // milli-bitcoin = 100,000 msats
    } else if let Some(stripped) = amount_str.strip_suffix('u') {
        (stripped, 100.0) // micro-bitcoin = 100 msats
    } else if let Some(stripped) = amount_str.strip_suffix('n') {
        (stripped, 0.1) // nano-bitcoin = 0.1 msats, round up
    } else if let Some(stripped) = amount_str.strip_suffix('p') {
        (stripped, 0.0001) // pico-bitcoin = 0.0001 msats
    } else {
        // No multiplier means amount is in bitcoin
        (amount_str, 100_000_000_000.0) // 1 bitcoin = 100 billion msats
    };

    let amount: u64 = num_str.parse().ok()?;
    let msats = (amount as f64 * multiplier) as u64;
    Some(msats)
}

#[derive(Serialize, Deserialize)]
struct DailyReport {
    /// Sats value of all zaps
    zaps_value: CounterTrusted,
    /// Event kinds breakdown by trusted/not trusted
    kinds: HashMap<u32, CounterTrusted>,
}

/// Simple daily activity, number of posts by date
pub struct ActivityReport {
    should_save: bool,
    data: HashMap<u64, DailyReport>,
    pre_cursor: PreCursor,
}

impl ActivityReport {
    pub fn new(pre_cursor: PreCursor) -> Self {
        Self {
            should_save: false,
            data: HashMap::new(),
            pre_cursor,
        }
    }
}

#[async_trait]
impl StatObject for ActivityReport {
    fn name(&self) -> &'static str {
        "activity"
    }

    async fn incr(&mut self, ev: &NostrEventBorrowed<'_>) {
        const DAY: u64 = 60 * 60 * 24;
        let date = ev.created_at - (ev.created_at % DAY);
        let is_trusted = self.pre_cursor.is_trusted(ev.pubkey).await;

        let report = self.data.entry(date).or_insert_with(|| {
            self.should_save = true;
            DailyReport {
                zaps_value: CounterTrusted::default(),
                kinds: HashMap::new(),
            }
        });

        // track event kinds
        report
            .kinds
            .entry(ev.kind)
            .or_default()
            .incr(is_trusted, 1);
        self.should_save = true;

        // count zaps
        if ev.kind == 9735 {
            let amount_msats = if let Some(request) = ev
                .tags
                .iter()
                .find(|t| t[0] == "description")
                .and_then(|t| serde_json::from_str::<NostrEventBorrowed<'_>>(t[1]).ok())
            {
                // Try to get amount from the zap request's amount tag
                request
                    .tags
                    .iter()
                    .find(|t| t.first() == Some(&"amount"))
                    .and_then(|t| t.get(1))
                    .and_then(|t| t.parse::<u64>().ok())
            } else {
                None
            }
            .or_else(|| {
                // Fallback: parse bolt11 invoice from the zap receipt
                ev.tags
                    .iter()
                    .find(|t| t.first() == Some(&"bolt11"))
                    .and_then(|t| t.get(1))
                    .and_then(|invoice| parse_invoice_amount(invoice))
            });

            if let Some(msats) = amount_msats {
                report.zaps_value.incr(is_trusted, msats / 1000);
            }
        }
    }

    async fn save(&mut self, base: &Path) -> anyhow::Result<()> {
        if !self.should_save {
            return Ok(());
        }

        let start = Instant::now();
        let out_path = base.join(format!("{}.json", self.name()));
        let json = serde_json::to_string_pretty(&self.data)?;
        tokio::fs::write(&out_path, json).await?;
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
        if !out_path.exists() {
            anyhow::bail!("{} does not exist", out_path.display());
        }
        let json_data = tokio::fs::read(&out_path).await?;
        self.data = serde_json::from_slice(&json_data)?;
        Ok(())
    }
}

impl fmt::Display for ActivityReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total_days = self.data.len();
        let total_events: u64 = self
            .data
            .values()
            .flat_map(|d| d.kinds.values())
            .map(|c| c.trusted + c.not_trusted)
            .sum();
        write!(
            f,
            "days={}, events={}",
            total_days.separate_with_commas(),
            total_events.separate_with_commas()
        )
    }
}
