<script lang="ts">
	import { goto } from '$app/navigation';
	import { appState, attachDialogLightDismiss } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import { exportCreativeToPng } from '$lib/client/studio';
	import { startDictation, type DictationHandle } from '$lib/client/speech';
	import { i18n, t } from '$lib/i18n/index.svelte';
	import { CAMPAIGN_FRAMEWORKS, getCampaignFramework } from '$lib/shared/growth-skills';
	import { EDITORIAL_DEFAULTS } from '$lib/shared/showcase-media';
	import { computeLayoutGeometry, pickAccessibleTextColor } from '$lib/wasm/engine';
	import {
		BRAND_FONT_OPTIONS,
		CAMPAIGN_ASPECT_RATIOS,
		getAspectRatioSpec,
		type AspectRatioKey,
		type AssetItem,
		type CampaignCreative,
		type CampaignFrameworkId,
		type CampaignRecord,
		type CampaignSuggestion,
		type CatalogItem
	} from '$lib/shared/types';

	let prompt = $state('');
	let aspectRatio = $state<AspectRatioKey>('9:16');
	let selectedProductId = $state<string | null>(null);
	let selectedAssetIds = $state<string[]>([]);
	let generating = $state(false);

	let campaigns = $state<CampaignRecord[]>([]);
	let suggestions = $state<CampaignSuggestion[]>([]);
	let catalog = $state<CatalogItem[]>([]);
	let assets = $state<AssetItem[]>([]);
	let editingCreative = $state<CampaignCreative | null>(null);
	let editingImageFallback = $state<string>(EDITORIAL_DEFAULTS[0]);
	let editorDialog = $state<HTMLDialogElement | null>(null);
	let layoutFixedBadge = $state('');

	let productPopover = $state<HTMLElement | null>(null);
	let imagesPopover = $state<HTMLElement | null>(null);
	let ratioPopover = $state<HTMLElement | null>(null);
	let frameworkPopover = $state<HTMLElement | null>(null);
	let aspectRatioPicked = $state(false);
	let selectedFramework = $state<CampaignFrameworkId>('pomelli-standard');
	let listening = $state(false);
	let dictationHandle: DictationHandle | null = null;

	let selectedProduct = $derived(catalog.find((c) => c.id === selectedProductId) ?? null);
	let activeRatioSpec = $derived(getAspectRatioSpec(aspectRatio));
	let activeFrameworkSpec = $derived(getCampaignFramework(selectedFramework));

	function toggleDictation() {
		if (listening) {
			dictationHandle?.stop();
			listening = false;
			return;
		}
		listening = true;
		dictationHandle = startDictation({
			lang: i18n.speechLang,
			onResult: (transcript, isFinal) => {
				if (isFinal) prompt = prompt ? `${prompt} ${transcript}` : transcript;
			},
			onStatus: (msg) => appState.toast(msg, 'info'),
			onEnd: () => (listening = false),
			onError: (msg) => {
				listening = false;
				appState.toast(msg, 'error');
			},
			onUnsupported: () => {
				listening = false;
				appState.toast('Voice dictation is not supported in this browser', 'warning');
			}
		});
	}

	function formatAlignment(verdict: CampaignRecord['system1Verdict']): string {
		const raw = verdict?.verdicts?.voice_alignment?.answer;
		const num = Number(raw);
		return Number.isFinite(num) ? num.toFixed(1) : '—';
	}

	function brandSafeBadge(verdict: CampaignRecord['system1Verdict']): { pct: number; cls: string } {
		const bs = verdict?.verdicts?.brand_safe;
		let prob = 0.9;
		if (bs) {
			if (bs.probabilities && typeof bs.probabilities.safe === 'number') {
				prob = bs.probabilities.safe;
			} else if (typeof bs.answer === 'string') {
				const lower = bs.answer.toLowerCase();
				prob = lower === 'safe' ? Math.max(0.5, 0.5 + (Number(bs.confidence ?? 0.8) / 2)) : Math.min(0.49, 0.5 - (Number(bs.confidence ?? 0.8) / 2));
			} else if (typeof bs.answer === 'number') {
				prob = bs.answer;
			}
		}
		const pct = Math.max(0, Math.min(100, Math.round(prob * 100)));
		const cls = pct >= 70 ? 'chip-success' : pct >= 40 ? 'chip-warn' : 'chip-danger';
		return { pct, cls };
	}
	let editingImageSrc = $derived(
		editingCreative?.imageUrl?.trim() || editingImageFallback || EDITORIAL_DEFAULTS[0]
	);

	function sugPosterSrc(sug: CampaignSuggestion, idx: number): string {
		return sug.imageUrl?.trim() || EDITORIAL_DEFAULTS[idx % EDITORIAL_DEFAULTS.length];
	}

	function creativeImgSrc(cr: CampaignCreative, idx: number): string {
		return cr.imageUrl?.trim() || EDITORIAL_DEFAULTS[idx % EDITORIAL_DEFAULTS.length];
	}

	function hidePop(el: HTMLElement | null) {
		try {
			el?.hidePopover?.();
		} catch {
			// popover already closed
		}
	}

	function toggleAssetSelection(id: string) {
		if (selectedAssetIds.includes(id)) {
			selectedAssetIds = selectedAssetIds.filter((x) => x !== id);
		} else {
			selectedAssetIds = [...selectedAssetIds, id];
		}
	}

	function ctaInkColor(hex: string): string {
		const clean = hex.replace('#', '');
		if (clean.length !== 6) return '#131314';
		const r = parseInt(clean.slice(0, 2), 16);
		const g = parseInt(clean.slice(2, 4), 16);
		const b = parseInt(clean.slice(4, 6), 16);
		return (0.299 * r + 0.587 * g + 0.114 * b) / 255 > 0.58 ? '#131314' : '#f7f7f2';
	}

	async function load() {
		if (!appState.activeBusiness) return;
		const id = appState.activeBusiness.id;
		const [cData, catData, astData] = await Promise.all([
			pomelliGap.listCampaigns(id),
			pomelliGap.listCatalog(id),
			pomelliGap.listAssets(id)
		]);
		campaigns = cData.campaigns ?? [];
		suggestions = cData.suggestions ?? [];
		catalog = catData ?? [];
		assets = astData ?? [];
	}

	$effect(() => {
		if (appState.activeBusiness) load();
		return attachDialogLightDismiss(editorDialog);
	});

	async function generateBrief(overridePrompt?: string) {
		const p = (overridePrompt ?? prompt).trim();
		if (!p || !appState.activeBusiness) {
			appState.toast('Describe the campaign you want to create');
			return;
		}
		generating = true;
		try {
			const data = await pomelliGap.generateCampaign(appState.activeBusiness.id, {
				prompt: p,
				aspectRatio,
				productId: selectedProductId,
				referenceAssetIds: selectedAssetIds,
				framework: selectedFramework
			});
			campaigns = [data.campaign, ...campaigns];
			prompt = '';
			appState.toast(`Generated campaign via ${data.modelUsed}`);
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'Campaign generation failed');
		} finally {
			generating = false;
		}
	}

	function openEditor(cr: CampaignCreative, fallbackImg: string) {
		editingCreative = structuredClone($state.snapshot(cr));
		editingImageFallback = fallbackImg;
		layoutFixedBadge = '';
		editorDialog?.showModal();
	}

	async function fixLayoutWithWasm() {
		if (!editingCreative) return;
		const spec = getAspectRatioSpec(editingCreative.aspectRatio);
		const styleMap = { editorial_top: 0, split_bottom: 1, fullbleed_overlay: 2, card_frame: 3 };
		await computeLayoutGeometry({
			canvasW: spec.width,
			canvasH: spec.height,
			headlineLen: editingCreative.headline.length,
			bodyLen: editingCreative.subtext.length,
			hasCta: Boolean(editingCreative.cta),
			styleId: styleMap[editingCreative.layoutStyle] ?? 0
		});
		editingCreative.textColor =
			editingCreative.layoutStyle === 'fullbleed_overlay'
				? '#ffffff'
				: await pickAccessibleTextColor(editingCreative.bgColor);
		layoutFixedBadge = 'Rust WASM non-overlapping layout + WCAG ink applied';
	}

	async function saveCreative() {
		if (!editingCreative) return;
		const creative = await pomelliGap.updateCreative(editingCreative.id, {
			...editingCreative,
			fixLayout: true
		});
		campaigns = campaigns.map((cmp) => ({
			...cmp,
			creatives: cmp.creatives.map((c) => (c.id === creative.id ? creative : c))
		}));
		appState.toast('Saved creative changes');
		editorDialog?.close();
	}

	async function downloadCreativePng(cr: CampaignCreative, fallbackImg?: string) {
		const prepared: CampaignCreative = {
			...cr,
			imageUrl: cr.imageUrl?.trim() || fallbackImg || EDITORIAL_DEFAULTS[0]
		};
		const dataUrl = await exportCreativeToPng(prepared, appState.activeBusiness?.name || 'Brand');
		const a = document.createElement('a');
		a.href = dataUrl;
		a.download = `${cr.title.toLowerCase().replace(/[^a-z0-9]+/g, '-')}.png`;
		a.click();
	}
