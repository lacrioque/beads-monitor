use crate::connection_manager::ConnectionManager;
use crate::poller::MutationPoller;
use crate::rpc::{Issue, IssueStats, ListFilters, MutationEvent};
use std::sync::Arc;
use tauri::{AppHandle, State};

/// Get RPC connection status
#[tauri::command]
pub async fn get_connection_status(
    connection_manager: State<'_, Arc<ConnectionManager>>,
) -> Result<bool, String> {
    Ok(connection_manager.is_connected().await)
}

/// List all issues with optional filters
#[tauri::command]
pub async fn list_issues(
    connection_manager: State<'_, Arc<ConnectionManager>>,
    status: Option<String>,
    priority: Option<String>,
    issue_type: Option<String>,
) -> Result<Vec<Issue>, String> {
    let client = connection_manager
        .get_client()
        .await
        .map_err(|e| e.to_string())?;

    // Convert priority string (e.g., "P1") to number
    let priority_num = priority.and_then(|p| {
        if p.starts_with('P') {
            p[1..].parse::<u32>().ok()
        } else {
            p.parse::<u32>().ok()
        }
    });

    let filters = if status.is_some() || priority_num.is_some() || issue_type.is_some() {
        Some(ListFilters {
            status,
            priority: priority_num,
            issue_type,
        })
    } else {
        None
    };

    client
        .list_issues(filters)
        .await
        .map_err(|e| e.to_string())
}

/// Get a specific issue by ID
#[tauri::command]
pub async fn get_issue(
    connection_manager: State<'_, Arc<ConnectionManager>>,
    id: String,
) -> Result<Issue, String> {
    let client = connection_manager
        .get_client()
        .await
        .map_err(|e| e.to_string())?;

    client.get_issue(&id).await.map_err(|e| e.to_string())
}

/// Get ready issues (no blockers)
#[tauri::command]
pub async fn get_ready_issues(
    connection_manager: State<'_, Arc<ConnectionManager>>,
) -> Result<Vec<Issue>, String> {
    let client = connection_manager
        .get_client()
        .await
        .map_err(|e| e.to_string())?;

    client.get_ready().await.map_err(|e| e.to_string())
}

/// Get issue statistics
#[tauri::command]
pub async fn get_stats(
    connection_manager: State<'_, Arc<ConnectionManager>>,
) -> Result<IssueStats, String> {
    let client = connection_manager
        .get_client()
        .await
        .map_err(|e| e.to_string())?;

    client.get_stats().await.map_err(|e| e.to_string())
}

/// Get mutation events since a specific timestamp
#[tauri::command]
pub async fn get_mutations(
    connection_manager: State<'_, Arc<ConnectionManager>>,
    since: u64,
) -> Result<Vec<MutationEvent>, String> {
    let client = connection_manager
        .get_client()
        .await
        .map_err(|e| e.to_string())?;

    client.get_mutations(since).await.map_err(|e| e.to_string())
}

/// Get epic details with children
/// Note: This will need to be implemented in the beads daemon RPC
#[tauri::command]
pub async fn get_epic(
    connection_manager: State<'_, Arc<ConnectionManager>>,
    id: String,
) -> Result<serde_json::Value, String> {
    let client = connection_manager
        .get_client()
        .await
        .map_err(|e| e.to_string())?;

    // For now, just return the issue details
    // TODO: Implement proper epic endpoint in daemon that returns children
    let issue = client.get_issue(&id).await.map_err(|e| e.to_string())?;

    Ok(serde_json::to_value(issue).unwrap())
}

/// Connect to a beads daemon endpoint
#[tauri::command]
pub async fn connect_to_endpoint(
    connection_manager: State<'_, Arc<ConnectionManager>>,
    app: AppHandle,
    socket_path: String,
) -> Result<(), String> {
    // Initialize connection
    connection_manager
        .initialize(&socket_path)
        .await
        .map_err(|e| e.to_string())?;

    // Start mutation poller
    let poller = Arc::new(MutationPoller::new(connection_manager.inner().clone(), app));
    poller.start();

    Ok(())
}
