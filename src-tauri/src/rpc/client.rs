use super::types::*;
use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::{mpsc, Mutex, RwLock};
use tokio::time::{sleep, timeout};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_RECONNECT_ATTEMPTS: u32 = 5;
#[allow(dead_code)]
const BASE_RECONNECT_DELAY_MS: u64 = 1000;

#[derive(Debug)]
pub enum RPCClientError {
    NotConnected,
    ConnectionFailed(String),
    RequestTimeout,
    ParseError(String),
    RequestFailed(String),
    IOError(std::io::Error),
}

impl std::fmt::Display for RPCClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotConnected => write!(f, "Not connected to daemon"),
            Self::ConnectionFailed(msg) => write!(f, "Connection failed: {}", msg),
            Self::RequestTimeout => write!(f, "Request timeout"),
            Self::ParseError(msg) => write!(f, "Parse error: {}", msg),
            Self::RequestFailed(msg) => write!(f, "Request failed: {}", msg),
            Self::IOError(err) => write!(f, "IO error: {}", err),
        }
    }
}

impl std::error::Error for RPCClientError {}

impl From<std::io::Error> for RPCClientError {
    fn from(err: std::io::Error) -> Self {
        Self::IOError(err)
    }
}

type RequestSender = mpsc::Sender<(RPCRequest, mpsc::Sender<Result<serde_json::Value, RPCClientError>>)>;

pub struct BeadsRPCClient {
    socket_path: String,
    stream: Arc<RwLock<Option<UnixStream>>>,
    connected: Arc<RwLock<bool>>,
    request_tx: Arc<Mutex<Option<RequestSender>>>,
    reconnect_attempts: Arc<RwLock<u32>>,
}

impl BeadsRPCClient {
    pub fn new(socket_path: impl AsRef<Path>) -> Self {
        Self {
            socket_path: socket_path.as_ref().to_string_lossy().to_string(),
            stream: Arc::new(RwLock::new(None)),
            connected: Arc::new(RwLock::new(false)),
            request_tx: Arc::new(Mutex::new(None)),
            reconnect_attempts: Arc::new(RwLock::new(0)),
        }
    }

    /// Attempt to reconnect with exponential backoff
    #[allow(dead_code)]
    pub async fn reconnect(&self) -> Result<(), RPCClientError> {
        let mut attempts = self.reconnect_attempts.write().await;

        if *attempts >= MAX_RECONNECT_ATTEMPTS {
            return Err(RPCClientError::ConnectionFailed(
                "Max reconnection attempts reached".to_string(),
            ));
        }

        *attempts += 1;
        let delay_ms = BASE_RECONNECT_DELAY_MS * 2_u64.pow(*attempts - 1);
        let delay_ms = delay_ms.min(30000); // Cap at 30 seconds

        println!(
            "Reconnecting in {}ms (attempt {}/{})",
            delay_ms, *attempts, MAX_RECONNECT_ATTEMPTS
        );

        sleep(Duration::from_millis(delay_ms)).await;

        match self.connect().await {
            Ok(_) => {
                *attempts = 0;
                Ok(())
            }
            Err(e) => {
                eprintln!("Reconnection failed: {}", e);
                Err(e)
            }
        }
    }

    /// Connect to the beads daemon socket
    pub async fn connect(&self) -> Result<(), RPCClientError> {
        if *self.connected.read().await {
            return Ok(());
        }

        let stream = UnixStream::connect(&self.socket_path)
            .await
            .map_err(|e| RPCClientError::ConnectionFailed(e.to_string()))?;

        *self.stream.write().await = Some(stream);
        *self.connected.write().await = true;

        // Start request handler
        self.start_request_handler().await;

        println!("✓ Connected to beads daemon at {}", self.socket_path);
        Ok(())
    }

    /// Start the background request handler
    async fn start_request_handler(&self) {
        let (tx, mut rx) = mpsc::channel::<(RPCRequest, mpsc::Sender<Result<serde_json::Value, RPCClientError>>)>(100);

        *self.request_tx.lock().await = Some(tx);

        let stream = self.stream.clone();
        let connected = self.connected.clone();

        tokio::spawn(async move {
            while let Some((request, response_tx)) = rx.recv().await {
                let stream_guard = stream.read().await;
                if let Some(_stream_ref) = stream_guard.as_ref() {
                    // Clone the stream for this request (requires cloning via try_clone)
                    // Since UnixStream doesn't have Clone, we need to split it differently
                    // For now, we'll use a write lock instead
                    drop(stream_guard);

                    let result = Self::send_request_internal(stream.clone(), &request).await;
                    let _ = response_tx.send(result).await;
                } else {
                    let _ = response_tx.send(Err(RPCClientError::NotConnected)).await;
                }
            }

            *connected.write().await = false;
        });
    }

