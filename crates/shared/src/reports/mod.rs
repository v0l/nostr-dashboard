mod clients;

pub use clients::*;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

mod activity;
pub use activity::*;

mod pagerank;
pub use pagerank::*;

mod followers;
pub use followers::*;

mod active_users;
pub use active_users::*;

mod pubkey_stats;
use crate::{PreCursor, StatObject};
pub use pubkey_stats::*;

#[derive(Default)]
pub struct CounterTrusted {
    trusted: u64,
    not_trusted: u64,
}

impl Serialize for CounterTrusted {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format!("{}/{}", self.trusted, self.not_trusted))
    }
}

impl<'de> Deserialize<'de> for CounterTrusted {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        let parts: Vec<&str> = s.split('/').collect();
        if parts.len() != 2 {
            return Err(serde::de::Error::custom(
                "expected format: trusted/not_trusted",
            ));
        }

        let trusted = parts[0].parse::<u64>().map_err(serde::de::Error::custom)?;
        let not_trusted = parts[1].parse::<u64>().map_err(serde::de::Error::custom)?;

        Ok(CounterTrusted {
            trusted,
            not_trusted,
        })
    }
}

impl CounterTrusted {
    pub fn incr(&mut self, is_trusted: bool, amount: u64) {
        if is_trusted {
            self.trusted += amount;
        } else {
            self.not_trusted += amount;
        }
    }
}

pub async fn load_all_reports(pre_cursor: PreCursor) -> Vec<Box<dyn StatObject>> {
    let mut all_stats: Vec<Box<dyn StatObject>> = vec![];
    all_stats.push(Box::new(ClientStatsReport::new()));
    all_stats.push(Box::new(PubkeyStatsReport::new()));
    all_stats.push(Box::new(ActivityReport::new(pre_cursor.clone())));
    all_stats.push(Box::new(PageRankReport::new(pre_cursor.clone())));
    all_stats.push(Box::new(FollowersReport::new(pre_cursor.clone())));
    all_stats.push(Box::new(ActiveUsersReport::new(pre_cursor.clone())));
    all_stats
}
