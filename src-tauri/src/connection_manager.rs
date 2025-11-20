use crate::rpc::{BeadsRPCClient, RPCClientError};
use serde::Serialize;
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize)]
pub struct ConnectionStatus {
    pub connected: bool,
    pub socket_path: String,
}

/// Global connection manager for the RPC client
pub struct ConnectionManager {
    client: Arc<RwLock<Option<Arc<BeadsRPCClient>>>>,
    app_handle: Arc<RwLock<Option<AppHandle>>>,
    socket_path: Arc<RwLock<String>>,
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            client: Arc::new(RwLock::new(None)),
            app_handle: Arc::new(RwLock::new(None)),
            socket_path: Arc::new(RwLock::new(String::new())),
        }
    }

    /// Set the app handle for event emission
    pub async fn set_app_handle(&self, handle: AppHandle) {
        *self.app_handle.write().await = Some(handle);
    }

    /// Emit connection status event
    async fn emit_status(&self, connected: bool) {
        if let Some(handle) = self.app_handle.read().await.as_ref() {
            let status = ConnectionStatus {
                connected,
                socket_path: self.socket_path.read().await.clone(),
            };
            let _ = handle.emit("connection-status", status);
        }
    }

    /// Initialize the RPC client with a socket path
    pub async fn initialize(&self, socket_path: &str) -> Result<(), RPCClientError> {
        *self.socket_path.write().await = socket_path.to_string();

        let client = Arc::new(BeadsRPCClient::new(socket_path));
        match client.connect().await {
            Ok(_) => {
                *self.client.write().await = Some(client);
                self.emit_status(true).await;
                Ok(())
            }
            Err(e) => {
                self.emit_status(false).await;
                Err(e)
            }
        }
    }

    /// Get the RPC client instance
    pub async fn get_client(&self) -> Result<Arc<BeadsRPCClient>, RPCClientError> {
        self.client
            .read()
            .await
            .clone()
            .ok_or(RPCClientError::NotConnected)
    }

    /// Check if the client is connected
    pub async fn is_connected(&self) -> bool {
        if let Some(client) = self.client.read().await.as_ref() {
            client.is_connected().await
        } else {
            false
        }
    }

    /// Close the RPC client connection
    pub async fn close(&self) {
        if let Some(client) = self.client.write().await.take() {
            client.disconnect().await;
            self.emit_status(false).await;
        }
    }
}

impl Default for ConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}
