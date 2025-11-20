<script lang="ts">
	import '../app.css';
	import favicon from '$lib/assets/favicon.svg';
	import Navigation from '$lib/components/Navigation.svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/stores';
	import { isConfigured } from '$lib/services/tauri-api';
	import { onMount } from 'svelte';

	let { children } = $props();
	let checkingConfig = $state(true);
	let configured = $state(false);

	onMount(async () => {
		try {
			configured = await isConfigured();

			// If not configured and not on onboarding page, redirect
			if (!configured && !$page.url.pathname.startsWith('/onboarding')) {
				goto('/onboarding');
			}
		} catch (error) {
			console.error('Failed to check configuration:', error);
		} finally {
			checkingConfig = false;
		}
	});
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<title>Beads Monitor - Real-time Issue Tracking</title>
</svelte:head>

{#if checkingConfig}
	<div class="flex min-h-screen items-center justify-center">
		<div class="text-center">
			<div class="inline-block h-8 w-8 animate-spin rounded-full border-4 border-solid border-purple-600 border-r-transparent"></div>
			<p class="mt-4 text-gray-600">Loading...</p>
		</div>
	</div>
{:else}
	<div class="min-h-screen bg-gray-50">
		{#if $page.url.pathname !== '/onboarding'}
			<Navigation />
		{/if}

		<main class={$page.url.pathname === '/onboarding' ? '' : 'mx-auto max-w-7xl px-4 py-8 sm:px-6 lg:px-8'}>
			{@render children()}
		</main>
	</div>
{/if}
