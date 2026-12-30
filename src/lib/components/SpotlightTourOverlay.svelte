<script lang="ts">
	import { page } from '$app/state';
	import { TOUR_STEPS, tour } from '$lib/client/tour.svelte';
	import { t } from '$lib/i18n/index.svelte';

	let rect = $state<{ top: number; left: number; width: number; height: number } | null>(null);
	let cardW = 376;
	let cardH = 290;
	let vw = $state(1440);
	let vh = $state(900);

	const step = $derived(tour.currentStep);
	const isLast = $derived(tour.stepIndex === TOUR_STEPS.length - 1);

	function measure() {
		if (typeof window === 'undefined') return;
		vw = window.innerWidth;
		vh = window.innerHeight;
		if (!tour.tourActive) {
			rect = null;
			return;
		}
		const el = document.querySelector(step.selector) as HTMLElement | null;
		if (!el) {
			rect = null;
			return;
		}
		const r = el.getBoundingClientRect();
		if (r.width === 0 && r.height === 0) {
			rect = null;
			return;
		}
		const pad = 8;
		rect = {
			top: Math.max(6, r.top - pad),
			left: Math.max(6, r.left - pad),
			width: Math.min(vw - 12, r.width + pad * 2),
			height: Math.min(vh - 12, r.height + pad * 2)
		};
	}

	$effect(() => {
		const active = tour.tourActive;
		const _idx = tour.stepIndex;
		const _path = page.url.pathname;
		void _idx;
		void _path;
		if (!active) {
			rect = null;
			return;
		}
		const t1 = setTimeout(() => {
			const el = document.querySelector(step.selector) as HTMLElement | null;
			el?.scrollIntoView?.({ behavior: 'instant', block: 'center', inline: 'nearest' });
			measure();
		}, 120);
		const t2 = setTimeout(measure, 360);
		const onResize = () => measure();
		window.addEventListener('resize', onResize);
		window.addEventListener('scroll', onResize, true);
		return () => {
			clearTimeout(t1);
			clearTimeout(t2);
			window.removeEventListener('resize', onResize);
			window.removeEventListener('scroll', onResize, true);
		};
	});

	const cardStyle = $derived.by(() => {
		if (!rect) {
			const left = Math.max(16, (vw - cardW) / 2);
			const top = Math.max(16, (vh - cardH) / 2);
			return `top:${Math.round(top)}px;left:${Math.round(left)}px;width:${Math.min(cardW, vw - 32)}px;`;
		}
		const gap = 16;
		const spaceBelow = vh - (rect.top + rect.height);
		let top = spaceBelow >= cardH + gap ? rect.top + rect.height + gap : rect.top - cardH - gap;
		if (top < 16) {
			top = Math.min(vh - cardH - 16, Math.max(16, rect.top + rect.height / 2 - cardH / 2));
		}
		let left = rect.left + rect.width / 2 - cardW / 2;
		left = Math.max(16, Math.min(vw - cardW - 16, left));
		return `top:${Math.round(top)}px;left:${Math.round(left)}px;width:${Math.min(cardW, vw - 32)}px;`;
	});

	function onKeydown(e: KeyboardEvent) {
		if (!tour.tourActive) return;
		if (e.key === 'Escape') {
			e.preventDefault();
			tour.endTour();
		} else if (e.key === 'ArrowRight') {
			e.preventDefault();
			void tour.nextStep();
		} else if (e.key === 'ArrowLeft') {
			e.preventDefault();
			void tour.prevStep();
		}
	}
</script>

<svelte:window onkeydown={onKeydown} />

