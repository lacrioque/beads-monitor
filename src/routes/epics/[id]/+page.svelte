<script lang="ts">
	import { page } from '$app/stores';
	import { goto } from '$app/navigation';
	import { onMount } from 'svelte';
	import { fetchEpic } from '$lib/services/tauri-api';
	import {
		Card,
		CardContent,
		CardHeader,
		CardTitle,
		StatusBadge,
		PriorityBadge,
		LoadingSkeleton
	} from '$lib/components';
	import type { Issue } from '$lib/services/types';

	let epicId = $derived($page.params.id);
	let epic = $state<Issue | null>(null);
	let loading = $state(true);
	let error = $state<string | null>(null);

	async function loadEpicDetails() {
		if (!epicId) return;

		try {
			loading = true;
			error = null;
			epic = await fetchEpic(epicId);
		} catch (err) {
			error = err instanceof Error ? err.message : 'Failed to load epic details';
			console.error('Error loading epic:', err);
		} finally {
			loading = false;
		}
	}

	onMount(() => {
		loadEpicDetails();
	});

	function goBack() {
		goto('/');
	}
</script>

<div class="space-y-6">
	<!-- Back button -->
	<button
		onclick={goBack}
		class="inline-flex items-center rounded-md bg-white px-3 py-2 text-sm font-semibold text-gray-900 shadow-sm ring-1 ring-gray-300 ring-inset transition-colors hover:bg-gray-50"
	>
		<svg class="-ml-0.5 mr-1.5 h-5 w-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
			<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10 19l-7-7m0 0l7-7m-7 7h18" />
		</svg>
		Back
	</button>

	<!-- Error state -->
	{#if error}
		<Card class="border-red-200 bg-red-50">
			<CardContent class="pt-6">
				<div class="flex">
					<div class="flex-shrink-0">
						<svg class="h-5 w-5 text-red-400" viewBox="0 0 20 20" fill="currentColor">
							<path
								fill-rule="evenodd"
								d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z"
								clip-rule="evenodd"
							/>
						</svg>
					</div>
					<div class="ml-3">
						<h3 class="text-sm font-medium text-red-800">Error loading epic</h3>
						<div class="mt-2 text-sm text-red-700">
							<p>{error}</p>
						</div>
					</div>
				</div>
			</CardContent>
		</Card>
	{/if}

	<!-- Loading state -->
	{#if loading}
		<LoadingSkeleton type="card" count={2} />
	{:else if epic}
		<!-- Epic header -->
		<Card class="border-l-4 border-purple-500 bg-purple-50/30">
			<CardHeader class="pb-3">
				<div class="flex items-start justify-between">
					<div>
						<div class="mb-2 flex items-center gap-2">
							<span class="text-2xl">📦</span>
							<CardTitle class="text-2xl font-bold text-purple-700">{epic.id}</CardTitle>
						</div>
						<span
							class="inline-flex items-center rounded-md bg-purple-100 px-2.5 py-1 text-xs font-semibold text-purple-800 ring-1 ring-purple-700/20 ring-inset"
						>
							EPIC
						</span>
					</div>
					<div class="flex items-center gap-2">
						<PriorityBadge priority={epic.priority} />
						<StatusBadge status={epic.status} />
					</div>
				</div>
			</CardHeader>
			<CardContent>
				<h1 class="text-xl font-semibold text-gray-900">{epic.title}</h1>
				{#if epic.description}
					<p class="mt-3 text-sm text-gray-600 whitespace-pre-wrap">{epic.description}</p>
				{/if}
				<div class="mt-4 flex gap-4 text-sm text-gray-500">
					<div>
						<span class="font-medium">Created:</span>
						{new Date(epic.created).toLocaleDateString()}
					</div>
					<div>
						<span class="font-medium">Updated:</span>
						{new Date(epic.updated).toLocaleDateString()}
					</div>
					{#if epic.closed}
						<div>
							<span class="font-medium">Closed:</span>
							{new Date(epic.closed).toLocaleDateString()}
						</div>
					{/if}
				</div>
			</CardContent>
		</Card>

		<!-- Coming Soon Message -->
		<Card>
			<CardContent class="py-12 text-center">
				<svg
					class="mx-auto h-12 w-12 text-gray-400"
					fill="none"
					stroke="currentColor"
					viewBox="0 0 24 24"
				>
					<path
						stroke-linecap="round"
						stroke-linejoin="round"
						stroke-width="2"
						d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2"
					/>
				</svg>
				<h3 class="mt-2 text-sm font-medium text-gray-900">Epic Child Issues Coming Soon</h3>
				<p class="mt-1 text-sm text-gray-500">
					Child issue listing and statistics will be available once the epic endpoint is fully
					implemented in the beads daemon.
				</p>
			</CardContent>
		</Card>
	{/if}
</div>
