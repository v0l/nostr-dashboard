use anyhow::Result;
pub use async_trait::async_trait;
pub use nostr_archive_cursor::NostrEventBorrowed;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fmt::Display;
use std::path::Path;

mod perf;
mod precursor;
mod reports;

pub use perf::*;
pub use precursor::*;
pub use reports::*;


/// Generic stats object which can be counted and resumed
#[async_trait]
pub trait StatObject: Send + Sync + Display {
    fn name(&self) -> &'static str;

    /// Increment internal stats based on provided event
    async fn incr(&mut self, ev: &NostrEventBorrowed<'_>);

    /// Save this stat object to disk
    async fn save(&mut self, base: &Path) -> Result<()>;

    /// Load this stat object from disk
    async fn load(&mut self, base: &Path) -> Result<()>;
}

pub async fn save_json<T: Serialize>(value: &T, dst: &Path) -> Result<()> {
    let json = serde_json::to_string_pretty(value)?;
    tokio::fs::write(dst, json).await?;
    Ok(())
}

async fn load_json<T: DeserializeOwned>(value: &mut T, dst: &Path) -> Result<()> {
    if !dst.exists() {
        anyhow::bail!("{} does not exist", dst.display());
    }
    let json_data = tokio::fs::read(&dst).await?;
    *value = serde_json::from_slice(&json_data)?;
    Ok(())
}
