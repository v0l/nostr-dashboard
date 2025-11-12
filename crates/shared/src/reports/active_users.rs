use crate::{CounterTrusted, PreCursor, StatObject};
use async_trait::async_trait;
use nostr_archive_cursor::NostrEvent;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::Path;
use std::sync::Arc;
use thousands::Separable;

#[derive(Serialize, Deserialize)]
struct DailyActiveUsers {
    /// Date timestamp (rounded to day boundary)
    date: u64,
    /// Active user count (trusted/not_trusted)
    users: CounterTrusted,
}

#[derive(Serialize, Deserialize)]
struct WeeklyActiveUsers {
    /// Week start timestamp (rounded to week boundary)
    week_start: u64,
    /// Active user count (trusted/not_trusted)
    users: CounterTrusted,
}

/// Report tracking daily and weekly active users
pub struct ActiveUsersReport {
    /// Daily unique pubkeys (date -> set of pubkeys)
    daily_users: HashMap<u64, HashSet<String>>,
    /// Weekly unique pubkeys (week_start -> set of pubkeys)
    weekly_users: HashMap<u64, HashSet<String>>,
    /// Pre-computed trust data
    pre_cursor: Arc<PreCursor>,
}

impl ActiveUsersReport {
    pub fn new(pre_cursor: Arc<PreCursor>) -> Self {
        Self {
            daily_users: HashMap::new(),
            weekly_users: HashMap::new(),
            pre_cursor,
        }
    }

    /// Convert internal data to daily report format
    fn build_daily_report(&self) -> Vec<DailyActiveUsers> {
        let mut result: Vec<_> = self
            .daily_users
            .iter()
            .map(|(date, pubkeys)| {
                let mut counter = CounterTrusted::default();

                for pubkey in pubkeys {
                    let is_trusted = self.pre_cursor.is_trusted(pubkey);
                    counter.incr(is_trusted, 1);
                }

                DailyActiveUsers {
                    date: *date,
                    users: counter,
                }
            })
            .collect();

        result.sort_by_key(|d| d.date);
        result
    }

    /// Convert internal data to weekly report format
    fn build_weekly_report(&self) -> Vec<WeeklyActiveUsers> {
        let mut result: Vec<_> = self
            .weekly_users
            .iter()
            .map(|(week_start, pubkeys)| {
                let mut counter = CounterTrusted::default();

                for pubkey in pubkeys {
                    let is_trusted = self.pre_cursor.is_trusted(pubkey);
                    counter.incr(is_trusted, 1);
                }

                WeeklyActiveUsers {
                    week_start: *week_start,
                    users: counter,
                }
            })
            .collect();

        result.sort_by_key(|w| w.week_start);
        result
    }
}

#[async_trait]
impl StatObject for ActiveUsersReport {
    fn name(&self) -> &'static str {
        "active_users"
    }

    fn incr(&mut self, ev: &NostrEvent) {
        const DAY: u64 = 60 * 60 * 24;
        const WEEK: u64 = DAY * 7;

        // Round timestamps to day and week boundaries
        let date = ev.created_at - (ev.created_at % DAY);
        let week_start = ev.created_at - (ev.created_at % WEEK);

        // Track daily active users
        self.daily_users
            .entry(date)
            .or_insert_with(HashSet::new)
            .insert(ev.pubkey.clone());

        // Track weekly active users
        self.weekly_users
            .entry(week_start)
            .or_insert_with(HashSet::new)
            .insert(ev.pubkey.clone());
    }

    async fn save(&mut self, base: &Path) -> anyhow::Result<()> {
        // Save daily active users
        let daily_report = self.build_daily_report();
        let daily_path = base.join("daily_active_users.json");
        let daily_json = serde_json::to_string_pretty(&daily_report)?;
        tokio::fs::write(daily_path, daily_json).await?;

        // Save weekly active users
        let weekly_report = self.build_weekly_report();
        let weekly_path = base.join("weekly_active_users.json");
        let weekly_json = serde_json::to_string_pretty(&weekly_report)?;
        tokio::fs::write(weekly_path, weekly_json).await?;

        Ok(())
    }

    async fn load(&mut self, base: &Path) -> anyhow::Result<()> {
        // Load daily active users
        let daily_path = base.join("daily_active_users.json");
        if !daily_path.exists() {
            anyhow::bail!("{} does not exist", daily_path.display());
        }
        let daily_json = tokio::fs::read(&daily_path).await?;
        let daily_report: Vec<DailyActiveUsers> = serde_json::from_slice(&daily_json)?;

        // Reconstruct daily_users map (note: individual pubkeys are lost, only counts remain)
        self.daily_users.clear();
        for day in daily_report {
            self.daily_users.entry(day.date).or_insert_with(HashSet::new);
        }

        // Load weekly active users
        let weekly_path = base.join("weekly_active_users.json");
        if !weekly_path.exists() {
            anyhow::bail!("{} does not exist", weekly_path.display());
        }
        let weekly_json = tokio::fs::read(&weekly_path).await?;
        let weekly_report: Vec<WeeklyActiveUsers> = serde_json::from_slice(&weekly_json)?;

        self.weekly_users.clear();
        for week in weekly_report {
            self.weekly_users.entry(week.week_start).or_insert_with(HashSet::new);
        }

        Ok(())
    }
}

impl fmt::Display for ActiveUsersReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let daily_count = self.daily_users.len();
        let weekly_count = self.weekly_users.len();
        write!(
            f,
            "daily_periods={}, weekly_periods={}",
            daily_count.separate_with_commas(),
            weekly_count.separate_with_commas()
        )
    }
}