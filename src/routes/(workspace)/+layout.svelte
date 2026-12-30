<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import LabsFlask from '$lib/components/LabsFlask.svelte';
	import LocaleSwitcher from '$lib/components/LocaleSwitcher.svelte';
	import PomelliAgentPanel from '$lib/components/PomelliAgentPanel.svelte';
	import { appState } from '$lib/client/state.svelte';
	import { tour } from '$lib/client/tour.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import { t, type TranslationKey } from '$lib/i18n/index.svelte';

	let { children } = $props();
	let navExpanded = $state(false);
	let bdnaOpen = $state(false);

	const pathname = $derived(page.url.pathname);

	$effect(() => {
		void pathname;
		bdnaOpen = false;
	});

	const navItems: Array<{
		id: string;
		labelKey: TranslationKey;
		href: string;
		icon: string;
		badgeKey?: TranslationKey;
	}> = [
		{ id: 'bdna', labelKey: 'nav.bdna', href: '/bdna', icon: 'genetics' },
		{ id: 'campaigns', labelKey: 'nav.campaigns', href: '/campaigns', icon: 'campaign' },
		{ id: 'photoshoot', labelKey: 'nav.photoshoot', href: '/photoshoot', icon: 'photo_camera' },
		{ id: 'video', labelKey: 'nav.video', href: '/video', icon: 'smart_display', badgeKey: 'nav.badgeNew' },
		{ id: 'brand-book', labelKey: 'nav.brandBook', href: '/brand-book', icon: 'menu_book' },
		{ id: 'website', labelKey: 'nav.website', href: '/website', icon: 'web' },
		{ id: 'growth', labelKey: 'nav.growth', href: '/growth', icon: 'travel_explore', badgeKey: 'nav.badgePro' }
	];

	function isActive(href: string): boolean {
		return pathname === href || pathname.startsWith(`${href}/`);
	}

	function closeMoreMenu() {
		document.getElementById('ws-more-menu')?.hidePopover?.();
	}

	async function resetBusiness() {
		const b = appState.activeBusiness;
		if (!b) return;
		if (!confirm(`Reset "${b.name}"? This removes the profile and its generated items.`)) return;
		await pomelliGap.deleteBusiness(b.id);
		await appState.refreshBusinesses();
		goto('/onboarding?step=url');
	}

	async function downloadData() {
		const b = appState.activeBusiness;
		if (!b) return;
		try {
			const bundleJson = await pomelliGap.exportBusiness(b.id);
			const blob = new Blob([bundleJson], { type: 'application/json' });
			const url = URL.createObjectURL(blob);
			const a = document.createElement('a');
			a.href = url;
			a.download = `${b.name.toLowerCase().replace(/[^a-z0-9]+/g, '-')}-pomelli-data.json`;
			a.click();
			setTimeout(() => URL.revokeObjectURL(url), 1000);
			appState.toast('Exported Business Data bundle');
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'Export failed');
		}
	}

	function handleWindowKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape' && bdnaOpen) {
			bdnaOpen = false;
		}
	}

	function handleBdnaFocusOut(e: FocusEvent) {
		const current = e.currentTarget as HTMLElement | null;
		const next = e.relatedTarget as Node | null;
		if (current && (!next || !current.contains(next))) {
			bdnaOpen = false;
		}
	}
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<div class="ws-root">
	{#if !appState.bannerDismissed}
		<div class="launch-banner no-print">
			<div class="launch-banner-inner">
				<span class="material-symbols-outlined" style="font-size:17px;">campaign</span>
				<span>{t('nav.banner')}</span>
				<a href="/video" class="launch-banner-link">{t('nav.bannerCta')}</a>
			</div>
			<button
				type="button"
				class="btn-icon launch-banner-close"
				aria-label={t('nav.dismiss')}
				onclick={() => {
					appState.bannerDismissed = true;
					void pomelliGap.setAppSetting('banner_dismissed', true);
				}}
			>
				<span class="material-symbols-outlined" style="font-size:17px;">close</span>
			</button>
		</div>
	{/if}

	<div class="ws-body">
		<!-- Left Navigation Rail (1:1 Google Pomelli proportions) -->
		<aside class={['nav-rail', 'no-print', navExpanded && 'expanded']}>
			<div class="rail-tooltip-anchor">
				<button
					type="button"
					class="rail-logo"
					aria-label={navExpanded ? t('nav.collapse') : t('nav.expand')}
					onclick={() => (navExpanded = !navExpanded)}
				>
					{#if navExpanded}
						<LabsFlask size={22} />
						<span class="rail-brand-title">Pomelli</span>
						<span class="material-symbols-outlined rail-collapse-icon">left_panel_close</span>
					{:else}
						<LabsFlask size={24} />
					{/if}
				</button>
				{#if !navExpanded}
					<span class="rail-tooltip" role="tooltip">{t('nav.expandTooltip')}</span>
				{/if}
			</div>

			<nav class="rail-nav" aria-label="Workspace navigation">
				{#each navItems as item (item.id)}
					{#if item.id === 'bdna'}
						<div
							class="rail-group"
							role="none"
							onmouseenter={() => {
								if (!navExpanded) bdnaOpen = true;
							}}
							onmouseleave={() => (bdnaOpen = false)}
							onfocusout={handleBdnaFocusOut}
						>
							<button
								type="button"
								class={['rail-item', isActive('/bdna') && 'active']}
								aria-expanded={bdnaOpen}
								aria-haspopup="menu"
								onclick={() => {
									if (navExpanded) {
										bdnaOpen = !bdnaOpen;
									} else {
										bdnaOpen = false;
										goto('/bdna');
									}
								}}
								onfocus={() => {
									if (!navExpanded) bdnaOpen = true;
								}}
							>
								<span class="material-symbols-outlined">{item.icon}</span>
								{#if navExpanded}
									<span class="rail-label">{t(item.labelKey)}</span>
									<span class="material-symbols-outlined rail-chevron">
										{bdnaOpen ? 'expand_less' : 'expand_more'}
									</span>
								{/if}
							</button>

							{#if navExpanded && bdnaOpen}
								<div class="rail-sub">
									<a
										href="/bdna"
										class={[pathname === '/bdna' && 'sub-active']}
										onclick={() => (bdnaOpen = false)}
									>
										{t('nav.bdnaOverview')}
									</a>
									<a
										href="/bdna/catalog"
										class={[pathname === '/bdna/catalog' && 'sub-active']}
										onclick={() => (bdnaOpen = false)}
									>
										<span>{t('nav.bdnaCatalog')}</span>
										<span class="dot"></span>
									</a>
									<a
										href="/bdna/assets"
										class={[pathname === '/bdna/assets' && 'sub-active']}
										onclick={() => (bdnaOpen = false)}
									>
										{t('nav.bdnaAssets')}
									</a>
								</div>
							{:else if !navExpanded && bdnaOpen}
								<!-- Invisible hover bridge keeps flyout open while cursor crosses gap -->
								<div class="rail-flyout-bridge">
									<div class="rail-flyout" role="menu" tabindex="-1" aria-label={t('nav.bdna')}>
										<div class="rail-flyout-title">{t('nav.bdna')}</div>
										<a
											href="/bdna"
											role="menuitem"
											class={[pathname === '/bdna' && 'sub-active']}
											onclick={() => (bdnaOpen = false)}
										>
											{t('nav.bdnaOverview')}
										</a>
										<a
											href="/bdna/catalog"
											role="menuitem"
											class={[pathname === '/bdna/catalog' && 'sub-active']}
											onclick={() => (bdnaOpen = false)}
										>
											<span>{t('nav.bdnaCatalog')}</span>
											<span class="dot"></span>
										</a>
										<a
											href="/bdna/assets"
											role="menuitem"
											class={[pathname === '/bdna/assets' && 'sub-active']}
											onclick={() => (bdnaOpen = false)}
										>
											{t('nav.bdnaAssets')}
										</a>
									</div>
								</div>
							{/if}
						</div>
					{:else}
						<div class="rail-tooltip-anchor">
							<a
								href={item.href}
								class={['rail-item', isActive(item.href) && 'active']}
								aria-current={isActive(item.href) ? 'page' : undefined}
								aria-label={navExpanded ? undefined : t(item.labelKey)}
							>
								<span class="material-symbols-outlined">{item.icon}</span>
								{#if navExpanded}
									<span class="rail-label">{t(item.labelKey)}</span>
									{#if item.badgeKey}
										<span class="new-badge">{t(item.badgeKey)}</span>
									{/if}
								{/if}
							</a>
							{#if !navExpanded}
								<span class="rail-tooltip" role="tooltip">{t(item.labelKey)}</span>
							{/if}
						</div>
					{/if}
				{/each}
			</nav>

			<div class="rail-tooltip-anchor">
				<button
					type="button"
					class="rail-bottom"
					aria-label={t('topbar.menuSwitchBrand')}
					onclick={() => (appState.switchBusinessOpen = true)}
				>
					<span class="rail-g-mark">G</span>
					{#if navExpanded}
						<span class="rail-biz-name">
							{appState.activeBusiness?.name || t('nav.switchBrand')}
						</span>
					{/if}
				</button>
				{#if !navExpanded}
					<span class="rail-tooltip" role="tooltip">
						{appState.activeBusiness?.name || t('nav.switchBrand')}
					</span>
				{/if}
			</div>
		</aside>

		<!-- Main Workspace Area -->
		<div class="ws-main">
			<header class="ws-topbar no-print">
				<div class="topbar-actions">
					<button
						type="button"
						class="provider-pill tour-topbar-pill"
						data-tour="tour-trigger"
						title={t('topbar.tourDemoTitle')}
						onclick={() => tour.openHub('guide')}
					>
						<span class="material-symbols-outlined" style="font-size:15px; color:var(--pomelli-primary);">school</span>
						<span class="provider-pill-text">{t('topbar.tourDemo')}</span>
					</button>

					<LocaleSwitcher id="ws-locale-popover" compact />

					<button
						type="button"
						class="provider-pill"
						data-tour="provider-pill"
						title={t('topbar.providersTitle')}
						onclick={() => {
							appState.providerHubTab = 'routing';
							appState.providerHubOpen = true;
						}}
					>
						<span class="provider-dot" aria-hidden="true"></span>
						<span class="provider-pill-text">{appState.activeChatLabel}</span>
					</button>

					<button
						type="button"
						class={['btn-icon', appState.agentOpen && 'agent-btn-active']}
						data-tour="agent-toggle"
						aria-label={t('topbar.agent')}
						title={t('topbar.agent')}
						onclick={() => (appState.agentOpen = !appState.agentOpen)}
					>
						<span class="material-symbols-outlined">rocket_launch</span>
					</button>

					<button
						type="button"
						class="btn-icon"
						popovertarget="ws-more-menu"
						aria-label={t('topbar.more')}
					>
						<span class="material-symbols-outlined">more_vert</span>
					</button>

					<div id="ws-more-menu" popover="auto" class="pomelli-popover anchored">
						{#if appState.activeBusiness}
							<div class="more-menu-brand">
								<span class="material-symbols-outlined" style="font-size:15px; color:var(--pomelli-primary);">storefront</span>
								<span>{appState.activeBusiness.name}</span>
							</div>
							<hr class="popover-sep" />
						{/if}
						<button
							type="button"
							class="popover-item"
							onclick={() => {
								closeMoreMenu();
								tour.openHub('demo');
							}}
						>
							<span class="material-symbols-outlined">science</span>
							{t('topbar.menuTourDemo')}
						</button>
						<button
							type="button"
							class="popover-item"
							onclick={() => {
								closeMoreMenu();
								appState.providerHubTab = 'routing';
								appState.providerHubOpen = true;
							}}
						>
							<span class="material-symbols-outlined">hub</span>
							{t('topbar.menuProviders')}
						</button>
						<button
							type="button"
							class="popover-item"
							onclick={() => {
								closeMoreMenu();
								appState.providerHubTab = 'system1';
								appState.providerHubOpen = true;
							}}
						>
							<span class="material-symbols-outlined">bolt</span>
							{t('topbar.menuSystem1')}
						</button>
						<button
							type="button"
							class="popover-item"
							onclick={() => {
								closeMoreMenu();
								appState.switchBusinessOpen = true;
							}}
						>
							<span class="material-symbols-outlined">swap_horiz</span>
							{t('topbar.menuSwitchBrand')}
						</button>
						<button
							type="button"
							class="popover-item"
							onclick={() => {
								closeMoreMenu();
								downloadData();
							}}
						>
							<span class="material-symbols-outlined">download</span>
							{t('topbar.menuExport')}
						</button>
						<button
							type="button"
							class="popover-item"
							onclick={() => {
								closeMoreMenu();
								appState.reaModalTab = 'parity';
								appState.reaModalOpen = true;
							}}
						>
							<span class="material-symbols-outlined">fact_check</span>
							{t('topbar.menuRea')}
						</button>
						<hr class="popover-sep" />
						<button
							type="button"
							class="popover-item"
							style="color:#ff9b9b;"
							onclick={() => {
								closeMoreMenu();
								resetBusiness();
							}}
						>
							<span class="material-symbols-outlined">delete_forever</span>
							{t('topbar.menuReset')}
						</button>
					</div>

					<button
						type="button"
						class="avatar-btn"
						aria-label="Account & Provider Settings"
						title={appState.activeBusiness?.name || 'Provider Settings'}
						onclick={() => (appState.providerHubOpen = true)}
					>
						{(appState.activeBusiness?.name || 'P').slice(0, 1).toUpperCase()}
					</button>
				</div>
			</header>

			<div class="ws-content-row">
				<main class="ws-stage">
					{@render children()}
				</main>
				{#if appState.agentOpen && appState.activeBusiness}
					<div class="ws-agent-dock no-print">
						<PomelliAgentPanel
							businessId={appState.activeBusiness.id}
							onClose={() => (appState.agentOpen = false)}
						/>
					</div>
				{/if}
			</div>
		</div>
	</div>
</div>

<style>
	.ws-root {
		min-height: 100dvh;
		display: flex;
		flex-direction: column;
		background: var(--pomelli-bg);
	}
	.launch-banner {
		height: 38px;
		background: var(--pomelli-primary);
		color: #181c04;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 0 48px;
		font-weight: 500;
		position: relative;
	}
	.launch-banner-inner {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 13px;
		text-align: center;
	}
	.launch-banner-link {
		text-decoration: underline;
		text-underline-offset: 2px;
		font-weight: 600;
	}
	.launch-banner-close {
		position: absolute;
		right: 12px;
		color: #181c04;
		width: 28px;
		height: 28px;
	}
	.launch-banner-close:hover {
		background: rgba(24, 28, 4, 0.12);
		color: #181c04;
	}
	.ws-body {
		flex: 1;
		display: flex;
		min-height: 0;
	}
	.nav-rail {
		width: var(--sidebar-width);
		flex-shrink: 0;
		background: var(--pomelli-rail-bg);
		border-right: 1px solid var(--pomelli-border-subtle);
		display: flex;
		flex-direction: column;
		align-items: center;
		padding: 12px 0 14px;
		gap: 10px;
		transition: width 0.18s cubic-bezier(0.2, 0, 0, 1);
		position: relative;
		z-index: 30;
	}
	.nav-rail.expanded {
		width: var(--sidebar-width-expanded);
		align-items: stretch;
		padding: 12px 10px 14px;
	}
	.rail-tooltip-anchor {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 100%;
	}
	.nav-rail.expanded .rail-tooltip-anchor {
		justify-content: stretch;
	}
	.rail-tooltip-anchor > .rail-tooltip {
		left: calc(100% + 6px);
		top: 50%;
		transform: translate(-4px, -50%);
		opacity: 0;
		visibility: hidden;
		transition:
			opacity 0.14s ease,
			transform 0.14s cubic-bezier(0.2, 0, 0, 1),
			visibility 0.14s ease;
	}
	.rail-tooltip-anchor:hover > .rail-tooltip,
	.rail-tooltip-anchor:focus-within > .rail-tooltip {
		opacity: 1;
		visibility: visible;
		transform: translate(0, -50%);
	}
	.rail-logo {
		width: 40px;
		height: 40px;
		border-radius: 10px;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 10px;
		background: transparent;
		border: none;
		cursor: pointer;
		transition: background-color 0.14s ease;
		margin-bottom: 6px;
	}
	.rail-logo:hover {
		background: rgba(255, 255, 255, 0.06);
	}
	.nav-rail.expanded .rail-logo {
		width: 100%;
		justify-content: flex-start;
		padding: 0 10px;
	}
	.rail-brand-title {
		font-family: var(--font-display);
		font-style: italic;
		font-size: 18px;
		color: #f3f3ee;
		flex: 1;
		text-align: left;
	}
	.rail-collapse-icon {
		font-size: 18px;
		color: var(--pomelli-muted);
	}
	.rail-nav {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 8px;
		align-items: center;
		width: 100%;
	}
	.nav-rail.expanded .rail-nav {
		align-items: stretch;
	}
	.rail-group {
		position: relative;
		display: flex;
		flex-direction: column;
		align-items: center;
		width: 100%;
	}
	.nav-rail.expanded .rail-group {
		align-items: stretch;
	}
	.rail-item {
		width: 40px;
		height: 40px;
		border-radius: 10px;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 12px;
		color: #d4d6d2;
		background: transparent;
		border: none;
		cursor: pointer;
		transition: background-color 0.14s ease, color 0.14s ease;
	}
	.rail-item .material-symbols-outlined {
		font-size: 20px;
	}
	.nav-rail.expanded .rail-item {
		width: 100%;
		justify-content: flex-start;
		padding: 0 10px;
	}
	.rail-item:hover {
		background: rgba(255, 255, 255, 0.08);
		color: #f3f3ee;
	}
	.rail-item:focus-visible {
		outline: 2px solid var(--pomelli-primary);
		outline-offset: 2px;
	}
	.rail-item.active {
		background: var(--pomelli-primary);
		color: #181c04;
	}
	.rail-item.active:hover {
		background: var(--pomelli-primary-hover);
		color: #181c04;
	}
	.rail-label {
		font-size: 13.5px;
		font-weight: 500;
		flex: 1;
		text-align: left;
		white-space: nowrap;
	}
	.rail-chevron {
		font-size: 18px !important;
		opacity: 0.7;
	}
	.new-badge {
		font-size: 10px;
		padding: 1px 6px;
		border-radius: 999px;
		background: rgba(197, 209, 140, 0.18);
		color: var(--pomelli-primary);
		font-weight: 600;
	}
	.rail-item.active .new-badge {
		background: #181c04;
		color: var(--pomelli-primary);
	}
	.rail-sub {
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 4px 0 4px 36px;
	}
	.rail-sub a,
	.rail-flyout a {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 7px 10px;
		border-radius: 8px;
		font-size: 13px;
		color: var(--pomelli-on-surface-variant);
		transition: background-color 0.14s ease, color 0.14s ease;
	}
	.rail-sub a:hover,
	.rail-flyout a:hover {
		background: rgba(255, 255, 255, 0.08);
		color: #f3f3ee;
	}
	.rail-sub a.sub-active,
	.rail-flyout a.sub-active {
		background: var(--pomelli-primary);
		color: #181c04;
		font-weight: 600;
	}
	.rail-flyout-bridge {
		position: absolute;
		left: 44px;
		top: -6px;
		padding-left: 16px;
		z-index: 60;
	}
	.rail-flyout {
		min-width: 172px;
		background: #252628;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 14px;
		padding: 8px;
		display: flex;
		flex-direction: column;
		gap: 2px;
		box-shadow: 0 18px 42px rgba(0, 0, 0, 0.62);
	}
	.rail-flyout-title {
		font-size: 11.5px;
		color: var(--pomelli-muted);
		padding: 4px 10px 6px;
		font-weight: 500;
	}
	.dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: #f06e6e;
	}
	.rail-bottom {
		width: 40px;
		height: 40px;
		border-radius: 10px;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 10px;
		background: transparent;
		border: none;
		cursor: pointer;
		transition: background-color 0.14s ease;
	}
	.rail-bottom:hover {
		background: rgba(255, 255, 255, 0.06);
	}
	.nav-rail.expanded .rail-bottom {
		width: 100%;
		justify-content: flex-start;
		padding: 0 10px;
	}
	.rail-g-mark {
		font-size: 19px;
		font-weight: 700;
		color: #d8dad6;
		line-height: 1;
	}
	.rail-biz-name {
		font-size: 12.5px;
		color: var(--pomelli-muted);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.ws-main {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	.ws-topbar {
		height: 54px;
		padding: 0 20px;
		display: flex;
		align-items: center;
		justify-content: flex-end;
	}
	.topbar-actions {
		display: flex;
		align-items: center;
		gap: 6px;
	}
	.provider-pill {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		height: 30px;
		padding: 0 12px;
		border-radius: 999px;
		background: rgba(255, 255, 255, 0.04);
		border: 1px solid var(--pomelli-border-subtle);
		color: var(--pomelli-on-surface-variant);
		font-size: 11.5px;
		font-weight: 500;
		cursor: pointer;
		max-width: 240px;
		transition: background-color 0.15s ease, border-color 0.15s ease, color 0.15s ease;
		margin-right: 4px;
	}
	.provider-pill:hover {
		background: rgba(255, 255, 255, 0.08);
		border-color: rgba(197, 209, 140, 0.3);
		color: var(--pomelli-on-surface);
	}
	.provider-dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--pomelli-primary);
		flex-shrink: 0;
		opacity: 0.9;
	}
	.provider-pill-text {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.agent-btn-active {
		color: var(--pomelli-primary);
		background: rgba(197, 209, 140, 0.1);
	}
	.more-menu-brand {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 7px 12px;
		font-size: 12px;
		font-weight: 600;
		color: var(--pomelli-on-surface-variant);
	}
	.popover-sep {
		border: none;
		border-top: 1px solid var(--pomelli-border-subtle);
		margin: 4px 0;
	}
	.avatar-btn {
		width: 32px;
		height: 32px;
		border-radius: 50%;
		background: linear-gradient(135deg, #2d4c49, #6c8890);
		border: 2px solid #7aa7e0;
		color: #fff;
		font-weight: 700;
		font-size: 12.5px;
		cursor: pointer;
		display: grid;
		place-items: center;
		margin-left: 2px;
		transition: transform 0.12s ease, border-color 0.15s ease;
	}
	.avatar-btn:hover {
		transform: scale(1.04);
		border-color: var(--pomelli-primary);
	}
	.ws-content-row {
		flex: 1;
		display: flex;
		gap: 18px;
		padding: 0 24px 32px;
		min-width: 0;
	}
	.ws-stage {
		flex: 1;
		min-width: 0;
		max-width: 1260px;
		margin: 0 auto;
		width: 100%;
	}
	.ws-agent-dock {
		width: 320px;
		flex-shrink: 0;
		height: calc(100dvh - 116px);
		position: sticky;
		top: 16px;
	}
	@media (max-width: 960px) {
		.ws-agent-dock {
			display: none;
		}
		.provider-pill-text {
			max-width: 110px;
		}
	}
</style>
