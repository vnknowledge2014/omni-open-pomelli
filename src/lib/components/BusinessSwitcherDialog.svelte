<script lang="ts">
	import { goto } from '$app/navigation';
	import { appState, attachDialogLightDismiss } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';

	let dialogEl = $state<HTMLDialogElement | null>(null);

	$effect(() => {
		if (!dialogEl) return;
		const cleanup = attachDialogLightDismiss(dialogEl);
		if (appState.switchBusinessOpen && !dialogEl.open) {
			dialogEl.showModal();
		} else if (!appState.switchBusinessOpen && dialogEl.open) {
			dialogEl.close();
		}
		return cleanup;
	});

	async function activate(id: string) {
		try {
			await pomelliGap.activateBusiness(id);
			await appState.refreshBusinesses();
			appState.switchBusinessOpen = false;
			appState.toast('Switched Business Profile');
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'Failed to switch business');
		}
	}
</script>

<dialog
	bind:this={dialogEl}
	class="pomelli-dialog narrow"
	closedby="any"
	aria-labelledby="biz-sw-title"
	onclose={() => (appState.switchBusinessOpen = false)}
>
	<div class="sw-head">
		<h2 id="biz-sw-title" class="pomelli-heading" style="font-size:22px;">Switch Business Profile</h2>
		<button type="button" class="btn-icon" aria-label="Close" onclick={() => (appState.switchBusinessOpen = false)}>
			<span class="material-symbols-outlined">close</span>
		</button>
	</div>
	<div class="sw-body">
		{#if appState.businesses.length === 0}
			<p class="sw-empty">No Business Profiles yet.</p>
		{:else}
			{#each appState.businesses as b (b.id)}
				<button
					type="button"
					class={['biz-row', b.id === appState.activeBusiness?.id && 'active']}
					onclick={() => activate(b.id)}
				>
					<div class="biz-meta">
						<div class="biz-avatar">{b.name.slice(0, 1).toUpperCase()}</div>
						<div class="biz-text">
							<div class="biz-name">{b.name}</div>
							<div class="biz-url">{b.url || 'Created without website'}</div>
						</div>
					</div>
					{#if b.id === appState.activeBusiness?.id}
						<span class="chip chip-lime">Active</span>
					{/if}
				</button>
			{/each}
		{/if}
		<button
			type="button"
			class="btn-pill btn-primary sw-add"
			onclick={() => {
				appState.switchBusinessOpen = false;
				goto('/onboarding?step=url');
			}}
		>
			<span class="material-symbols-outlined" style="font-size:18px;">add</span>
			New Business Profile
		</button>
	</div>
</dialog>

<style>
	.sw-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 22px 24px 14px;
	}
	.sw-body {
		padding: 4px 24px 24px;
		display: flex;
		flex-direction: column;
		gap: 10px;
		overflow-y: auto;
	}
	.sw-empty {
		color: var(--pomelli-muted);
		margin: 8px 0;
		text-align: center;
	}
	.biz-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 14px;
		border-radius: 14px;
		background: #1a1b1c;
		border: 1px solid var(--pomelli-border-subtle);
		text-align: left;
		cursor: pointer;
		transition: background-color 0.14s ease, border-color 0.14s ease;
	}
	.biz-row:hover {
		background: rgba(255, 255, 255, 0.06);
		border-color: var(--pomelli-border-strong);
	}
	.biz-row.active {
		border-color: rgba(197, 209, 140, 0.55);
		background: rgba(197, 209, 140, 0.09);
	}
	.biz-meta {
		display: flex;
		align-items: center;
		gap: 12px;
		min-width: 0;
	}
	.biz-avatar {
		width: 34px;
		height: 34px;
		border-radius: 10px;
		background: var(--pomelli-secondary-container);
		color: var(--pomelli-primary);
		font-weight: 700;
		font-size: 13px;
		display: grid;
		place-items: center;
		flex-shrink: 0;
	}
	.biz-text {
		min-width: 0;
	}
	.biz-name {
		font-weight: 600;
		font-size: 14px;
		color: #f3f3ee;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.biz-url {
		font-size: 12px;
		color: var(--pomelli-muted);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.sw-add {
		margin-top: 8px;
		width: 100%;
	}
</style>
