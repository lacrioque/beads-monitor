<script lang="ts">
	import { tauriEventsService } from '$lib/services/tauri-events.svelte';
	import { getSettings, saveEndpoint, connectToEndpoint } from '$lib/services/tauri-api';
	import type { AppSettings } from '$lib/services/tauri-api';
	import { onMount } from 'svelte';
	import {
		Card,
		CardContent,
		CardHeader,
		CardTitle,
		CardDescription,
		Badge
	} from '$lib/components';

	let connectionStatus = $derived(tauriEventsService.connectionStatus);
	let connected = $derived(tauriEventsService.connected);

	let settings = $state<AppSettings | null>(null);
	let socketPath = $state('.beads/bd.sock');
	let label = $state('');
	let saving = $state(false);
	let error = $state('');
	let success = $state('');

	onMount(async () => {
		try {
			settings = await getSettings();
			if (settings.endpoint) {
				socketPath = settings.endpoint.socket_path;
				label = settings.endpoint.label || '';
			}
		} catch (err) {
			console.error('Failed to load settings:', err);
		}
	});

	async function handleSaveAndConnect() {
		error = '';
		success = '';
		saving = true;

		try {
			await saveEndpoint(socketPath, label || undefined);
			await connectToEndpoint(socketPath);
			success = 'Endpoint saved and connected successfully!';
			setTimeout(() => (success = ''), 3000);
		} catch (err) {
			error = err instanceof Error ? err.message : String(err);
		} finally {
			saving = false;
		}
	}

	async function handleSave() {
		error = '';
		success = '';
		saving = true;

		try {
			await saveEndpoint(socketPath, label || undefined);
			success = 'Endpoint saved successfully!';
			setTimeout(() => (success = ''), 3000);
		} catch (err) {
			error = err instanceof Error ? err.message : String(err);
		} finally {
			saving = false;
		}
	}
</script>

<div class="space-y-6">
	<!-- Page header -->
	<div>
		<h1 class="text-3xl font-bold text-gray-900">Settings</h1>
		<p class="mt-2 text-sm text-gray-700">Configure your Beads Monitor application</p>
	</div>

	<!-- Connection Status Card -->
	<Card>
		<CardHeader>
			<CardTitle>Connection Status</CardTitle>
			<CardDescription>Current connection to beads daemon</CardDescription>
		</CardHeader>
		<CardContent>
			<div class="space-y-4">
				<div class="flex items-center justify-between">
					<span class="text-sm font-medium text-gray-700">Status</span>
					<Badge variant={connected ? 'default' : 'secondary'} class={connected ? 'bg-green-100 text-green-800' : 'bg-gray-100 text-gray-800'}>
						{connected ? 'Connected' : 'Disconnected'}
					</Badge>
				</div>
				<div class="flex items-center justify-between">
					<span class="text-sm font-medium text-gray-700">Socket Path</span>
					<span class="text-sm text-gray-600">{connectionStatus.socket_path || '.beads/bd.sock'}</span>
				</div>
			</div>
		</CardContent>
	</Card>

	<!-- Endpoint Management -->
	<Card>
		<CardHeader>
			<CardTitle>Endpoint Management</CardTitle>
			<CardDescription>Configure your beads RPC daemon endpoint</CardDescription>
		</CardHeader>
		<CardContent>
			<form class="space-y-4" onsubmit={(e) => { e.preventDefault(); handleSaveAndConnect(); }}>
				<div>
					<label for="socketPath" class="block text-sm font-medium text-gray-700">
						Socket Path
					</label>
					<input
						type="text"
						id="socketPath"
						bind:value={socketPath}
						placeholder=".beads/bd.sock"
						class="mt-1 block w-full rounded-md border border-gray-300 px-3 py-2 shadow-sm focus:border-purple-500 focus:outline-none focus:ring-purple-500"
						required
					/>
					<p class="mt-1 text-xs text-gray-500">
						Path to the beads daemon Unix socket (relative or absolute)
					</p>
				</div>

				<div>
					<label for="label" class="block text-sm font-medium text-gray-700">
						Label (Optional)
					</label>
					<input
						type="text"
						id="label"
						bind:value={label}
						placeholder="My Project"
						class="mt-1 block w-full rounded-md border border-gray-300 px-3 py-2 shadow-sm focus:border-purple-500 focus:outline-none focus:ring-purple-500"
					/>
					<p class="mt-1 text-xs text-gray-500">
						A friendly name for this endpoint (e.g., "Production", "Development")
					</p>
				</div>

				{#if error}
					<div class="rounded-md bg-red-50 p-4">
						<div class="flex">
							<div class="flex-shrink-0">
								<svg class="h-5 w-5 text-red-400" fill="currentColor" viewBox="0 0 20 20">
									<path
										fill-rule="evenodd"
										d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z"
										clip-rule="evenodd"
									/>
								</svg>
							</div>
							<div class="ml-3">
								<p class="text-sm text-red-800">{error}</p>
							</div>
						</div>
					</div>
				{/if}

				{#if success}
					<div class="rounded-md bg-green-50 p-4">
						<div class="flex">
							<div class="flex-shrink-0">
								<svg class="h-5 w-5 text-green-400" fill="currentColor" viewBox="0 0 20 20">
									<path
										fill-rule="evenodd"
										d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z"
										clip-rule="evenodd"
									/>
								</svg>
							</div>
							<div class="ml-3">
								<p class="text-sm text-green-800">{success}</p>
							</div>
						</div>
					</div>
				{/if}

				<div class="flex gap-3">
					<button
						type="submit"
						disabled={saving}
						class="flex-1 rounded-md bg-purple-600 px-4 py-2 text-white hover:bg-purple-700 focus:outline-none focus:ring-2 focus:ring-purple-500 focus:ring-offset-2 disabled:opacity-50"
					>
						{saving ? 'Saving...' : 'Save & Connect'}
					</button>
					<button
						type="button"
						onclick={handleSave}
						disabled={saving}
						class="rounded-md border border-gray-300 bg-white px-4 py-2 text-gray-700 hover:bg-gray-50 focus:outline-none focus:ring-2 focus:ring-purple-500 focus:ring-offset-2 disabled:opacity-50"
					>
						Save Only
					</button>
				</div>
			</form>
		</CardContent>
	</Card>

	<!-- Application Info -->
	<Card>
		<CardHeader>
			<CardTitle>Application Information</CardTitle>
		</CardHeader>
		<CardContent>
			<dl class="space-y-3">
				<div class="flex items-center justify-between">
					<dt class="text-sm font-medium text-gray-500">Version</dt>
					<dd class="text-sm text-gray-900">0.1.0</dd>
				</div>
				<div class="flex items-center justify-between">
					<dt class="text-sm font-medium text-gray-500">Framework</dt>
					<dd class="text-sm text-gray-900">Tauri v2 + SvelteKit</dd>
				</div>
				<div class="flex items-center justify-between">
					<dt class="text-sm font-medium text-gray-500">Default Socket</dt>
					<dd class="text-sm text-gray-900">.beads/bd.sock</dd>
				</div>
			</dl>
		</CardContent>
	</Card>
</div>
