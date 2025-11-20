/**
 * Tauri API Service
 * Wrapper around Tauri IPC commands
 */

import { invoke } from '@tauri-apps/api/core';
import type { Issue, IssueStats, MutationEvent } from './types';

/**
 * Get RPC connection status
 */
export async function getConnectionStatus(): Promise<boolean> {
	return invoke<boolean>('get_connection_status');
}

/**
 * List all issues with optional filters
 */
export async function fetchIssues(filters?: {
	status?: string;
	priority?: string;
	type?: string;
}): Promise<Issue[]> {
	return invoke<Issue[]>('list_issues', {
		status: filters?.status,
		priority: filters?.priority,
		issueType: filters?.type
	});
}

/**
 * Get a specific issue by ID
 */
export async function fetchIssue(id: string): Promise<Issue> {
	return invoke<Issue>('get_issue', { id });
}

/**
 * Get ready issues (no blockers)
 */
export async function fetchReady(): Promise<Issue[]> {
	return invoke<Issue[]>('get_ready_issues');
}

/**
 * Get issue statistics
 */
export async function fetchStats(): Promise<IssueStats> {
	return invoke<IssueStats>('get_stats');
}

/**
 * Get mutation events since a specific timestamp
 */
export async function fetchMutations(since: number = 0): Promise<MutationEvent[]> {
	return invoke<MutationEvent[]>('get_mutations', { since });
}

/**
 * Get epic details with children
 */
export async function fetchEpic(id: string): Promise<Issue> {
	return invoke<Issue>('get_epic', { id });
}

/**
 * Settings API
 */

export interface EndpointConfig {
	socket_path: string;
	label?: string;
}

export interface AppSettings {
	endpoint?: EndpointConfig;
	configured: boolean;
}

/**
 * Check if the app has been configured with an endpoint
 */
export async function isConfigured(): Promise<boolean> {
	return invoke<boolean>('is_configured');
}

/**
 * Get application settings
 */
export async function getSettings(): Promise<AppSettings> {
	return invoke<AppSettings>('get_settings');
}

/**
 * Save endpoint configuration
 */
export async function saveEndpoint(socketPath: string, label?: string): Promise<void> {
	return invoke<void>('save_endpoint', { socketPath, label });
}

/**
 * Connect to a beads daemon endpoint
 */
export async function connectToEndpoint(socketPath: string): Promise<void> {
	return invoke<void>('connect_to_endpoint', { socketPath });
}
