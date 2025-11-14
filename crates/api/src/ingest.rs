use crate::stats::AllApiStats;
use anyhow::Result;
use log::{info, warn};
use nostr_sdk::{Client, Filter, RelayPoolNotification, Timestamp};
use shared::{NostrEventBorrowed, StatObject};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

/// Realtime stats updates
#[derive(Clone)]
pub struct Ingest {
    client: Client,
    all_stats: AllApiStats,
}

impl Ingest {
    pub fn new(client: Client, all_stats: AllApiStats) -> Self {
        Self { client, all_stats }
    }

    pub fn start(mut self, token: CancellationToken) -> JoinHandle<Result<()>> {
        tokio::spawn(async move {
            info!("Ingester starting...");
            let mut notifications = self.client.notifications();
            self.client
                .subscribe(Filter::new().since(Timestamp::now()), None)
                .await?;

            loop {
                tokio::select! {
                    _ = token.cancelled() => {
                        break;
                    }
                    msg = notifications.recv() => {
                       match msg {
                            Ok(msg) => {
                                 if let Err(e) = self.handle_notification(msg).await {
                                    warn!("Error handling notification: {}", e);
                                }
                            },
                            Err(e) => {
                                warn!("Notifications error: {}", e);
                            }
                        }
                    }
                }
            }

            info!("Ingester shutdown.");
            Ok(())
        })
    }

    async fn handle_notification(&mut self, msg: RelayPoolNotification) -> Result<()> {
        match msg {
            RelayPoolNotification::Event { event, .. } => {
                let id = event.id.to_hex();
                let pubkey = event.pubkey.to_hex();
                let sig = hex::encode(event.sig.serialize());
                let borrowed = NostrEventBorrowed {
                    id: &id,
                    created_at: event.created_at.as_secs(),
                    kind: event.kind.as_u16() as _,
                    pubkey: &pubkey,
                    sig: &sig,
                    content: &event.content,
                    tags: event
                        .tags
                        .iter()
                        .map(|t| t.as_slice().iter().map(|s| s.as_str()).collect())
                        .collect(),
                };
                self.all_stats.incr(&borrowed).await;
            }
            RelayPoolNotification::Message { .. } => {}
            RelayPoolNotification::Shutdown => {}
        }
        Ok(())
    }
}
