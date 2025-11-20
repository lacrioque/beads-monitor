<script lang="ts">
	import { goto } from '$app/navigation';
	import { saveEndpoint, connectToEndpoint } from '$lib/services/tauri-api';

	let socketPath = $state('.beads/bd.sock');
	let label = $state('');
	let error = $state('');
	let loading = $state(false);

	async function handleSubmit() {
		error = '';
		loading = true;

		try {
			// Save the endpoint configuration
			await saveEndpoint(socketPath, label || undefined);

			// Try to connect to the endpoint
			await connectToEndpoint(socketPath);

			// Navigate to the main page
			goto('/');
		} catch (err) {
			error = err instanceof Error ? err.message : String(err);
		} finally {
			loading = false;
		}
	}

	function handleSkip() {
		// Save as configured but don't connect
		saveEndpoint(socketPath, label || undefined)
			.then(() => goto('/'))
			.catch((err) => {
				error = err instanceof Error ? err.message : String(err);
			});
	}
</script>

<div class="flex min-h-screen items-center justify-center bg-gradient-to-br from-purple-50 to-blue-50 p-4">
	<div class="w-full max-w-md rounded-lg bg-white p-8 shadow-xl">
		<div class="mb-8 text-center">
			<div class="mb-4 inline-flex h-16 w-16 items-center justify-center rounded-full bg-purple-100">
				<svg
					class="h-8 w-8 text-purple-600"
					fill="none"
					stroke="currentColor"
					viewBox="0 0 24 24"
				>
					<path
						stroke-linecap="round"
						stroke-linejoin="round"
						stroke-width="2"
						d="M13 10V3L4 14h7v7l9-11h-7z"
					/>
				</svg>
			</div>
			<h1 class="text-2xl font-bold text-gray-900">Welcome to Beads Monitor</h1>
			<p class="mt-2 text-gray-600">Configure your beads daemon endpoint to get started</p>
		</div>

		<form onsubmit={handleSubmit} class="space-y-6">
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

			<div class="flex gap-3">
				<button
					type="submit"
					disabled={loading}
					class="flex-1 rounded-md bg-purple-600 px-4 py-2 text-white hover:bg-purple-700 focus:outline-none focus:ring-2 focus:ring-purple-500 focus:ring-offset-2 disabled:opacity-50"
				>
					{loading ? 'Connecting...' : 'Connect'}
				</button>
				<button
					type="button"
					onclick={handleSkip}
					disabled={loading}
					class="rounded-md border border-gray-300 bg-white px-4 py-2 text-gray-700 hover:bg-gray-50 focus:outline-none focus:ring-2 focus:ring-purple-500 focus:ring-offset-2 disabled:opacity-50"
				>
					Skip
				</button>
			</div>
		</form>

		<div class="mt-6 rounded-md bg-blue-50 p-4">
			<div class="flex">
				<div class="flex-shrink-0">
					<svg class="h-5 w-5 text-blue-400" fill="currentColor" viewBox="0 0 20 20">
						<path
							fill-rule="evenodd"
							d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-7-4a1 1 0 11-2 0 1 1 0 012 0zM9 9a1 1 0 000 2v3a1 1 0 001 1h1a1 1 0 100-2v-3a1 1 0 00-1-1H9z"
							clip-rule="evenodd"
						/>
					</svg>
				</div>
				<div class="ml-3">
					<p class="text-sm text-blue-800">
						Make sure the beads daemon is running before connecting. You can change this endpoint
						later in Settings.
					</p>
				</div>
			</div>
		</div>
	</div>
</div>
