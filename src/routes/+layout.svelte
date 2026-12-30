<script lang="ts">
	import '$lib/styles/pomelli.css';
	import { onMount } from 'svelte';
	import { appState } from '$lib/client/state.svelte';
	import ProviderHubDialog from '$lib/components/ProviderHubDialog.svelte';
	import ReaLedgerDialog from '$lib/components/ReaLedgerDialog.svelte';
	import BusinessSwitcherDialog from '$lib/components/BusinessSwitcherDialog.svelte';

	let { children } = $props();

	onMount(() => {
		void appState.bootstrap();
	});
</script>

{@render children()}

<ProviderHubDialog />
<ReaLedgerDialog />
<BusinessSwitcherDialog />

{#if appState.toastMessage}
	<div class="pomelli-toast" role="status" aria-live="polite">
		<span class="material-symbols-outlined" style="color: var(--pomelli-primary); font-size: 18px;">check_circle</span>
		<span>{appState.toastMessage}</span>
	</div>
{/if}