{#if tour.tourActive}
	<div class="tour-root" role="dialog" aria-modal="true" aria-label={t(step.titleKey)}>
		{#if rect}
			<div
				class="tour-spotlight"
				style="top:{rect.top}px;left:{rect.left}px;width:{rect.width}px;height:{rect.height}px;"
			></div>
		{:else}
			<div class="tour-scrim"></div>
		{/if}

		<div class="tour-card" style={cardStyle}>
			<div class="tour-card-head">
				<span class="chip chip-lime tour-badge">
					<span class="material-symbols-outlined" style="font-size:13px;">{step.icon}</span>
					{t(step.badgeKey)}
				</span>
				<span class="tour-count">{t('tour.stepOf', { n: tour.stepIndex + 1, total: TOUR_STEPS.length })}</span>
				<button type="button" class="btn-icon tour-close" aria-label={t('tour.skip')} onclick={() => tour.endTour()}>
					<span class="material-symbols-outlined" style="font-size:18px;">close</span>
				</button>
			</div>

			<div class="tour-progress">
				<div class="tour-progress-fill" style="width:{((tour.stepIndex + 1) / TOUR_STEPS.length) * 100}%"></div>
			</div>

			<h3 class="pomelli-heading tour-title">{t(step.titleKey)}</h3>
			<p class="tour-body">{t(step.bodyKey)}</p>

			<div class="tour-tip">
				<span class="material-symbols-outlined" style="font-size:15px;color:var(--pomelli-primary);flex-shrink:0;">lightbulb</span>
				<span><strong>{t('tour.proTip')}:</strong> {t(step.tipKey)}</span>
			</div>

			{#if !rect}
				<p class="tour-fallback">{t('tour.targetMissing')}</p>
			{/if}

			<div class="tour-dots" role="tablist" aria-label="Tour stops">
				{#each TOUR_STEPS as s, i (s.id)}
					<button
						type="button"
						class={['tour-dot', i === tour.stepIndex && 'active', i < tour.stepIndex && 'visited']}
						aria-label={t(s.titleKey)}
						onclick={() => tour.goToStep(i)}
					></button>
				{/each}
			</div>

			<div class="tour-actions">
				<button type="button" class="btn-pill btn-surface tour-btn" onclick={() => tour.prevStep()} disabled={tour.stepIndex === 0}>
					{t('tour.prev')}
				</button>
				<div style="display:flex;gap:8px;align-items:center;">
					{#if isLast}
						<button type="button" class="btn-pill btn-primary tour-btn" onclick={() => tour.nextStep()}>
							{t('tour.tryLiveDemo')}
						</button>
					{:else}
						<button type="button" class="btn-pill btn-primary tour-btn" onclick={() => tour.nextStep()}>
							{t('tour.next')}
						</button>
					{/if}
				</div>
			</div>
		</div>
	</div>
{/if}

<style>
	.tour-root {
		position: fixed;
		inset: 0;
		z-index: 1200;
		pointer-events: auto;
	}
	.tour-scrim {
		position: fixed;
		inset: 0;
		background: rgba(8, 10, 8, 0.72);
	}
	.tour-spotlight {
		position: fixed;
		border-radius: 16px;
		border: 2px solid var(--pomelli-primary);
		box-shadow:
			0 0 0 9999px rgba(8, 10, 8, 0.72),
			0 0 28px rgba(197, 209, 140, 0.45);
		pointer-events: none;
		transition: all 0.22s cubic-bezier(0.2, 0, 0, 1);
	}
	.tour-card {
		position: fixed;
		background: #1d1f1e;
		border: 1px solid rgba(197, 209, 140, 0.35);
		border-radius: 20px;
		padding: 18px 20px 16px;
		box-shadow: 0 24px 64px rgba(0, 0, 0, 0.65);
		color: #f3f3ee;
		display: flex;
		flex-direction: column;
		gap: 10px;
		z-index: 1201;
	}
	.tour-card-head {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.tour-badge {
		font-size: 11px;
		padding: 3px 10px;
	}
	.tour-count {
		margin-left: auto;
		font-size: 12px;
		color: var(--pomelli-on-surface-variant);
		font-family: var(--font-mono);
	}
	.tour-close {
		width: 28px;
		height: 28px;
	}
	.tour-progress {
		height: 3px;
		border-radius: 999px;
		background: rgba(255, 255, 255, 0.08);
		overflow: hidden;
	}
	.tour-progress-fill {
		height: 100%;
		background: var(--pomelli-primary);
		transition: width 0.2s ease;
	}
	.tour-title {
		font-size: 21px;
		margin: 2px 0 0;
		line-height: 1.25;
	}
	.tour-body {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.5;
		color: #d6dbd6;
	}
	.tour-tip {
		display: flex;
		gap: 7px;
		align-items: flex-start;
		padding: 9px 11px;
		border-radius: 12px;
		background: rgba(197, 209, 140, 0.09);
		border: 1px solid rgba(197, 209, 140, 0.2);
		font-size: 12.2px;
		line-height: 1.45;
		color: #e6ead8;
	}
	.tour-fallback {
		margin: 0;
		font-size: 11.5px;
		color: var(--pomelli-muted);
	}
	.tour-dots {
		display: flex;
		gap: 6px;
		align-items: center;
		justify-content: center;
		padding-top: 2px;
	}
	.tour-dot {
		width: 7px;
		height: 7px;
		border-radius: 999px;
		border: none;
		padding: 0;
		background: rgba(255, 255, 255, 0.18);
		cursor: pointer;
		transition: all 0.15s ease;
	}
	.tour-dot.visited {
		background: rgba(197, 209, 140, 0.55);
	}
	.tour-dot.active {
		width: 20px;
		background: var(--pomelli-primary);
	}
	.tour-actions {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 8px;
		margin-top: 2px;
	}
	.tour-btn {
		height: 34px;
		padding: 0 15px;
		font-size: 12.5px;
	}
</style>
