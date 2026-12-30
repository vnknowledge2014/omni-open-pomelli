<script lang="ts">
	import { i18n, LOCALES, type LocaleCode } from '$lib/i18n/index.svelte';

	let { id = 'locale-switcher-popover', compact = false }: { id?: string; compact?: boolean } =
		$props();

	let popEl = $state<HTMLElement | null>(null);
	const anchorName = $derived(`--${id}-anchor`);

	function pick(code: LocaleCode) {
		i18n.setLocale(code);
		try {
			popEl?.hidePopover?.();
		} catch {
			// popover already closed
		}
	}
</script>

<button
	type="button"
	class={['locale-pill', compact && 'compact']}
	style="anchor-name:{anchorName};"
	popovertarget={id}
	aria-label="{i18n.t('topbar.language')}: {i18n.meta.label}"
	title="{i18n.t('topbar.language')} ({i18n.meta.nativeLabel})"
	data-tour="locale-switcher"
>
	<span class="material-symbols-outlined" style="font-size:16px;">translate</span>
	<span>{i18n.meta.short}</span>
</button>

<div
	{id}
	bind:this={popEl}
	popover="auto"
	class="pomelli-popover anchored locale-popover"
	style="position-anchor:{anchorName};"
	role="menu"
	aria-label={i18n.t('topbar.language')}
>
	{#each LOCALES as loc (loc.code)}
		<button
			type="button"
			role="menuitemradio"
			aria-checked={i18n.locale === loc.code}
			class={['popover-item', i18n.locale === loc.code && 'loc-active']}
			onclick={() => pick(loc.code)}
		>
			<span class="loc-code">{loc.short}</span>
			<span class="loc-name">{loc.nativeLabel}</span>
			{#if i18n.locale === loc.code}
				<span class="material-symbols-outlined loc-check">check</span>
			{/if}
		</button>
	{/each}
</div>

<style>
	.locale-pill {
		height: 34px;
		padding: 0 11px;
		border-radius: 999px;
		border: 1px solid rgba(255, 255, 255, 0.12);
		background: rgba(255, 255, 255, 0.05);
		color: #e6e8e4;
		font-size: 12px;
		font-weight: 600;
		letter-spacing: 0.03em;
		display: inline-flex;
		align-items: center;
		gap: 5px;
		cursor: pointer;
		white-space: nowrap;
		transition: background-color 0.14s ease, border-color 0.14s ease;
	}
	.locale-pill.compact {
		height: 32px;
		padding: 0 10px;
	}
	.locale-pill:hover {
		background: rgba(255, 255, 255, 0.11);
		border-color: rgba(197, 209, 140, 0.36);
	}
	.locale-popover {
		min-width: 168px;
	}
	@supports (position-area: block-end) {
		.locale-popover {
			position-area: block-end span-inline-start;
		}
	}
	.loc-active {
		background: rgba(197, 209, 140, 0.14);
		color: var(--pomelli-primary);
	}
	.loc-code {
		font-family: var(--font-mono);
		font-size: 11px;
		font-weight: 700;
		min-width: 24px;
		opacity: 0.85;
	}
	.loc-name {
		flex: 1;
	}
	.loc-check {
		font-size: 16px;
		color: var(--pomelli-primary);
	}
</style>
