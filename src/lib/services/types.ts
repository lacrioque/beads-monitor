/**
 * Shared types for Tauri API
 */

export interface Issue {
	id: string;
	title: string;
	status: 'open' | 'in_progress' | 'closed';
	priority: 'P1' | 'P2' | 'P3';
	type?: string;
	assignee?: string;
	created: string;
	updated: string;
	closed?: string;
	description?: string;
	labels?: string[];
	dependencies?: string[];
}

export interface IssueStats {
	total: number;
	open: number;
	in_progress: number;
	closed: number;
	by_priority: Record<string, number>;
	by_type: Record<string, number>;
}

export interface MutationEvent {
	id: number;
	timestamp: string;
	operation: 'create' | 'update' | 'delete';
	issue_id: string;
}

export interface ConnectionStatus {
	connected: boolean;
	socket_path: string;
}
