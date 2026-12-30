<script lang="ts">
	import '$lib/styles/pomelli.css';
	import { onMount } from 'svelte';
	import { appState } from '$lib/client/state.svelte';
	import { tour } from '$lib/client/tour.svelte';
	import { i18n } from '$lib/i18n/index.svelte';
	import ProviderHubDialog from '$lib/components/ProviderHubDialog.svelte';
	import ReaLedgerDialog from '$lib/components/ReaLedgerDialog.svelte';
	import BusinessSwitcherDialog from '$lib/components/BusinessSwitcherDialog.svelte';
	import TourAndDemoHub from '$lib/components/TourAndDemoHub.svelte';
	import SpotlightTourOverlay from '$lib/components/SpotlightTourOverlay.svelte';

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

	function handleGlobalKeydown(e: KeyboardEvent) {
		const target = e.target as HTMLElement | null;
		const tag = target?.tagName?.toLowerCase();
		if (tag === 'input' || tag === 'textarea' || tag === 'select' || target?.isContentEditable) {
			return;
		}
		if (e.key === '?' && e.shiftKey) {
			e.preventDefault();
			tour.openHub('guide');
		}
	}

	onMount(() => {
		i18n.init();
		void appState.bootstrap();
	});
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

{@render children()}

<ProviderHubDialog />
<ReaLedgerDialog />
<BusinessSwitcherDialog />
<TourAndDemoHub />
<SpotlightTourOverlay />

{#if appState.toastMessage}
	<div class={['pomelli-toast', `toast-${appState.toastTone}`]} role={appState.toastTone === 'error' ? 'alert' : 'status'} aria-live="polite">
		<span class="material-symbols-outlined" style="color: {toneColor}; font-size: 18px;">{toneIcon}</span>
		<span>{appState.toastMessage}</span>
	</div>
{/if}