</script>

{#snippet creativeCanvas(cr: CampaignCreative, imgSrc: string, isEditor: boolean)}
	<div
		class={['cr-frame', `cr-layout-${cr.layoutStyle}`, isEditor && 'editor-size']}
		style="aspect-ratio:{cr.aspectRatio.replace(':', '/')}; background:{cr.bgColor}; color:{cr.textColor};"
	>
		{#if cr.layoutStyle === 'editorial_top'}
			<div class="cr-ed-top">
				<div class="cr-headline" style="font-family:'{cr.fontHeading}', Georgia, serif; font-size:{isEditor ? '22px' : '16.5px'};">
					{cr.headline}
				</div>
				<div class="cr-subtext" style="font-family:'{cr.fontBody}', sans-serif; font-size:{isEditor ? '12px' : '10.5px'};">
					{cr.subtext}
				</div>
			</div>
			<div class="cr-ed-photo">
				<img src={imgSrc} alt={cr.headline} />
				{#if cr.cta}
					<span class="cr-cta cr-ed-cta" style="background:{cr.accentColor}; color:{ctaInkColor(cr.accentColor)};">{cr.cta}</span>
				{/if}
			</div>
		{:else if cr.layoutStyle === 'split_bottom'}
			<img src={imgSrc} alt={cr.headline} class="cr-bg-full" />
			<div class="cr-split-card" style="background:{cr.bgColor}; color:{cr.textColor};">
				<div class="cr-headline" style="font-family:'{cr.fontHeading}', Georgia, serif; font-size:{isEditor ? '20px' : '15px'};">
					{cr.headline}
				</div>
				<div class="cr-subtext" style="font-family:'{cr.fontBody}', sans-serif; font-size:{isEditor ? '11.5px' : '10px'};">
					{cr.subtext}
				</div>
				{#if cr.cta}
					<span class="cr-cta" style="background:{cr.accentColor}; color:{ctaInkColor(cr.accentColor)};">{cr.cta}</span>
				{/if}
			</div>
		{:else if cr.layoutStyle === 'fullbleed_overlay'}
			<img src={imgSrc} alt={cr.headline} class="cr-bg-full" />
			<div class="cr-full-scrim"></div>
			<div class="cr-full-copy">
				<div class="cr-headline cr-italic" style="font-family:'{cr.fontHeading}', Georgia, serif; font-size:{isEditor ? '27px' : '20px'};">
					{cr.headline}
				</div>
				<div class="cr-subtext" style="font-family:'{cr.fontBody}', sans-serif; font-size:{isEditor ? '13px' : '11.5px'};">
					{cr.subtext}
				</div>
				{#if cr.cta}
					<span class="cr-cta" style="background:{cr.accentColor}; color:{ctaInkColor(cr.accentColor)};">{cr.cta}</span>
				{/if}
			</div>
		{:else}
			<div class="cr-gallery-mat">
				<div class="cr-gallery-img">
					<img src={imgSrc} alt={cr.headline} />
				</div>
				<div class="cr-gallery-footer">
					<div class="cr-headline" style="font-family:'{cr.fontHeading}', Georgia, serif; font-size:{isEditor ? '18px' : '14px'};">
						{cr.headline}
					</div>
					<div class="cr-subtext" style="font-family:'{cr.fontBody}', sans-serif; font-size:{isEditor ? '11px' : '9.5px'};">
						{cr.subtext}
					</div>
					{#if cr.cta}
						<span class="cr-cta" style="background:{cr.accentColor}; color:{ctaInkColor(cr.accentColor)};">{cr.cta}</span>
					{/if}
				</div>
			</div>
		{/if}
	</div>
{/snippet}

<div class="page-head">
	<h1 class="pomelli-heading" style="font-size:38px;">{t('page.campaigns.title')}</h1>
	<p style="color:var(--pomelli-on-surface-variant); margin:8px 0 0; font-size:14px;">
		{t('page.campaigns.sub')}
	</p>
</div>

<!-- Signature glowing prompt composer (matching step_10_media_0.png) -->
<div class="composer-box" data-tour="campaigns-composer">
	<div style="display:flex; align-items:flex-start; gap:12px;">
		<textarea
			class="composer-input"
			rows="2"
			aria-label={t('page.campaigns.placeholder')}
			placeholder={t('page.campaigns.placeholder')}
			bind:value={prompt}
		></textarea>
		<button
			type="button"
			class={['btn-icon', 'mic-btn', listening && 'mic-listening']}
			aria-label={listening ? 'Stop voice input' : 'Voice input'}
			aria-pressed={listening}
			onclick={toggleDictation}
		>
			<span class="material-symbols-outlined">{listening ? 'graphic_eq' : 'mic'}</span>
		</button>
	</div>
	<div class="composer-controls">
		<div class="composer-pills">
			<!-- Product pill + popover -->
			<button
				type="button"
				class={['gm3-pill', 'product-pill', Boolean(selectedProduct) && 'active']}
				style="anchor-name:--cmp-prod-trigger;"
				popovertarget="cmp-product-popover"
			>
				<span class="material-symbols-outlined">shopping_bag</span>
				<span class="pill-text">{selectedProduct ? selectedProduct.title : t('page.campaigns.product')}</span>
			</button>
			<div
				id="cmp-product-popover"
				bind:this={productPopover}
				popover="auto"
				class="pomelli-popover anchored composer-popover"
				style="position-anchor:--cmp-prod-trigger;"
			>
				<div class="pop-header">Attach a product</div>
				<button
					type="button"
					class={['popover-item', !selectedProductId && 'pop-selected']}
					onclick={() => {
						selectedProductId = null;
						hidePop(productPopover);
					}}
				>
					<span class="material-symbols-outlined" style="font-size:18px;">category</span>
					<span style="flex:1;">General Brand Campaign</span>
					{#if !selectedProductId}<span class="material-symbols-outlined pop-check">check</span>{/if}
				</button>
				{#if catalog.length}
					{#each catalog as item (item.id)}
						<button
							type="button"
							class={['popover-item', selectedProductId === item.id && 'pop-selected']}
							onclick={() => {
								selectedProductId = item.id;
								hidePop(productPopover);
							}}
						>
							{#if item.images[0]}
								<img src={item.images[0]} alt="" class="pop-thumb" />
							{:else}
								<span class="material-symbols-outlined" style="font-size:18px;">inventory_2</span>
							{/if}
							<span class="pop-item-meta">
								<span class="pop-item-title">{item.title}</span>
								{#if item.price}<span class="pop-item-sub">{item.price}</span>{/if}
							</span>
							{#if selectedProductId === item.id}<span class="material-symbols-outlined pop-check">check</span>{/if}
						</button>
					{/each}
				{:else}
					<div class="pop-empty">No catalog items yet. Add products in Brand DNA.</div>
				{/if}
			</div>

			<!-- Images pill + popover -->
			<button
				type="button"
				class={['gm3-pill', selectedAssetIds.length > 0 && 'active']}
				style="anchor-name:--cmp-img-trigger;"
				popovertarget="cmp-images-popover"
			>
				<span class="material-symbols-outlined">photo_library</span>
				<span>{selectedAssetIds.length > 0 ? `${t('page.campaigns.images')} (${selectedAssetIds.length})` : t('page.campaigns.images')}</span>
			</button>
			<div
				id="cmp-images-popover"
				bind:this={imagesPopover}
				popover="auto"
				class="pomelli-popover anchored composer-popover wide-pop"
				style="position-anchor:--cmp-img-trigger;"
			>
				<div class="pop-header">
					<span>Reference images</span>
					{#if selectedAssetIds.length > 0}
						<button
							type="button"
							class="pop-clear"
							onclick={() => (selectedAssetIds = [])}
						>
							Clear
						</button>
					{/if}
				</div>
				{#if assets.length}
					<div class="pop-asset-grid">
						{#each assets as asset (asset.id)}
							<button
								type="button"
								class={['pop-asset-tile', selectedAssetIds.includes(asset.id) && 'picked']}
								title={asset.title}
								aria-pressed={selectedAssetIds.includes(asset.id)}
								onclick={() => toggleAssetSelection(asset.id)}
							>
								<img src={asset.urlOrData} alt={asset.title} />
								{#if selectedAssetIds.includes(asset.id)}
									<span class="pop-asset-check">
										<span class="material-symbols-outlined" style="font-size:14px;">check</span>
									</span>
								{/if}
							</button>
						{/each}
					</div>
				{:else}
					<div class="pop-empty">
						No brand assets uploaded yet. Pomelli Open will automatically pair curated editorial photography.
					</div>
					<div class="pop-asset-grid preview-only">
						{#each EDITORIAL_DEFAULTS as src, i}
							<div class="pop-asset-tile">
								<img {src} alt="Editorial preset {i + 1}" />
							</div>
						{/each}
					</div>
				{/if}
			</div>

			<!-- Aspect Ratio pill + popover -->
			<button
				type="button"
				class="gm3-pill"
				style="anchor-name:--cmp-ratio-trigger;"
				popovertarget="cmp-ratio-popover"
			>
				<span class="material-symbols-outlined">aspect_ratio</span>
				<span>{aspectRatioPicked ? activeRatioSpec.label : t('page.campaigns.ratio')}</span>
				<span class="material-symbols-outlined drop-icon">arrow_drop_down</span>
			</button>
			<div
				id="cmp-ratio-popover"
				bind:this={ratioPopover}
				popover="auto"
				class="pomelli-popover anchored composer-popover"
				style="position-anchor:--cmp-ratio-trigger;"
			>
				<div class="pop-header">Aspect Ratio</div>
				{#each CAMPAIGN_ASPECT_RATIOS as r (r.key)}
					<button
						type="button"
						class={['popover-item', aspectRatio === r.key && 'pop-selected']}
						onclick={() => {
							aspectRatio = r.key;
							aspectRatioPicked = true;
							hidePop(ratioPopover);
						}}
					>
						<span
							class={['ratio-box', r.key === '9:16' && 'r-story', r.key === '1:1' && 'r-square', r.key === '4:5' && 'r-feed']}
						></span>
						<span style="flex:1;">{r.label}</span>
						{#if aspectRatio === r.key}<span class="material-symbols-outlined pop-check">check</span>{/if}
					</button>
				{/each}
			</div>

			<!-- Optional Growth Framework pill + popover (marketingskills / unslop) -->
			<button
				type="button"
				class={['gm3-pill', selectedFramework !== 'pomelli-standard' && 'active']}
				style="anchor-name:--cmp-fw-trigger;"
				popovertarget="cmp-framework-popover"
			>
				<span class="material-symbols-outlined">psychology</span>
				<span>{selectedFramework === 'pomelli-standard' ? t('page.campaigns.framework') : activeFrameworkSpec.shortLabel}</span>
				<span class="material-symbols-outlined drop-icon">arrow_drop_down</span>
			</button>
			<div
				id="cmp-framework-popover"
				bind:this={frameworkPopover}
				popover="auto"
				class="pomelli-popover anchored composer-popover wide-pop"
				style="position-anchor:--cmp-fw-trigger;"
			>
				<div class="pop-header">Copywriting Framework</div>
				{#each CAMPAIGN_FRAMEWORKS as fw (fw.id)}
					<button
						type="button"
						class={['popover-item', selectedFramework === fw.id && 'pop-selected']}
						onclick={() => {
							selectedFramework = fw.id;
							hidePop(frameworkPopover);
						}}
					>
						<span class="pop-item-meta">
							<span class="pop-item-title">{fw.label}</span>
							<span class="pop-item-sub">{fw.summary}</span>
						</span>
						{#if selectedFramework === fw.id}<span class="material-symbols-outlined pop-check">check</span>{/if}
					</button>
				{/each}
			</div>
		</div>

		<button type="button" class="btn-pill btn-primary generate-cta" onclick={() => generateBrief()} disabled={generating}>
			{#if generating}
				<span class="spinner"></span>
				{t('page.campaigns.generating')}
			{:else}
				<span class="material-symbols-outlined" style="font-size:17px;">auto_awesome</span>
				{t('page.campaigns.generate')}
			{/if}
		</button>
	</div>
</div>
<div class="composer-disclaimer">
	Pomelli Open routes through {appState.activeChatLabel} &amp; System-1 ({appState.activeSystem1Label}).
</div>

{#if suggestions.length}
	<h2 class="section-label">{t('page.campaigns.suggestions')}</h2>
	<div class="sug-grid">
		{#each suggestions as sug, idx (sug.title + idx)}
			<button
				type="button"
				class="sug-card"
				onclick={() => {
					prompt = sug.prompt;
					aspectRatio = sug.aspectRatio;
					generateBrief(sug.prompt);
				}}
			>
				<div class="sug-poster poster-v{idx % 3}">
					{#if idx % 3 === 0}
						<!-- Card 0: Crisp white/ivory top editorial header + rounded real photo bottom -->
						<div class="pv0-top">
							<div class="pv0-title">{sug.headline}</div>
							<div class="pv0-sub">{sug.description}</div>
						</div>
						<div class="pv0-photo">
							<img src={sugPosterSrc(sug, idx)} alt={sug.headline} />
						</div>
					{:else if idx % 3 === 1}
						<!-- Card 1: Full-bleed photo + crisp floating white caption box at bottom -->
						<img src={sugPosterSrc(sug, idx)} alt={sug.headline} class="pv1-bg" />
						<div class="pv1-card">
							<div class="pv1-title">{sug.headline}</div>
							<div class="pv1-sub">{sug.angle} · {sug.aspectRatio}</div>
						</div>
					{:else}
						<!-- Card 2: Framed white gallery poster with top serif title + inset photo -->
						<div class="pv2-frame">
							<div class="pv2-title">{sug.headline}</div>
							<div class="pv2-sub">{sug.description}</div>
							<div class="pv2-photo">
								<img src={sugPosterSrc(sug, idx)} alt={sug.headline} />
							</div>
						</div>
					{/if}
				</div>
				<h3>{sug.title}</h3>
				<p>{sug.description}</p>
			</button>
		{/each}
	</div>
{/if}

{#if campaigns.length}
	<div class="campaigns-stack">
		{#each campaigns as cmp (cmp.id)}
			<section class="pomelli-card cmp-section">
				<div class="cmp-head">
					<div>
						<h2 class="pomelli-heading" style="font-size:26px;">{cmp.title}</h2>
						<p class="cmp-key-msg">{cmp.brief.keyMessage}</p>
					</div>
					{#if cmp.system1Verdict}
						<div class="cmp-badges">
							<span class="chip chip-lime">
								<span class="material-symbols-outlined" style="font-size:13px;">bolt</span>
								Alignment: {formatAlignment(cmp.system1Verdict)}/4
							</span>
							<span class={['chip', brandSafeBadge(cmp.system1Verdict).cls]}>
								Brand Safe: {brandSafeBadge(cmp.system1Verdict).pct}%
							</span>
						</div>
					{/if}
				</div>

				<div class="creatives-grid">
					{#each cmp.creatives as cr, idx (cr.id)}
						<article class="creative-card">
							{@render creativeCanvas(cr, creativeImgSrc(cr, idx), false)}
							<span class="cr-touch-hint" aria-hidden="true">
								<span class="material-symbols-outlined" style="font-size:15px;">edit</span>
							</span>
							<div class="cr-actions">
								<button
									type="button"
									class="btn-pill btn-primary cr-act-btn"
									onclick={() => openEditor(cr, creativeImgSrc(cr, idx))}
								>
									Edit
								</button>
								<button
									type="button"
									class="btn-pill btn-olive cr-act-btn"
									onclick={() => goto('/video')}
								>
									Animate
								</button>
								<button
									type="button"
									class="btn-icon cr-act-icon"
									aria-label="Download PNG"
									onclick={() => downloadCreativePng(cr, creativeImgSrc(cr, idx))}
								>
									<span class="material-symbols-outlined" style="font-size:16px;">download</span>
								</button>
							</div>
						</article>
					{/each}
				</div>
			</section>
		{/each}
	</div>
{/if}

<!-- Creative Editor Dialog -->
<dialog bind:this={editorDialog} class="pomelli-dialog wide" closedby="any">
	{#if editingCreative}
		<div class="editor-topbar">
			<h2 class="pomelli-heading" style="font-size:24px;">Creative Editor</h2>
			<div style="display:flex; gap:8px; flex-wrap:wrap;">
				<button type="button" class="btn-pill btn-olive" style="height:34px; font-size:12.5px;" onclick={fixLayoutWithWasm}>
					<span class="material-symbols-outlined" style="font-size:16px;">auto_fix_high</span>
					Fix layout (WASM)
				</button>
				<button
					type="button"
					class="btn-pill btn-ghost"
					style="height:34px; font-size:12.5px;"
					onclick={() => editingCreative && downloadCreativePng(editingCreative, editingImageSrc)}
				>
					<span class="material-symbols-outlined" style="font-size:16px;">download</span>
					PNG
				</button>
				<button type="button" class="btn-icon" aria-label="Close" onclick={() => editorDialog?.close()}>
					<span class="material-symbols-outlined">close</span>
				</button>
			</div>
		</div>
		<div class="editor-grid">
			<div class="editor-stage">
				<div class="editor-preview-wrap">
					{@render creativeCanvas(editingCreative, editingImageSrc, true)}
				</div>
				{#if layoutFixedBadge}
					<div class="chip chip-success" style="margin-top:12px;">{layoutFixedBadge}</div>
				{/if}
			</div>
			<div class="editor-inspector">
				<div class="ef">
					<label for="ed-headline">Headline</label>
					<input id="ed-headline" class="pomelli-input" bind:value={editingCreative.headline} />
				</div>
				<div class="ef">
					<label for="ed-subtext">Subtext</label>
					<textarea id="ed-subtext" class="pomelli-textarea" rows="3" bind:value={editingCreative.subtext}></textarea>
				</div>
				<div class="ef">
					<label for="ed-cta">CTA Label</label>
					<input id="ed-cta" class="pomelli-input" bind:value={editingCreative.cta} />
				</div>
				<div class="ef">
					<label for="ed-layout">Layout Style</label>
					<select id="ed-layout" class="pomelli-select" bind:value={editingCreative.layoutStyle}>
						<option value="editorial_top">Editorial Top</option>
						<option value="split_bottom">Split Bottom</option>
						<option value="fullbleed_overlay">Fullbleed Overlay</option>
						<option value="card_frame">Card Frame</option>
					</select>
				</div>
				<div style="display:grid; grid-template-columns:1fr 1fr; gap:10px;">
					<div class="ef">
						<label for="ed-bg">Background</label>
						<div class="color-field-row">
							<span class="color-dot-wrap">
								<span class="color-dot" style="background:{editingCreative.bgColor};">
									<input id="ed-bg" type="color" bind:value={editingCreative.bgColor} />
								</span>
							</span>
							<span class="color-hex">{editingCreative.bgColor}</span>
						</div>
					</div>
					<div class="ef">
						<label for="ed-accent">Accent</label>
						<div class="color-field-row">
							<span class="color-dot-wrap">
								<span class="color-dot" style="background:{editingCreative.accentColor};">
									<input id="ed-accent" type="color" bind:value={editingCreative.accentColor} />
								</span>
							</span>
							<span class="color-hex">{editingCreative.accentColor}</span>
						</div>
					</div>
				</div>
				<div class="ef">
					<label for="ed-font">Heading Font</label>
					<select id="ed-font" class="pomelli-select" bind:value={editingCreative.fontHeading}>
						{#each BRAND_FONT_OPTIONS as f}<option value={f}>{f}</option>{/each}
					</select>
				</div>
				<button type="button" class="btn-pill btn-primary" style="margin-top:10px;" onclick={saveCreative}>
					Save Creative
				</button>
			</div>
		</div>
	{/if}
</dialog>

<style>
	.page-head {
		text-align: center;
		padding: 18px 0 28px;
	}
	.composer-box {
		max-width: 840px;
		margin: 0 auto;
		background: #1c1d1e;
		border: 1px solid rgba(197, 209, 140, 0.5);
		border-radius: 26px;
		padding: 20px 22px 16px;
		box-shadow: 0 0 44px -18px rgba(197, 209, 140, 0.34);
	}
	.composer-input {
		flex: 1;
		background: transparent;
		border: none;
		outline: none;
		resize: none;
		font-size: 16px;
		color: #f3f3ee;
		line-height: 1.45;
	}
	.composer-input::placeholder {
		color: #8f938e;
	}
	.mic-btn {
		background: rgba(255, 255, 255, 0.08);
		color: #d6d9d5;
		flex-shrink: 0;
	}
	.mic-btn.mic-listening {
		background: rgba(197, 209, 140, 0.28);
		color: var(--pomelli-primary);
		box-shadow: 0 0 0 4px rgba(197, 209, 140, 0.18);
	}
	.composer-controls {
		display: flex;
		justify-content: space-between;
		align-items: center;
		flex-wrap: nowrap;
		gap: 10px;
		margin-top: 12px;
	}
	.composer-pills {
		display: flex;
		gap: 7px;
		flex-wrap: nowrap;
		align-items: center;
		min-width: 0;
		flex: 1;
	}
	.gm3-pill {
		height: 36px;
		padding: 0 12px;
		border-radius: 999px;
		background: #2b2c2f;
		border: 1px solid rgba(255, 255, 255, 0.08);
		color: #e3e3e3;
		font-size: 13px;
		font-weight: 500;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		white-space: nowrap;
		flex-shrink: 0;
		cursor: pointer;
		transition: background-color 0.14s ease, border-color 0.14s ease;
	}
	.gm3-pill.product-pill {
		flex-shrink: 1;
		min-width: 0;
	}
	.gm3-pill:hover {
		background: #35373b;
		border-color: rgba(255, 255, 255, 0.16);
	}
	.gm3-pill.active {
		background: var(--pomelli-secondary-container);
		color: var(--pomelli-primary);
		border-color: rgba(197, 209, 140, 0.35);
	}
	.gm3-pill .material-symbols-outlined {
		font-size: 17px;
	}
	.gm3-pill .drop-icon {
		margin-left: -4px;
		margin-right: -4px;
		font-size: 18px;
	}
	.pill-text {
		max-width: 145px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.generate-cta {
		height: 36px;
		padding: 0 18px;
		flex-shrink: 0;
		white-space: nowrap;
	}
	@media (max-width: 760px) {
		.composer-controls,
		.composer-pills {
			flex-wrap: wrap;
		}
		.generate-cta {
			margin-left: auto;
		}
	}
	.composer-disclaimer {
		text-align: center;
		font-size: 11.5px;
		color: var(--pomelli-muted);
		margin: 10px 0 34px;
	}

	/* Anchored popovers */
	.composer-popover {
		min-width: 248px;
		max-width: 320px;
	}
	@supports (position-area: block-end) {
		.composer-popover {
			position-area: block-end span-inline-end;
		}
	}
	.composer-popover.wide-pop {
		min-width: 296px;
	}
	.pop-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 6px 10px 8px;
		font-size: 11.5px;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--pomelli-muted);
	}
	.pop-clear {
		background: none;
		border: none;
		color: var(--pomelli-primary);
		font-size: 11.5px;
		cursor: pointer;
		padding: 0;
	}
	.pop-selected {
		background: rgba(197, 209, 140, 0.12);
		color: var(--pomelli-primary);
	}
	.pop-check {
		font-size: 17px;
		color: var(--pomelli-primary);
		margin-left: auto;
	}
	.pop-thumb {
		width: 32px;
		height: 32px;
		border-radius: 7px;
		object-fit: cover;
		flex-shrink: 0;
	}
	.pop-item-meta {
		display: flex;
		flex-direction: column;
		min-width: 0;
		flex: 1;
	}
	.pop-item-title {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.pop-item-sub {
		font-size: 11.5px;
		color: var(--pomelli-muted);
	}
	.pop-empty {
		padding: 10px 12px;
		font-size: 12.5px;
		color: var(--pomelli-muted);
		line-height: 1.45;
	}
	.pop-asset-grid {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 6px;
		padding: 4px 6px 6px;
	}
	.pop-asset-grid.preview-only {
		opacity: 0.72;
	}
	.pop-asset-tile {
		position: relative;
		aspect-ratio: 1;
		border-radius: 8px;
		overflow: hidden;
		border: 2px solid transparent;
		padding: 0;
		background: #1a1b1c;
		cursor: pointer;
	}
	.pop-asset-tile.picked {
		border-color: var(--pomelli-primary);
	}
	.pop-asset-tile img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.pop-asset-check {
		position: absolute;
		top: 3px;
		right: 3px;
		width: 18px;
		height: 18px;
		border-radius: 50%;
		background: var(--pomelli-primary);
		color: #181c04;
		display: grid;
		place-items: center;
	}
	.ratio-box {
		display: inline-block;
		border: 1.5px solid currentColor;
		border-radius: 2px;
		flex-shrink: 0;
	}
	.ratio-box.r-story { width: 10px; height: 16px; }
	.ratio-box.r-square { width: 14px; height: 14px; }
	.ratio-box.r-feed { width: 12px; height: 15px; }

	/* Suggestions section (matching step_10_media_0.png) */
	.section-label {
		font-size: 16px;
		font-weight: 500;
		margin: 0 0 16px;
		color: #e6e8e4;
	}
	.sug-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 16px;
	}
	@media (max-width: 900px) {
		.sug-grid {
			grid-template-columns: 1fr;
		}
	}
	.sug-card {
		background: #282a2c;
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: 20px;
		padding: 22px 20px 20px;
		text-align: left;
		cursor: pointer;
		display: flex;
		flex-direction: column;
		gap: 12px;
		transition: border-color 0.16s ease, transform 0.16s ease;
	}
	.sug-card:hover,
	.sug-card:focus-visible {
		border-color: var(--pomelli-primary);
		transform: translateY(-2px);
		outline: none;
	}
	.sug-poster {
		position: relative;
		width: 144px;
		height: 232px;
		margin: 0 auto 6px;
		border-radius: 12px;
		overflow: hidden;
		background: #f5f4ef;
		box-shadow: 0 14px 32px rgba(0, 0, 0, 0.38);
		display: flex;
		flex-direction: column;
	}
	/* Card 0: Editorial top ivory block + photo bottom */
	.pv0-top {
		padding: 12px 10px 9px;
		background: #f6f5f0;
		color: #161816;
		flex-shrink: 0;
	}
	.pv0-title {
		font-size: 11.5px;
		font-weight: 700;
		line-height: 1.18;
		letter-spacing: -0.02em;
		display: -webkit-box;
		-webkit-line-clamp: 3;
		line-clamp: 3;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}
	.pv0-sub {
		margin-top: 4px;
		font-size: 6.5px;
		line-height: 1.3;
		color: #555954;
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}
	.pv0-photo {
		flex: 1;
		min-height: 0;
		overflow: hidden;
	}
	.pv0-photo img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	/* Card 1: Full-bleed photo + floating white caption box */
	.poster-v1 {
		background: #181a18;
		justify-content: flex-end;
	}
	.pv1-bg {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
	}
	.pv1-card {
		position: relative;
		z-index: 2;
		margin: 0 9px 10px;
		padding: 8px 9px;
		border-radius: 5px;
		background: #f8f7f3;
		color: #161816;
		box-shadow: 0 6px 16px rgba(0, 0, 0, 0.28);
	}
	.pv1-title {
		font-size: 9px;
		font-weight: 700;
		line-height: 1.22;
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}
	.pv1-sub {
		margin-top: 3px;
		font-size: 6px;
		color: #5b5f59;
	}
	/* Card 2: Framed white gallery poster with top serif title + inset photo */
	.pv2-frame {
		flex: 1;
		display: flex;
		flex-direction: column;
		padding: 12px 10px 10px;
		background: #f6f5f0;
		color: #181a18;
		text-align: center;
	}
	.pv2-title {
		font-family: var(--font-display);
		font-size: 11px;
		font-weight: 600;
		line-height: 1.18;
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}
	.pv2-sub {
		margin: 5px 2px 8px;
		font-size: 6px;
		line-height: 1.3;
		color: #5b5f59;
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}
	.pv2-photo {
		flex: 1;
		min-height: 0;
		border-radius: 4px;
		overflow: hidden;
		border: 1px solid rgba(0, 0, 0, 0.08);
	}
	.pv2-photo img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}

	.sug-card h3 {
		margin: 0;
		font-size: 16.5px;
		font-weight: 600;
		color: #f3f3ee;
		line-height: 1.28;
	}
	.sug-card p {
		margin: 0;
		font-size: 12.5px;
		color: var(--pomelli-on-surface-variant);
		line-height: 1.48;
		display: -webkit-box;
		-webkit-line-clamp: 3;
		line-clamp: 3;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	/* Campaign Creatives Stack */
	.campaigns-stack {
		margin-top: 40px;
		display: flex;
		flex-direction: column;
		gap: 28px;
	}
	.cmp-section {
		padding: 22px;
	}
	.cmp-head {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 12px;
		flex-wrap: wrap;
		margin-bottom: 16px;
	}
	.cmp-key-msg {
		margin: 4px 0 0;
		font-size: 13px;
		color: var(--pomelli-on-surface-variant);
	}
	.cmp-badges {
		display: flex;
		gap: 6px;
		flex-wrap: wrap;
	}
	.creatives-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(225px, 1fr));
		gap: 16px;
	}
	.creative-card {
		position: relative;
		border-radius: 18px;
		overflow: hidden;
		border: 1px solid rgba(255, 255, 255, 0.09);
		background: #1a1b1c;
	}

	/* Shared 4-Layout Creative Renderer */
	.cr-frame {
		position: relative;
		width: 100%;
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}
	.cr-frame.editor-size {
		width: 320px;
		max-width: 100%;
		max-height: 490px;
		border-radius: 18px;
		box-shadow: 0 22px 54px rgba(0, 0, 0, 0.52);
	}
	.cr-headline {
		font-weight: 600;
		line-height: 1.12;
		letter-spacing: -0.02em;
	}
	.cr-headline.cr-italic {
		font-style: italic;
	}
	.cr-subtext {
		line-height: 1.38;
		opacity: 0.86;
	}
	.cr-cta {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 6px 13px;
		border-radius: 999px;
		font-size: 11px;
		font-weight: 600;
		align-self: flex-start;
		letter-spacing: 0.01em;
	}

	/* Layout 1: editorial_top */
	.cr-ed-top {
		padding: 16px 16px 12px;
		display: flex;
		flex-direction: column;
		gap: 6px;
		flex-shrink: 0;
		z-index: 2;
	}
	.cr-ed-photo {
		position: relative;
		flex: 1;
		min-height: 110px;
		margin: 0 10px 10px;
		border-radius: 12px;
		overflow: hidden;
	}
	.cr-ed-photo img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.cr-ed-cta {
		position: absolute;
		bottom: 10px;
		left: 10px;
		box-shadow: 0 4px 14px rgba(0, 0, 0, 0.3);
	}

	/* Layout 2: split_bottom */
	.cr-bg-full {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.cr-layout-split_bottom {
		justify-content: flex-end;
	}
	.cr-split-card {
		position: relative;
		z-index: 2;
		margin: 12px;
		padding: 14px;
		border-radius: 12px;
		display: flex;
		flex-direction: column;
		gap: 6px;
		box-shadow: 0 12px 30px rgba(0, 0, 0, 0.36);
	}

	/* Layout 3: fullbleed_overlay */
	.cr-layout-fullbleed_overlay {
		justify-content: flex-end;
	}
	.cr-full-scrim {
		position: absolute;
		inset: 0;
		background: linear-gradient(
			to top,
			rgba(11, 12, 11, 0.92) 0%,
			rgba(11, 12, 11, 0.56) 44%,
			rgba(0, 0, 0, 0.08) 100%
		);
		z-index: 1;
	}
	.cr-full-copy {
		position: relative;
		z-index: 2;
		padding: 18px;
		color: #ffffff;
		display: flex;
		flex-direction: column;
		gap: 7px;
	}

	/* Layout 4: card_frame */
	.cr-gallery-mat {
		flex: 1;
		min-height: 0;
		padding: 12px;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.cr-gallery-img {
		flex: 1;
		min-height: 90px;
		border-radius: 8px;
		overflow: hidden;
		border: 1px solid rgba(128, 128, 128, 0.22);
	}
	.cr-gallery-img img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.cr-gallery-footer {
		display: flex;
		flex-direction: column;
		gap: 5px;
		padding: 2px 2px 0;
		flex-shrink: 0;
	}

	/* Creative Card Hover/Focus/Touch Actions */
	.cr-touch-hint {
		position: absolute;
		bottom: 10px;
		right: 10px;
		z-index: 3;
		width: 28px;
		height: 28px;
		border-radius: 50%;
		background: rgba(19, 19, 20, 0.68);
		color: #f3f3ee;
		display: grid;
		place-items: center;
		border: 1px solid rgba(255, 255, 255, 0.14);
		pointer-events: none;
		transition: opacity 0.15s ease;
	}
	.cr-actions {
		position: absolute;
		top: 10px;
		right: 10px;
		z-index: 4;
		display: flex;
		gap: 6px;
		align-items: center;
		padding: 4px;
		border-radius: 999px;
		background: rgba(19, 19, 20, 0.64);
		backdrop-filter: blur(10px);
		border: 1px solid rgba(255, 255, 255, 0.12);
		opacity: 0;
		transform: translateY(-2px);
		transition: opacity 0.16s ease, transform 0.16s ease;
	}
	.creative-card:hover .cr-actions,
	.creative-card:focus-within .cr-actions {
		opacity: 1;
		transform: translateY(0);
	}
	.creative-card:hover .cr-touch-hint,
	.creative-card:focus-within .cr-touch-hint {
		opacity: 0;
	}
	@media (hover: none) {
		.cr-actions {
			opacity: 1;
			transform: none;
		}
		.cr-touch-hint {
			opacity: 0;
		}
	}
	.cr-act-btn {
		height: 30px;
		font-size: 12px;
		padding: 0 12px;
	}
	.cr-act-icon {
		background: rgba(255, 255, 255, 0.1);
		color: #fff;
		width: 30px;
		height: 30px;
	}

	/* Creative Editor Dialog */
	.editor-topbar {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 12px;
		padding: 18px 24px;
		border-bottom: 1px solid rgba(255, 255, 255, 0.08);
	}
	.editor-grid {
		display: grid;
		grid-template-columns: 1.15fr 0.85fr;
		gap: 20px;
		padding: 22px 24px;
		overflow-y: auto;
	}
	@media (max-width: 820px) {
		.editor-grid {
			grid-template-columns: 1fr;
		}
	}
	.editor-stage {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		background: #141516;
		border-radius: 18px;
		padding: 24px;
	}
	.editor-preview-wrap {
		display: flex;
		justify-content: center;
		width: 100%;
	}
	.editor-inspector {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.ef {
		display: flex;
		flex-direction: column;
		gap: 5px;
		font-size: 12.5px;
		color: var(--pomelli-on-surface-variant);
	}
	.color-field-row {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 5px 10px 5px 6px;
		border-radius: 12px;
		background: #171819;
		border: 1px solid var(--pomelli-outline);
	}
	.color-hex {
		font-family: var(--font-mono);
		font-size: 12px;
		color: var(--pomelli-on-surface-variant);
		text-transform: uppercase;
	}
</style>
