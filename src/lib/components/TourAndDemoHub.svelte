<script lang="ts">
	import { appState, attachDialogLightDismiss } from '$lib/client/state.svelte';
	import { E2E_STAGES, TOUR_STEPS, tour } from '$lib/client/tour.svelte';
	import { t } from '$lib/i18n/index.svelte';

	let dialogEl = $state<HTMLDialogElement | null>(null);

	$effect(() => {
		if (!dialogEl) return;
		const cleanup = attachDialogLightDismiss(dialogEl);
		if (tour.hubOpen && !dialogEl.open) {
			dialogEl.showModal();
		} else if (!tour.hubOpen && dialogEl.open) {
			dialogEl.close();
		}
		return cleanup;
	});
</script>

<dialog
	bind:this={dialogEl}
	class="pomelli-dialog wide tour-hub"
	closedby="any"
	aria-labelledby="tour-hub-title"
	onclose={() => (tour.hubOpen = false)}
>
	<div class="hub-head">
		<div>
			<h2 id="tour-hub-title" class="pomelli-heading" style="font-size:25px;">{t('tour.hubTitle')}</h2>
			<p class="hub-sub">{t('tour.hubSub')}</p>
		</div>
		<button type="button" class="btn-icon" aria-label={t('tour.skip')} onclick={() => tour.closeHub()}>
			<span class="material-symbols-outlined">close</span>
		</button>
	</div>

	<div class="hub-tabs" role="tablist" aria-label={t('tour.hubTitle')}>
		<button
			type="button"
			role="tab"
			aria-selected={tour.hubTab === 'guide'}
			class={['hub-tab', tour.hubTab === 'guide' && 'active']}
			onclick={() => (tour.hubTab = 'guide')}
		>
			<span class="material-symbols-outlined" style="font-size:16px;">explore</span>
			{t('tour.tabGuide')}
		</button>
		<button
			type="button"
			role="tab"
			aria-selected={tour.hubTab === 'demo'}
			class={['hub-tab', tour.hubTab === 'demo' && 'active']}
			onclick={() => (tour.hubTab = 'demo')}
		>
			<span class="material-symbols-outlined" style="font-size:16px;">science</span>
			{t('tour.tabDemo')}
		</button>
	</div>

	<div class="hub-body">
		{#if tour.hubTab === 'guide'}
			<div class="guide-cta-bar">
				<button type="button" class="btn-pill btn-primary" onclick={() => tour.startTour(0)}>
					<span class="material-symbols-outlined" style="font-size:17px;">play_arrow</span>
					{t('tour.startTour')}
				</button>
				<button type="button" class="btn-pill btn-olive" onclick={() => (tour.hubTab = 'demo')}>
					{t('tour.tryLiveDemo')}
				</button>
			</div>

			<div class="stops-grid">
				{#each TOUR_STEPS as step, idx (step.id)}
					<button type="button" class="stop-card" onclick={() => tour.startTour(idx)}>
						<div class="stop-top">
							<span class="stop-num">{String(idx + 1).padStart(2, '0')}</span>
							<span class="material-symbols-outlined stop-icon">{step.icon}</span>
							<span class="stop-badge">{t(step.badgeKey)}</span>
						</div>
						<div class="stop-title">{t(step.titleKey)}</div>
						<div class="stop-desc">{t(step.bodyKey)}</div>
						<div class="stop-foot">
							<code>{step.route}</code>
							<span class="stop-jump">{t('tour.jumpHere')} →</span>
						</div>
					</button>
				{/each}
			</div>
		{:else}
			<div class="demo-mode-card">
				<div class="mode-row">
					<span class="mode-label">{t('demo.modeLabel')}:</span>
					<button
						type="button"
						class={['mode-pill', tour.mode === 'sandbox' && 'active']}
						disabled={tour.runningAll}
						onclick={() => (tour.mode = 'sandbox')}
					>
						<span class="material-symbols-outlined" style="font-size:15px;">science</span>
						{t('demo.modeSandbox')}
					</button>
					<button
						type="button"
						class={['mode-pill', tour.mode === 'active' && 'active']}
						disabled={tour.runningAll || !appState.activeBusiness}
						onclick={() => (tour.mode = 'active')}
					>
						<span class="material-symbols-outlined" style="font-size:15px;">storefront</span>
						{t('demo.modeActive')}
					</button>
				</div>
				<p class="mode-desc">
					{tour.mode === 'sandbox'
						? t('demo.modeSandboxDesc')
						: t('demo.modeActiveDesc', { brand: appState.activeBusiness?.name || 'Active Brand' })}
				</p>
				<p class="real-note">
					<span class="material-symbols-outlined" style="font-size:14px;color:var(--pomelli-primary);">verified</span>
					{t('demo.realNote')}
				</p>
			</div>

			<div class="demo-toolbar">
				<div class="demo-progress-wrap">
					<div class="demo-progress-text">{t('demo.progress', { done: tour.doneCount, total: E2E_STAGES.length })}</div>
					<div class="demo-bar"><div class="demo-bar-fill" style="width:{(tour.doneCount / E2E_STAGES.length) * 100}%"></div></div>
				</div>
				<div class="demo-btns">
					<button
						type="button"
						class="btn-pill btn-olive demo-btn"
						disabled={tour.runningAll || tour.nextStageIndex < 0}
						onclick={() => tour.runNextStage()}
					>
						<span class="material-symbols-outlined" style="font-size:16px;">skip_next</span>
						{t('demo.runNext')}
					</button>
					<button
						type="button"
						class="btn-pill btn-primary demo-btn"
						disabled={tour.runningAll || tour.doneCount === E2E_STAGES.length}
						onclick={() => tour.runAllStages()}
					>
						{#if tour.runningAll}
							<span class="spinner"></span>
							{t('demo.running')}
						{:else}
							<span class="material-symbols-outlined" style="font-size:16px;">bolt</span>
							{t('demo.runAll')}
						{/if}
					</button>
				</div>
			</div>

			<div class="stages-list">
				{#each E2E_STAGES as st, i (st.id)}
					{@const r = tour.results[st.id]}
					<div class={['stage-row', `st-${r?.status ?? 'idle'}`]}>
						<div class="stage-indicator">
							{#if r?.status === 'running'}
								<span class="spinner"></span>
							{:else if r?.status === 'done'}
								<span class="material-symbols-outlined" style="font-size:19px;color:var(--pomelli-success);">check_circle</span>
							{:else if r?.status === 'error'}
								<span class="material-symbols-outlined" style="font-size:19px;color:#ff9b9b;">error</span>
							{:else}
								<span class="stage-num">{st.num}</span>
							{/if}
						</div>
						<div class="stage-main">
							<div class="stage-top">
								<span class="stage-title">{t(st.titleKey)}</span>
								<span class="stage-op">{st.opLabel}</span>
								{#if r?.latencyMs}
									<span class="stage-ms">{r.latencyMs}ms</span>
								{/if}
							</div>
							<div class="stage-desc">{t(st.descKey)}</div>
							<div class="stage-meta">
								<span class="chip chip-sm">{t(st.teachesKey)}</span>
								{#if r?.status === 'done' && r.summary}
									<span class="stage-summary">{r.summary}</span>
								{:else if r?.status === 'error' && r.error}
									<span class="stage-err">{r.error}</span>
								{/if}
							</div>
						</div>
						<div class="stage-acts">
							{#if r?.status === 'done'}
								<button type="button" class="btn-pill btn-olive stage-act-btn" onclick={() => tour.inspectStage(st.id)}>
									{t('demo.openStudio')}
								</button>
							{:else}
								<button
									type="button"
									class="btn-pill btn-surface stage-act-btn"
									disabled={tour.runningAll || r?.status === 'running'}
									onclick={() => tour.runStage(i)}
								>
									<span class="material-symbols-outlined" style="font-size:15px;">play_arrow</span>
								</button>
							{/if}
						</div>
					</div>
				{/each}
			</div>

			<div class="demo-footer">
				<button type="button" class="btn-pill btn-surface demo-btn" onclick={() => tour.resetChecklist()} disabled={tour.runningAll}>
					<span class="material-symbols-outlined" style="font-size:16px;">restart_alt</span>
					{t('demo.reset')}
				</button>
				<div style="display:flex;gap:8px;flex-wrap:wrap;">
					<button
						type="button"
						class="btn-pill btn-olive demo-btn"
						disabled={!tour.targetBusinessId && !appState.activeBusiness}
						onclick={() => tour.exportDemoBundle()}
					>
						<span class="material-symbols-outlined" style="font-size:16px;">download</span>
						{t('demo.exportBundle')}
					</button>
					{#if tour.demoBusinessId}
						<button type="button" class="btn-pill btn-surface demo-btn clean-btn" onclick={() => tour.cleanDemoSandbox()}>
							<span class="material-symbols-outlined" style="font-size:16px;">delete_sweep</span>
							{t('demo.cleanSandbox')}
						</button>
					{/if}
				</div>
			</div>
		{/if}
	</div>
</dialog>

<style>
	dialog.tour-hub {
		max-width: min(95vw, 960px);
	}
	.hub-head {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 14px;
		padding: 22px 26px 12px;
	}
	.hub-sub {
		margin: 5px 0 0;
		font-size: 13px;
		color: var(--pomelli-on-surface-variant);
	}
	.hub-tabs {
		display: flex;
		gap: 8px;
		padding: 0 26px 14px;
		border-bottom: 1px solid rgba(255, 255, 255, 0.08);
	}
	.hub-tab {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		padding: 8px 16px;
		border-radius: 999px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--pomelli-on-surface-variant);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
	}
	.hub-tab.active {
		background: var(--pomelli-secondary-container);
		color: var(--pomelli-primary);
		border-color: rgba(197, 209, 140, 0.34);
	}
	.hub-body {
		padding: 18px 26px 24px;
		max-height: 68vh;
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
	.guide-cta-bar {
		display: flex;
		gap: 10px;
		flex-wrap: wrap;
		align-items: center;
	}
	.stops-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 12px;
	}
	@media (max-width: 820px) {
		.stops-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
	@media (max-width: 560px) {
		.stops-grid {
			grid-template-columns: 1fr;
		}
	}
	.stop-card {
		background: #1a1b1c;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 16px;
		padding: 14px;
		text-align: left;
		display: flex;
		flex-direction: column;
		gap: 7px;
		cursor: pointer;
		color: #f0f1ee;
		transition: border-color 0.14s ease, transform 0.14s ease;
	}
	.stop-card:hover {
		border-color: rgba(197, 209, 140, 0.45);
		transform: translateY(-1px);
	}
	.stop-top {
		display: flex;
		align-items: center;
		gap: 7px;
	}
	.stop-num {
		font-family: var(--font-mono);
		font-size: 11px;
		color: var(--pomelli-muted);
	}
	.stop-icon {
		font-size: 17px;
		color: var(--pomelli-primary);
	}
	.stop-badge {
		margin-left: auto;
		font-size: 10.5px;
		padding: 2px 7px;
		border-radius: 999px;
		background: rgba(255, 255, 255, 0.07);
		color: #d6dbd6;
	}
	.stop-title {
		font-size: 14px;
		font-weight: 600;
		line-height: 1.3;
	}
	.stop-desc {
		font-size: 12px;
		line-height: 1.45;
		color: var(--pomelli-on-surface-variant);
		display: -webkit-box;
		-webkit-line-clamp: 3;
		-webkit-box-orient: vertical;
		overflow: hidden;
		flex: 1;
	}
	.stop-foot {
		display: flex;
		justify-content: space-between;
		align-items: center;
		font-size: 11px;
		padding-top: 4px;
		border-top: 1px solid rgba(255, 255, 255, 0.06);
	}
	.stop-foot code {
		color: var(--pomelli-muted);
	}
	.stop-jump {
		color: var(--pomelli-primary);
		font-weight: 500;
	}

	/* Live E2E Campaign Lab */
	.demo-mode-card {
		background: #191b1a;
		border: 1px solid rgba(255, 255, 255, 0.09);
		border-radius: 16px;
		padding: 14px 16px;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
	.mode-row {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}
	.mode-label {
		font-size: 12.5px;
		font-weight: 600;
		color: var(--pomelli-on-surface-variant);
	}
	.mode-pill {
		height: 32px;
		padding: 0 13px;
		border-radius: 999px;
		border: 1px solid rgba(255, 255, 255, 0.12);
		background: #252728;
		color: #e3e5e2;
		font-size: 12.5px;
		font-weight: 500;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		cursor: pointer;
	}
	.mode-pill.active {
		background: var(--pomelli-secondary-container);
		color: var(--pomelli-primary);
		border-color: rgba(197, 209, 140, 0.4);
	}
	.mode-desc {
		margin: 0;
		font-size: 12.5px;
		color: #cdd2cd;
	}
	.real-note {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: 11.8px;
		color: var(--pomelli-on-surface-variant);
	}
	.demo-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 14px;
		flex-wrap: wrap;
	}
	.demo-progress-wrap {
		flex: 1;
		min-width: 220px;
	}
	.demo-progress-text {
		font-size: 12.5px;
		font-weight: 600;
		color: #eef0eb;
		margin-bottom: 6px;
	}
	.demo-bar {
		height: 6px;
		border-radius: 999px;
		background: rgba(255, 255, 255, 0.1);
		overflow: hidden;
	}
	.demo-bar-fill {
		height: 100%;
		background: var(--pomelli-primary);
		transition: width 0.25s ease;
	}
	.demo-btns {
		display: flex;
		gap: 8px;
		flex-wrap: wrap;
	}
	.demo-btn {
		height: 36px;
		padding: 0 15px;
		font-size: 12.5px;
	}
	.stages-list {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
	.stage-row {
		display: grid;
		grid-template-columns: 32px 1fr auto;
		align-items: center;
		gap: 12px;
		padding: 12px 14px;
		border-radius: 14px;
		background: #191a1b;
		border: 1px solid rgba(255, 255, 255, 0.08);
	}
	.stage-row.st-running {
		border-color: rgba(197, 209, 140, 0.55);
		background: rgba(197, 209, 140, 0.06);
	}
	.stage-row.st-done {
		border-color: rgba(82, 196, 140, 0.35);
	}
	.stage-row.st-error {
		border-color: rgba(255, 110, 110, 0.45);
	}
	.stage-indicator {
		display: grid;
		place-items: center;
	}
	.stage-num {
		width: 24px;
		height: 24px;
		border-radius: 50%;
		background: rgba(255, 255, 255, 0.09);
		color: #dfe2de;
		font-size: 11.5px;
		font-weight: 700;
		display: grid;
		place-items: center;
		font-family: var(--font-mono);
	}
	.stage-main {
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}
	.stage-top {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}
	.stage-title {
		font-size: 13.5px;
		font-weight: 600;
		color: #f3f3ee;
	}
	.stage-op {
		font-family: var(--font-mono);
		font-size: 10.5px;
		color: var(--pomelli-primary);
		background: rgba(197, 209, 140, 0.11);
		padding: 1px 7px;
		border-radius: 999px;
	}
	.stage-ms {
		font-family: var(--font-mono);
		font-size: 10.5px;
		color: var(--pomelli-muted);
	}
	.stage-desc {
		font-size: 12px;
		color: var(--pomelli-on-surface-variant);
		line-height: 1.4;
	}
	.stage-meta {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}
	.chip-sm {
		font-size: 10.5px;
		padding: 1px 8px;
	}
	.stage-summary {
		font-size: 11.5px;
		color: var(--pomelli-success);
		font-weight: 500;
	}
	.stage-err {
		font-size: 11.5px;
		color: #ff9b9b;
	}
	.stage-act-btn {
		height: 32px;
		padding: 0 12px;
		font-size: 12px;
		white-space: nowrap;
	}
	.demo-footer {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 10px;
		flex-wrap: wrap;
		padding-top: 8px;
		border-top: 1px solid rgba(255, 255, 255, 0.08);
	}
	.clean-btn {
		color: #ff9b9b;
		border-color: rgba(255, 130, 130, 0.3);
	}
</style>
