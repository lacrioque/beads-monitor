// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod connection_manager;
mod poller;
mod rpc;
mod settings;

use commands::*;
use connection_manager::ConnectionManager;
use poller::MutationPoller;
use settings::*;
use std::sync::Arc;
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            get_connection_status,
            list_issues,
            get_issue,
            get_ready_issues,
            get_stats,
            get_mutations,
            get_epic,
            get_settings,
            save_endpoint,
            is_configured,
            connect_to_endpoint,
        ])
        .setup(|app| {
            // Initialize connection manager
            let connection_manager = Arc::new(ConnectionManager::new());

            let conn_mgr = connection_manager.clone();
            let app_handle = app.handle().clone();

            // Set app handle for event emission
            let conn_mgr_for_handle = conn_mgr.clone();
            let app_handle_for_conn = app_handle.clone();
            tauri::async_runtime::spawn(async move {
                conn_mgr_for_handle.set_app_handle(app_handle_for_conn).await;
            });

            // Check if already configured and auto-connect
            let conn_mgr_for_init = conn_mgr.clone();
            let app_handle_for_init = app_handle.clone();
            tauri::async_runtime::spawn(async move {
                if let Ok(settings) = load_settings(&app_handle_for_init) {
                    if settings.configured {
                        if let Some(endpoint) = settings.endpoint {
                            println!("Auto-connecting to configured endpoint: {}", endpoint.socket_path);
                            match conn_mgr_for_init.initialize(&endpoint.socket_path).await {
                                Ok(_) => {
                                    println!("✓ RPC client initialized");
                                    let poller = Arc::new(MutationPoller::new(
                                        conn_mgr_for_init.clone(),
                                        app_handle_for_init,
                                    ));
                                    poller.start();
                                }
                                Err(e) => {
                                    eprintln!("Failed to initialize RPC client: {}", e);
                                }
                            }
                        }
                    } else {
                        println!("No endpoint configured. Waiting for user setup.");
                    }
                }
            });

            // Store connection manager in app state
            app.manage(connection_manager);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
