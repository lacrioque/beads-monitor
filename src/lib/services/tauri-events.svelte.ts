/**
 * Tauri Events Service
 * Manages Tauri event listeners with Svelte 5 reactive state
 */

import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { MutationEvent, ConnectionStatus } from './types';

class TauriEventsService {
	// Reactive state
	connected = $state(false);
	mutations = $state<MutationEvent[]>([]);
	lastMutation = $state<MutationEvent | null>(null);
	connectionStatus = $state<ConnectionStatus>({ connected: false, socket_path: '' });

	private unlistenFns: UnlistenFn[] = [];

	async initialize() {
		// Listen for mutation events
		const unlistenMutation = await listen<MutationEvent>('mutation', (event) => {
			this.lastMutation = event.payload;
			this.mutations = [...this.mutations, event.payload];
		});
		this.unlistenFns.push(unlistenMutation);

		// Listen for batch mutations
		const unlistenMutations = await listen<MutationEvent[]>('mutations', (event) => {
			this.mutations = [...this.mutations, ...event.payload];
			if (event.payload.length > 0) {
				this.lastMutation = event.payload[event.payload.length - 1];
			}
		});
		this.unlistenFns.push(unlistenMutations);

		// Listen for connection status changes
		const unlistenStatus = await listen<ConnectionStatus>('connection-status', (event) => {
			this.connectionStatus = event.payload;
			this.connected = event.payload.connected;
		});
		this.unlistenFns.push(unlistenStatus);

		console.log('✓ Tauri event listeners initialized');
	}

	clearMutations() {
		this.mutations = [];
		this.lastMutation = null;
	}

	async cleanup() {
		for (const unlisten of this.unlistenFns) {
			unlisten();
		}
		this.unlistenFns = [];
	}
}

// Singleton instance
export const tauriEventsService = new TauriEventsService();

// Auto-initialize when imported
if (typeof window !== 'undefined') {
	tauriEventsService.initialize().catch((error) => {
		console.error('Failed to initialize Tauri events:', error);
	});
}