    /// Internal method to send a request
    async fn send_request_internal(
        stream: Arc<RwLock<Option<UnixStream>>>,
        request: &RPCRequest,
    ) -> Result<serde_json::Value, RPCClientError> {
        let mut stream_guard = stream.write().await;

        if let Some(stream_ref) = stream_guard.as_mut() {
            // Serialize and send request
            let request_json = serde_json::to_string(request)
                .map_err(|e| RPCClientError::ParseError(e.to_string()))?;

            stream_ref
                .write_all(format!("{}\n", request_json).as_bytes())
                .await?;

            // Read response with timeout
            let mut reader = BufReader::new(stream_ref);
            let mut line = String::new();

            match timeout(REQUEST_TIMEOUT, reader.read_line(&mut line)).await {
                Ok(Ok(_)) => {
                    // Parse response
                    let response: RPCResponse<serde_json::Value> = serde_json::from_str(&line)
                        .map_err(|e| RPCClientError::ParseError(e.to_string()))?;

                    if response.success {
                        response.data.ok_or(RPCClientError::RequestFailed(
                            "No data in successful response".to_string(),
                        ))
                    } else {
                        Err(RPCClientError::RequestFailed(
                            response.error.unwrap_or_else(|| "Unknown error".to_string()),
                        ))
                    }
                }
                Ok(Err(e)) => Err(RPCClientError::IOError(e)),
                Err(_) => Err(RPCClientError::RequestTimeout),
            }
        } else {
            Err(RPCClientError::NotConnected)
        }
    }

    /// Send a request to the daemon
    async fn request<T>(&self, operation: &str, args: Option<serde_json::Value>) -> Result<T, RPCClientError>
    where
        T: serde::de::DeserializeOwned,
    {
        let request_tx = self.request_tx.lock().await;
        let tx = request_tx
            .as_ref()
            .ok_or(RPCClientError::NotConnected)?
            .clone();
        drop(request_tx);

        let (response_tx, mut response_rx) = mpsc::channel(1);

        let request = RPCRequest {
            operation: operation.to_string(),
            args,
            request_id: None,
        };

        tx.send((request, response_tx))
            .await
            .map_err(|_| RPCClientError::NotConnected)?;

        let response = response_rx
            .recv()
            .await
            .ok_or(RPCClientError::NotConnected)??;

        serde_json::from_value(response).map_err(|e| RPCClientError::ParseError(e.to_string()))
    }

    /// List all issues with optional filters
    pub async fn list_issues(&self, filters: Option<ListFilters>) -> Result<Vec<Issue>, RPCClientError> {
        let args = filters.map(|f| serde_json::to_value(f).unwrap());
        self.request("list", args).await
    }

    /// Get a specific issue by ID
    pub async fn get_issue(&self, id: &str) -> Result<Issue, RPCClientError> {
        let args = Some(json!({"id": id}));
        self.request("show", args).await
    }

    /// Get issue statistics
    pub async fn get_stats(&self) -> Result<IssueStats, RPCClientError> {
        self.request("stats", Some(json!({}))).await
    }

    /// Get ready work (no blockers)
    pub async fn get_ready(&self) -> Result<Vec<Issue>, RPCClientError> {
        self.request("ready", Some(json!({}))).await
    }

    /// Get mutation events since a specific timestamp
    pub async fn get_mutations(&self, since: u64) -> Result<Vec<MutationEvent>, RPCClientError> {
        let args = Some(json!({"since": since}));
        self.request("get_mutations", args).await
    }

    /// Check if connected
    pub async fn is_connected(&self) -> bool {
        *self.connected.read().await
    }

    /// Disconnect from daemon
    #[allow(dead_code)]
    pub async fn disconnect(&self) {
        *self.request_tx.lock().await = None;
        *self.stream.write().await = None;
        *self.connected.write().await = false;
    }
}
