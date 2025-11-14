use crate::{CounterTrusted, PreCursor, StatObject};
use async_trait::async_trait;
use log::info;
use nostr_archive_cursor::NostrEventBorrowed;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::Path;
use std::time::Instant;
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
    should_save: bool,
    /// Daily unique pubkeys (date -> set of pubkeys)
    daily_users: HashMap<u64, HashSet<String>>,
    /// Weekly unique pubkeys (week_start -> set of pubkeys)
    weekly_users: HashMap<u64, HashSet<String>>,
    /// Pre-computed trust data
    pre_cursor: PreCursor,
}

impl ActiveUsersReport {
    pub fn new(pre_cursor: PreCursor) -> Self {
        Self {
            should_save: false,
            daily_users: HashMap::new(),
            weekly_users: HashMap::new(),
            pre_cursor,
        }
    }

    /// Convert internal data to daily report format
    async fn build_daily_report(&self) -> Vec<DailyActiveUsers> {
        let mut result = Vec::new();

        for (date, pubkeys) in &self.daily_users {
            let mut counter = CounterTrusted::default();

            for pubkey in pubkeys {
                let is_trusted = self.pre_cursor.is_trusted(pubkey).await;
                counter.incr(is_trusted, 1);
            }

            result.push(DailyActiveUsers {
                date: *date,
                users: counter,
            });
        }

        result.sort_by_key(|d| d.date);
        result
    }

    /// Convert internal data to weekly report format
    async fn build_weekly_report(&self) -> Vec<WeeklyActiveUsers> {
        let mut result = Vec::new();

        for (week_start, pubkeys) in &self.weekly_users {
            let mut counter = CounterTrusted::default();

            for pubkey in pubkeys {
                let is_trusted = self.pre_cursor.is_trusted(pubkey).await;
                counter.incr(is_trusted, 1);
            }

            result.push(WeeklyActiveUsers {
                week_start: *week_start,
                users: counter,
            });
        }

        result.sort_by_key(|w| w.week_start);
        result
    }
}

#[async_trait]
impl StatObject for ActiveUsersReport {
    fn name(&self) -> &'static str {
        "active_users"
    }

    async fn incr(&mut self, ev: &NostrEventBorrowed<'_>) {
        const DAY: u64 = 60 * 60 * 24;
        const WEEK: u64 = DAY * 7;

        // Round timestamps to day and week boundaries
        let date = ev.created_at - (ev.created_at % DAY);
        let week_start = ev.created_at - (ev.created_at % WEEK);

        // Track daily active users
        if self
            .daily_users
            .entry(date)
            .or_default()
            .insert(ev.pubkey.to_string())
        {
            self.should_save = true;
        }

        // Track weekly active users
        if self
            .weekly_users
            .entry(week_start)
            .or_default()
            .insert(ev.pubkey.to_string())
        {
            self.should_save = true;
        }
    }

    async fn save(&mut self, base: &Path) -> anyhow::Result<()> {
        if !self.should_save {
            return Ok(());
        }

        let start = Instant::now();

        // Save daily active users
        let daily_report = self.build_daily_report().await;
        let daily_path = base.join("daily_active_users.json");
        let daily_json = serde_json::to_string_pretty(&daily_report)?;
        tokio::fs::write(&daily_path, daily_json).await?;

        // Save weekly active users
        let weekly_report = self.build_weekly_report().await;
        let weekly_path = base.join("weekly_active_users.json");
        let weekly_json = serde_json::to_string_pretty(&weekly_report)?;
        tokio::fs::write(&weekly_path, weekly_json).await?;

        info!(
            "Saved {} to {} and {} in {} ms",
            self.name(),
            daily_path.display(),
            weekly_path.display(),
            start.elapsed().as_millis()
        );

        self.should_save = false;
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
            self.daily_users
                .entry(day.date)
                .or_default();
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
            self.weekly_users
                .entry(week.week_start)
                .or_default();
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
