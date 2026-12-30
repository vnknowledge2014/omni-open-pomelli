<script lang="ts">
	import '$lib/styles/pomelli.css';
	import { onMount } from 'svelte';
	import { appState } from '$lib/client/state.svelte';
	import ProviderHubDialog from '$lib/components/ProviderHubDialog.svelte';
	import ReaLedgerDialog from '$lib/components/ReaLedgerDialog.svelte';
	import BusinessSwitcherDialog from '$lib/components/BusinessSwitcherDialog.svelte';

	let { children } = $props();

	let toneIcon = $derived(
		appState.toastTone === 'error'
			? 'error'
			: appState.toastTone === 'warning'
				? 'warning'
				: appState.toastTone === 'info'
					? 'graphic_eq'
					: 'check_circle'
	);
	let toneColor = $derived(
		appState.toastTone === 'error'
			? '#ff9b9b'
			: appState.toastTone === 'warning'
				? '#ffd584'
				: appState.toastTone === 'info'
					? '#9cc2ff'
					: 'var(--pomelli-primary)'
	);

	onMount(() => {
		void appState.bootstrap();
	});
</script>

{@render children()}

<ProviderHubDialog />
<ReaLedgerDialog />
<BusinessSwitcherDialog />

{#if appState.toastMessage}
	<div class={['pomelli-toast', `toast-${appState.toastTone}`]} role={appState.toastTone === 'error' ? 'alert' : 'status'} aria-live="polite">
		<span class="material-symbols-outlined" style="color: {toneColor}; font-size: 18px;">{toneIcon}</span>
		<span>{appState.toastMessage}</span>
	</div>
{/if}
