use crate::connection_manager::ConnectionManager;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tokio::time::interval;

const POLL_INTERVAL_MS: u64 = 2000;

/// Mutation poller that polls the daemon for new mutations
pub struct MutationPoller {
    connection_manager: Arc<ConnectionManager>,
    app_handle: AppHandle,
    last_timestamp: Arc<tokio::sync::RwLock<u64>>,
}

impl MutationPoller {
    pub fn new(connection_manager: Arc<ConnectionManager>, app_handle: AppHandle) -> Self {
        Self {
            connection_manager,
            app_handle,
            last_timestamp: Arc::new(tokio::sync::RwLock::new(0)),
        }
    }

    /// Start the mutation poller
    pub fn start(self: Arc<Self>) {
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_millis(POLL_INTERVAL_MS));

            println!("✓ Started mutation polling (interval: {}ms)", POLL_INTERVAL_MS);

            loop {
                ticker.tick().await;

                if let Err(e) = self.poll().await {
                    eprintln!("Error polling for mutations: {}", e);
                }
            }
        });
    }

    /// Poll for new mutations
    async fn poll(&self) -> Result<(), String> {
        // Check if connected
        if !self.connection_manager.is_connected().await {
            return Ok(());
        }

        // Get client
        let client = self
            .connection_manager
            .get_client()
            .await
            .map_err(|e| format!("Failed to get client: {}", e))?;

        // Get last timestamp
        let last_ts = *self.last_timestamp.read().await;

        // Fetch mutations
        let mutations = client
            .get_mutations(last_ts)
            .await
            .map_err(|e| format!("Failed to get mutations: {}", e))?;

        if !mutations.is_empty() {
            println!("Found {} new mutation(s)", mutations.len());

            // Update last timestamp to current time
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64;

            *self.last_timestamp.write().await = now;

            // Emit mutations event (batch)
            self.app_handle
                .emit("mutations", mutations.clone())
                .map_err(|e| format!("Failed to emit mutations: {}", e))?;

            // Emit individual mutation events
            for mutation in mutations {
                self.app_handle
                    .emit("mutation", mutation)
                    .map_err(|e| format!("Failed to emit mutation: {}", e))?;
            }
        }

        Ok(())
    }

    /// Get the last timestamp
    pub async fn get_last_timestamp(&self) -> u64 {
        *self.last_timestamp.read().await
    }

    /// Reset the last timestamp
    pub async fn reset(&self) {
        *self.last_timestamp.write().await = 0;
    }
}
