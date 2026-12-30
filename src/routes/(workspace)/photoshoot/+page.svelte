<script lang="ts">
	import { goto } from '$app/navigation';
	import { appState } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import { t } from '$lib/i18n/index.svelte';
	import { renderPhotoshootCanvas } from '$lib/client/studio';
	import {
		PHOTOSHOOT_CATEGORIES,
		PHOTOSHOOT_TEMPLATES,
		findPhotoshootTemplate
	} from '$lib/shared/photoshoot-templates';
	import {
		PHOTOSHOOT_LANDING_QUAD,
		getPhotoshootTemplateVisual
	} from '$lib/shared/showcase-media';
	import {
		ASPECT_RATIOS,
		getAspectRatioSpec,
		type AspectRatioKey,
		type AssetItem,
		type CatalogItem,
		type PhotoshootRecord,
		type PhotoshootResultItem
	} from '$lib/shared/types';

	let view = $state<'landing' | 'guided-1' | 'guided-2' | 'flexible' | 'results'>('landing');
	let aspectRatio = $state<AspectRatioKey>('9:16');
	let selectedProductTitle = $state('');
	let selectedProductImg = $state('');
	let selectedProductId = $state<string | null>(null);
	let selectedTemplateIds = $state<string[]>([
		'style-cozy-winter',
		'style-on-ice',
		'cons-studio',
		'cons-ingredient',
		'cons-in-use',
		'cons-contextual'
	]);
	let flexPrompt = $state('Give me a few inspiration images for my business');
	let expandedCats = $state<Record<string, boolean>>({
		'Style Inspirations': false,
		'Product shots: Consumables': false
	});
	let generating = $state(false);
	let autoPicking = $state(false);

	let catalog = $state<CatalogItem[]>([]);
	let assets = $state<AssetItem[]>([]);
	let photoshoots = $state<PhotoshootRecord[]>([]);
	let activeResults = $state<PhotoshootResultItem[]>([]);
	let activeAspectRatio = $state<AspectRatioKey>('9:16');
	let renderedUrls = $state<Record<string, string>>({});

	let ratioPopover = $state<HTMLElement | null>(null);
	let flexRatioPopover = $state<HTMLElement | null>(null);
	let activeRatioSpec = $derived(getAspectRatioSpec(aspectRatio));

	function catTemplatesFor(cat: (typeof PHOTOSHOOT_CATEGORIES)[number]) {
		return PHOTOSHOOT_TEMPLATES.filter((t) => t.category === cat);
	}

	function visibleTemplatesFor(cat: (typeof PHOTOSHOOT_CATEGORIES)[number]) {
		const list = catTemplatesFor(cat);
		return expandedCats[cat] ? list : list.slice(0, 5);
	}

	function shotImgSrc(shot: PhotoshootResultItem): string {
		return renderedUrls[shot.id] || shot.imageUrl || getPhotoshootTemplateVisual(shot.templateId).image;
	}

	function shotFilter(shot: PhotoshootResultItem): string {
		return renderedUrls[shot.id] ? 'none' : getPhotoshootTemplateVisual(shot.templateId).filter;
	}

	function hidePop(el: HTMLElement | null) {
		try {
			el?.hidePopover?.();
		} catch {
			// popover already closed
		}
	}

	async function load() {
		if (!appState.activeBusiness) return;
		const id = appState.activeBusiness.id;
		const [catData, astData, phData] = await Promise.all([
			pomelliGap.listCatalog(id),
			pomelliGap.listAssets(id),
			pomelliGap.listPhotoshoots(id)
		]);
		catalog = catData ?? [];
		assets = astData ?? [];
		photoshoots = phData ?? [];
	}

	$effect(() => {
		if (appState.activeBusiness) load();
	});

	function toggleTemplate(id: string) {
		if (selectedTemplateIds.includes(id)) {
			selectedTemplateIds = selectedTemplateIds.filter((x) => x !== id);
		} else if (selectedTemplateIds.length < 6) {
			selectedTemplateIds = [...selectedTemplateIds, id];
		} else {
			appState.toast('Maximum 6 templates selected');
		}
	}

	async function renderShots(results: PhotoshootResultItem[], ratio: AspectRatioKey) {
		const spec = getAspectRatioSpec(ratio);
		const aspect = spec.width / Math.max(1, spec.height);
		let scaleW = Math.min(800, spec.width);
		let scaleH = Math.round(scaleW / aspect);
		if (scaleH > 960) {
			scaleH = 960;
			scaleW = Math.round(scaleH * aspect);
		}
		if (scaleH < 200) {
			scaleH = 200;
			scaleW = Math.min(960, Math.round(scaleH * aspect));
		}
		const nextUrls: Record<string, string> = { ...renderedUrls };
		for (const shot of results) {
			if (nextUrls[shot.id]) continue;
			if (shot.source === 'wasm-studio') {
				nextUrls[shot.id] = await renderPhotoshootCanvas({
					productImageUrl: selectedProductImg,
					productTitle: selectedProductTitle || appState.activeBusiness?.name || 'Brand',
					templateId: shot.templateId,
					templateName: shot.templateName,
					presetId: shot.presetId,
					intensity: shot.intensity,
					backdropColor: shot.backdropColor,
					accentColor: shot.accentColor,
					lightingNote: shot.lightingNote,
					width: scaleW,
					height: Math.max(200, Math.min(960, scaleH))
				});
			} else {
				nextUrls[shot.id] = shot.imageUrl || getPhotoshootTemplateVisual(shot.templateId).image;
			}
		}
		renderedUrls = nextUrls;
	}

	async function openPastShoot(sh: PhotoshootRecord) {
		activeResults = sh.results;
		activeAspectRatio = sh.aspectRatio;
		view = 'results';
		await renderShots(sh.results, sh.aspectRatio);
	}

	async function autoPickSystem1() {
		if (!appState.activeBusiness) return;
		autoPicking = true;
		try {
			const data = await pomelliGap.suggestPhotoshootTemplates(appState.activeBusiness.id, {
				productTitle: selectedProductTitle || appState.activeBusiness.name
			});
			if (Array.isArray(data.pickedIds)) {
				selectedTemplateIds = data.pickedIds;
				appState.toast(`System-1 picked 6 templates (${data.system1Verdict?.model || 'laya'})`);
			}
		} finally {
			autoPicking = false;
		}
	}

	async function generate(mode: 'guided' | 'flexible') {
		if (!appState.activeBusiness) return;
		generating = true;
		try {
			const data = await pomelliGap.generatePhotoshoot(appState.activeBusiness.id, {
				mode,
				productAssetId: selectedProductId,
				productTitle: selectedProductTitle || appState.activeBusiness.name,
				productImageUrl: selectedProductImg,
				prompt: mode === 'flexible' ? flexPrompt : '',
				aspectRatio,
				templateIds: selectedTemplateIds
			});
			const shoot: PhotoshootRecord = data.photoshoot;
			photoshoots = [shoot, ...photoshoots];
			activeResults = shoot.results;
			activeAspectRatio = shoot.aspectRatio;
			view = 'results';

			await renderShots(shoot.results, shoot.aspectRatio);
			appState.toast(`Generated ${shoot.results.length} studio shots (${data.providerUsed})`);
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'Photoshoot generation failed');
		} finally {
			generating = false;
		}
	}

	async function saveToAssets(shot: PhotoshootResultItem) {
		if (!appState.activeBusiness) return;
		const url = renderedUrls[shot.id] || shot.imageUrl || getPhotoshootTemplateVisual(shot.templateId).image;
		await pomelliGap.createAsset(appState.activeBusiness.id, {
			kind: 'photoshoot',
			title: `${shot.templateName} Photoshoot`,
			urlOrData: url,
			source: 'wasm-studio'
		});
		appState.toast('Saved shot to Assets library');
	}
</script>

<div class="page-head">
	<h1 class="pomelli-heading" style="font-size:38px;">{t('page.photoshoot.title')}</h1>
	<p class="page-sub">
		{t('page.photoshoot.sub')}
	</p>
</div>

{#if view === 'landing'}
	<!-- Exact 2-mode landing (matching step_27_media_0.png) -->
	<div class="mode-grid" data-tour="photoshoot-hub">
		<button type="button" class="mode-card" onclick={() => (view = 'guided-1')}>
			<h2>{t('page.photoshoot.guidedTitle')}</h2>
			<p>Choose a product image and templates to get professional shots</p>
			<div class="mode-quad">
				{#each PHOTOSHOOT_LANDING_QUAD as q (q.label)}
					<div class="quad-tile">
						<img src={q.image} alt={q.label} loading="lazy" />
						<div class="quad-scrim"></div>
						<span>{q.label}</span>
					</div>
				{/each}
			</div>
		</button>
		<button type="button" class="mode-card" onclick={() => (view = 'flexible')}>
			<h2>{t('page.photoshoot.flexibleTitle')}</h2>
			<p>Describe the image you want with a prompt or edit an existing one</p>
			<div class="flex-preview">
				<div class="flex-preview-inner">
					<div class="flex-preview-text">
						Give me a few inspiration images for my business<span class="caret" aria-hidden="true"></span>
					</div>
					<div class="flex-preview-pills">
						<span class="preview-pill">
							<span class="material-symbols-outlined">add</span>
							Add Images
						</span>
						<span class="preview-pill">
							<span class="material-symbols-outlined">aspect_ratio</span>
							Story (9:16)
							<span class="material-symbols-outlined" style="font-size:16px; margin-left:-4px;">arrow_drop_down</span>
						</span>
					</div>
				</div>
			</div>
		</button>
	</div>

	{#if photoshoots.length}
		<h2 class="recent-head">Recent Photoshoots</h2>
		<div class="history-row">
			{#each photoshoots as sh (sh.id)}
				<button type="button" class="pomelli-card history-card" onclick={() => openPastShoot(sh)}>
					{#if sh.results[0]}
						<img
							src={shotImgSrc(sh.results[0])}
							alt=""
							class="history-thumb"
							style="filter:{shotFilter(sh.results[0])};"
						/>
					{/if}
					<div class="history-meta">
						<strong>{sh.mode === 'guided' ? 'Guided Shoot' : 'Flexible Edit'}</strong>
						<span>{sh.results.length} shots · {sh.aspectRatio}</span>
					</div>
				</button>
			{/each}
		</div>
	{/if}
{:else if view === 'guided-1' || view === 'guided-2'}
	<div class="guided-layout">
		<aside class="step-rail">
			<button
				type="button"
				class="btn-icon back-btn"
				aria-label="Back"
				onclick={() => (view = view === 'guided-2' ? 'guided-1' : 'landing')}
			>
				<span class="material-symbols-outlined">arrow_back</span>
			</button>
			<button
				type="button"
				class={['step-box', view === 'guided-1' && 'active']}
				onclick={() => (view = 'guided-1')}
			>
				<span class="s-title">Step 1: Choose Product Image</span>
				{#if selectedProductImg}
					<img src={selectedProductImg} alt={selectedProductTitle || 'Selected product'} class="s-thumb" />
				{:else}
					<div class="s-empty">
						<span class="material-symbols-outlined">inventory_2</span>
					</div>
				{/if}
			</button>
			<button
				type="button"
				class={['step-box', view === 'guided-2' && 'active']}
				onclick={() => (view = 'guided-2')}
			>
				<span class="s-title">Step 2: Choose Templates</span>
				<div class="s-mini-grid">
					{#each selectedTemplateIds.slice(0, 6) as tid (tid)}
						<div class="s-mini-tile" title={findPhotoshootTemplate(tid).name}>
							<img
								src={getPhotoshootTemplateVisual(tid).image}
								alt={findPhotoshootTemplate(tid).name}
								style="filter:{getPhotoshootTemplateVisual(tid).filter};"
							/>
						</div>
					{/each}
				</div>
			</button>
		</aside>

		<div class="guided-main">
			{#if view === 'guided-1'}
				<h2 class="step-heading">Choose Product Image</h2>
				<p class="step-sub">
					Select or upload a product image that you would like to use for the photoshoot.
				</p>
				<div class="pick-grid">
					{#each catalog as item (item.id)}
						<button
							type="button"
							class={['pick-tile', selectedProductId === item.id && 'selected']}
							onclick={() => {
								selectedProductId = item.id;
								selectedProductTitle = item.title;
								selectedProductImg = item.images[0] ?? '';
								view = 'guided-2';
							}}
						>
							{#if item.images[0]}
								<img src={item.images[0]} alt={item.title} />
							{:else}
								<span class="material-symbols-outlined" style="font-size:32px; color:var(--pomelli-primary);">shopping_bag</span>
							{/if}
							<span>{item.title}</span>
						</button>
					{/each}
					{#each assets as a (a.id)}
						<button
							type="button"
							class={['pick-tile', selectedProductImg === a.urlOrData && 'selected']}
							onclick={() => {
								selectedProductId = a.id;
								selectedProductTitle = a.title;
								selectedProductImg = a.urlOrData;
								view = 'guided-2';
							}}
						>
							<img src={a.urlOrData} alt={a.title} />
							<span>{a.title}</span>
						</button>
					{/each}
					<button
						type="button"
						class="pick-tile skip-tile"
						onclick={() => {
							selectedProductTitle = appState.activeBusiness?.name || 'Signature Product';
							selectedProductImg = '';
							view = 'guided-2';
						}}
					>
						<span class="material-symbols-outlined" style="font-size:28px;">auto_awesome</span>
						<span>Continue with Studio Scene</span>
					</button>
				</div>
			{:else}
				<div class="step2-top-row">
					<button type="button" class="add-style-banner" onclick={() => (view = 'flexible')}>
						<span class="material-symbols-outlined" style="font-size:28px;">add</span>
						<span>Add your own style</span>
					</button>
					<div class="autopick-card">
						<div>
							<h2 class="step-heading" style="font-size:18px;">Choose Templates ({selectedTemplateIds.length}/6)</h2>
							<p class="step-sub" style="margin:4px 0 0;">43 curated studio styles across 7 Pomelli categories.</p>
						</div>
						<button type="button" class="btn-pill btn-olive" onclick={autoPickSystem1} disabled={autoPicking}>
							{#if autoPicking}<span class="spinner"></span>{/if}
							<span class="material-symbols-outlined" style="font-size:16px;">bolt</span>
							System-1 Auto-Pick 6
						</button>
					</div>
				</div>

				{#each PHOTOSHOOT_CATEGORIES as cat (cat)}
					<section class="cat-section">
						<div class="cat-head">
							<h3>{cat}</h3>
							{#if catTemplatesFor(cat).length > 5 && expandedCats[cat]}
								<button
									type="button"
									class="btn-pill btn-ghost cat-toggle"
									onclick={() => (expandedCats[cat] = false)}
								>
									Show less
								</button>
							{/if}
						</div>
						<div class="tpl-grid">
							{#each visibleTemplatesFor(cat) as tpl (tpl.id)}
								<button
									type="button"
									class={['tpl-card', selectedTemplateIds.includes(tpl.id) && 'selected']}
									aria-pressed={selectedTemplateIds.includes(tpl.id)}
									onclick={() => toggleTemplate(tpl.id)}
								>
									<img
										src={getPhotoshootTemplateVisual(tpl.id).image}
										alt={tpl.name}
										class="tpl-img"
										style="filter:{getPhotoshootTemplateVisual(tpl.id).filter};"
										loading="lazy"
									/>
									<div class="tpl-scrim"></div>
									{#if selectedTemplateIds.includes(tpl.id)}
										<span class="tpl-check">
											<span class="material-symbols-outlined" style="font-size:15px;">check</span>
										</span>
									{/if}
									<span class={['tpl-label', selectedTemplateIds.includes(tpl.id) && 'active']}>{tpl.name}</span>
								</button>
							{/each}
							{#if catTemplatesFor(cat).length > 5 && !expandedCats[cat]}
								<button
									type="button"
									class="tpl-card tpl-see-more"
									onclick={() => (expandedCats[cat] = true)}
								>
									<span>See more</span>
								</button>
							{/if}
						</div>
					</section>
				{/each}
			{/if}

			<div class="shoot-bar-wrap sticky-scrim">
				<div class="shoot-bar">
					<span class="sel-count">({selectedTemplateIds.length}/6 selected)</span>
					<button
						type="button"
						class="gm3-pill"
						style="anchor-name:--ph-ratio-trigger;"
						popovertarget="ph-ratio-popover"
					>
						<span class="material-symbols-outlined">aspect_ratio</span>
						<span>{activeRatioSpec.label}</span>
						<span class="material-symbols-outlined drop-icon">arrow_drop_down</span>
					</button>
					<div
						id="ph-ratio-popover"
						bind:this={ratioPopover}
						popover="auto"
						class="pomelli-popover anchored"
						style="position-anchor:--ph-ratio-trigger;"
					>
						{#each ASPECT_RATIOS as r (r.key)}
							<button
								type="button"
								class={['popover-item', aspectRatio === r.key && 'pop-selected']}
								onclick={() => {
									aspectRatio = r.key;
									hidePop(ratioPopover);
								}}
							>
								<span style="flex:1;">{r.label}</span>
								{#if aspectRatio === r.key}<span class="material-symbols-outlined pop-check">check</span>{/if}
							</button>
						{/each}
					</div>
					<button
						type="button"
						class="gm3-pill ghost-pill"
						onclick={() => goto('/bdna')}
					>
						<span class="material-symbols-outlined">tune</span>
						<span>Model preferences</span>
					</button>
					<button
						type="button"
						class="btn-pill btn-primary"
						disabled={generating || selectedTemplateIds.length === 0}
						onclick={() => generate('guided')}
					>
						{#if generating}<span class="spinner"></span> Rendering...{:else}Generate{/if}
					</button>
				</div>
			</div>
		</div>
	</div>
{:else if view === 'flexible'}
	<div class="pomelli-card flex-editor-card">
		<button type="button" class="btn-pill btn-ghost" style="height:34px; margin-bottom:14px;" onclick={() => (view = 'landing')}>
			<span class="material-symbols-outlined" style="font-size:16px;">arrow_back</span>
			Back
		</button>
		<h2 style="margin:0 0 6px; font-size:20px;">Generate or edit images</h2>
		<p class="step-sub">
			Describe your desired shot or lighting mood — generates 4 distinct studio variations.
		</p>
		<textarea class="pomelli-textarea" rows="4" aria-label="Image generation prompt" bind:value={flexPrompt}></textarea>
		<div class="flex-editor-footer">
			<button
				type="button"
				class="gm3-pill"
				style="anchor-name:--flex-ratio-trigger;"
				popovertarget="flex-ratio-popover"
			>
				<span class="material-symbols-outlined">aspect_ratio</span>
				<span>{activeRatioSpec.label}</span>
				<span class="material-symbols-outlined drop-icon">arrow_drop_down</span>
			</button>
			<div
				id="flex-ratio-popover"
				bind:this={flexRatioPopover}
				popover="auto"
				class="pomelli-popover anchored"
				style="position-anchor:--flex-ratio-trigger;"
			>
				{#each ASPECT_RATIOS as r (r.key)}
					<button
						type="button"
						class={['popover-item', aspectRatio === r.key && 'pop-selected']}
						onclick={() => {
							aspectRatio = r.key;
							hidePop(flexRatioPopover);
						}}
					>
						<span style="flex:1;">{r.label}</span>
						{#if aspectRatio === r.key}<span class="material-symbols-outlined pop-check">check</span>{/if}
					</button>
				{/each}
			</div>
			<button type="button" class="btn-pill btn-primary" onclick={() => generate('flexible')} disabled={generating}>
				{#if generating}<span class="spinner"></span> Generating 4...{:else}Generate{/if}
			</button>
		</div>
	</div>
{:else}
	<div class="results-topbar">
		<button type="button" class="btn-pill btn-ghost" onclick={() => (view = 'guided-2')}>
			<span class="material-symbols-outlined" style="font-size:17px;">arrow_back</span>
			Back to Templates
		</button>
		<span class="chip chip-lime">Rendered with Rust WASM Pixel Filters · {appState.activeChatLabel}</span>
	</div>
	<div class="results-grid">
		{#each activeResults as shot (shot.id)}
			<article class="result-card">
				<div class="result-media" style="aspect-ratio:{activeAspectRatio.replace(':', '/')};">
					<img
						src={shotImgSrc(shot)}
						alt={shot.templateName}
						style="filter:{shotFilter(shot)};"
					/>
					<div class="result-float-actions">
						<a
							href={shotImgSrc(shot)}
							download="{shot.templateName.toLowerCase().replace(/[^a-z0-9]+/g, '-')}.png"
							class="btn-icon res-float-btn"
							aria-label="Download {shot.templateName}"
						>
							<span class="material-symbols-outlined" style="font-size:17px;">download</span>
						</a>
						<button
							type="button"
							class="btn-icon res-float-btn"
							aria-label="Save {shot.templateName} to Assets"
							onclick={() => saveToAssets(shot)}
						>
							<span class="material-symbols-outlined" style="font-size:17px;">bookmark_add</span>
						</button>
					</div>
				</div>
				<div class="res-body">
					<strong>{shot.templateName}</strong>
					<p>{shot.lightingNote}</p>
					<div class="res-cta-row">
						<a
							href={shotImgSrc(shot)}
							download="{shot.templateName.toLowerCase().replace(/[^a-z0-9]+/g, '-')}.png"
							class="btn-pill btn-primary res-btn"
						>
							Download
						</a>
						<button type="button" class="btn-pill btn-olive res-btn" onclick={() => saveToAssets(shot)}>
							Save to Assets
						</button>
					</div>
				</div>
			</article>
		{/each}
	</div>
{/if}

<style>
	.page-head {
		text-align: center;
		padding: 18px 0 30px;
	}
	.page-sub {
		color: var(--pomelli-on-surface-variant);
		margin: 8px auto 0;
		max-width: 560px;
		font-size: 14px;
		line-height: 1.48;
	}

	/* 2-mode landing (matching step_27_media_0.png) */
	.mode-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
		gap: 20px;
		max-width: 1080px;
		margin: 0 auto;
	}
	.mode-card {
		background: #232426;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 24px;
		padding: 26px;
		text-align: left;
		cursor: pointer;
		display: flex;
		flex-direction: column;
		gap: 6px;
		transition: border-color 0.16s ease, transform 0.16s ease;
	}
	.mode-card:hover,
	.mode-card:focus-visible {
		border-color: var(--pomelli-primary);
		transform: translateY(-2px);
		outline: none;
	}
	.mode-card h2 {
		margin: 0;
		font-size: 20px;
		font-weight: 500;
		color: #f3f3ee;
	}
	.mode-card p {
		margin: 0 0 16px;
		font-size: 13.5px;
		color: var(--pomelli-on-surface-variant);
	}
	.mode-quad {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 10px;
	}
	.quad-tile {
		position: relative;
		height: 122px;
		border-radius: 14px;
		overflow: hidden;
		background: #171819;
	}
	.quad-tile img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
		transition: transform 0.3s ease;
	}
	.mode-card:hover .quad-tile img {
		transform: scale(1.05);
	}
	.quad-scrim {
		position: absolute;
		inset: 0;
		background: linear-gradient(to top, rgba(12, 13, 12, 0.65) 0%, rgba(0, 0, 0, 0) 55%);
	}
	.quad-tile span {
		position: absolute;
		left: 10px;
		bottom: 9px;
		font-size: 11.5px;
		font-weight: 600;
		color: #f5f5f0;
		letter-spacing: 0.01em;
	}

	/* Nested prompt preview card matching step_27_media_0.png */
	.flex-preview {
		flex: 1;
		min-height: 254px;
		border-radius: 18px;
		background: #171819;
		border: 1px solid rgba(255, 255, 255, 0.06);
		padding: 16px;
		display: flex;
	}
	.flex-preview-inner {
		flex: 1;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 14px;
		padding: 20px;
		display: flex;
		flex-direction: column;
		justify-content: space-between;
	}
	.flex-preview-text {
		color: #f3f3ee;
		font-size: 15.5px;
		line-height: 1.45;
	}
	.caret {
		display: inline-block;
		width: 1.5px;
		height: 17px;
		background: #e3e3e3;
		vertical-align: -3px;
		margin-left: 2px;
	}
	.flex-preview-pills {
		display: flex;
		gap: 8px;
		flex-wrap: wrap;
	}
	.preview-pill {
		height: 34px;
		padding: 0 13px;
		border-radius: 999px;
		background: #282a2c;
		border: 1px solid rgba(255, 255, 255, 0.08);
		color: #e3e3e3;
		font-size: 12.5px;
		font-weight: 500;
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}
	.preview-pill .material-symbols-outlined {
		font-size: 16px;
	}

	.recent-head {
		font-size: 16px;
		font-weight: 500;
		margin: 36px 0 12px;
	}
	.history-row {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
		gap: 12px;
	}
	.history-card {
		padding: 10px 12px;
		display: flex;
		align-items: center;
		gap: 12px;
		text-align: left;
		cursor: pointer;
	}
	.history-thumb {
		width: 48px;
		height: 48px;
		border-radius: 10px;
		object-fit: cover;
		flex-shrink: 0;
	}
	.history-meta {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.history-meta span {
		font-size: 12px;
		color: var(--pomelli-muted);
	}

	/* Guided 2-step flow (matching step_41_media_0.png) */
	.guided-layout {
		display: grid;
		grid-template-columns: 188px 1fr;
		gap: 24px;
		align-items: start;
	}
	@media (max-width: 820px) {
		.guided-layout {
			grid-template-columns: 1fr;
		}
	}
	.step-rail {
		display: flex;
		flex-direction: column;
		gap: 12px;
		position: sticky;
		top: 16px;
	}
	.back-btn {
		background: var(--pomelli-olive-tile);
		color: #e4ebb8;
		margin-bottom: 4px;
	}
	.step-box {
		background: #1e1f21;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 16px;
		padding: 12px;
		text-align: left;
		cursor: pointer;
		display: flex;
		flex-direction: column;
		gap: 10px;
		transition: border-color 0.14s ease;
	}
	.step-box.active {
		border-color: var(--pomelli-primary);
	}
	.s-title {
		font-size: 12.5px;
		font-weight: 500;
		color: #e3e3e3;
		line-height: 1.35;
	}
	.s-thumb {
		width: 68px;
		height: 68px;
		border-radius: 10px;
		object-fit: cover;
		margin: 4px auto;
	}
	.s-empty {
		width: 68px;
		height: 68px;
		border-radius: 10px;
		background: #2b2c2f;
		margin: 4px auto;
		display: grid;
		place-items: center;
		color: var(--pomelli-on-surface-variant);
	}
	.s-mini-grid {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 5px;
	}
	.s-mini-tile {
		aspect-ratio: 1;
		border-radius: 7px;
		overflow: hidden;
		background: #2b2c2f;
	}
	.s-mini-tile img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}

	.guided-main {
		padding-bottom: 104px;
		min-width: 0;
	}
	.step-heading {
		margin: 0 0 6px;
		font-size: 20px;
		font-weight: 500;
		color: #f3f3ee;
	}
	.step-sub {
		margin: 0 0 18px;
		color: var(--pomelli-muted);
		font-size: 13.5px;
	}
	.step2-top-row {
		display: grid;
		grid-template-columns: minmax(220px, 280px) 1fr;
		gap: 16px;
		align-items: stretch;
		margin-bottom: 24px;
	}
	@media (max-width: 960px) {
		.step2-top-row {
			grid-template-columns: 1fr;
		}
	}
	.add-style-banner {
		min-height: 108px;
		border-radius: 18px;
		border: 1px solid rgba(197, 209, 140, 0.22);
		background: #474e12;
		color: #eef4d0;
		font-size: 14px;
		font-weight: 500;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 6px;
		cursor: pointer;
		transition: background-color 0.16s ease, border-color 0.16s ease;
	}
	.add-style-banner:hover {
		background: #535c18;
		border-color: var(--pomelli-primary);
	}
	.autopick-card {
		background: #1d1e20;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 18px;
		padding: 18px 20px;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 14px;
		flex-wrap: wrap;
	}

	.pick-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(144px, 1fr));
		gap: 12px;
	}
	.pick-tile {
		background: #232426;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 16px;
		padding: 10px;
		cursor: pointer;
		display: flex;
		flex-direction: column;
		gap: 8px;
		align-items: center;
		font-size: 12px;
	}
	.pick-tile.selected {
		border-color: var(--pomelli-primary);
	}
	.pick-tile img {
		width: 100%;
		aspect-ratio: 1;
		object-fit: cover;
		border-radius: 10px;
	}
	.skip-tile {
		min-height: 156px;
		justify-content: center;
		background: var(--pomelli-olive-tile);
		color: #e8efc0;
	}

	/* Photographic template tiles (matching step_41_media_0.png) */
	.cat-section {
		margin-bottom: 24px;
	}
	.cat-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 12px;
	}
	.cat-head h3 {
		margin: 0;
		font-size: 15px;
		font-weight: 500;
		color: #e6e8e4;
	}
	.cat-toggle {
		height: 28px;
		font-size: 12px;
		padding: 0 12px;
	}
	.tpl-grid {
		display: grid;
		grid-template-columns: repeat(6, minmax(0, 1fr));
		gap: 10px;
	}
	@media (max-width: 1220px) {
		.tpl-grid {
			grid-template-columns: repeat(4, minmax(0, 1fr));
		}
	}
	@media (max-width: 680px) {
		.tpl-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
	.tpl-card {
		position: relative;
		aspect-ratio: 1 / 1;
		border-radius: 16px;
		border: 2px solid transparent;
		padding: 8px;
		display: flex;
		align-items: flex-end;
		justify-content: center;
		cursor: pointer;
		overflow: hidden;
		background: #1d1e20;
		transition: border-color 0.14s ease, transform 0.14s ease;
	}
	.tpl-card:hover {
		transform: translateY(-1px);
	}
	.tpl-card.selected {
		border-color: var(--pomelli-primary);
		box-shadow: 0 0 0 1px rgba(197, 209, 140, 0.35);
	}
	.tpl-img {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
		transition: transform 0.25s ease;
	}
	.tpl-card:hover .tpl-img {
		transform: scale(1.04);
	}
	.tpl-scrim {
		position: absolute;
		inset: 0;
		background: linear-gradient(to top, rgba(14, 15, 14, 0.56) 0%, rgba(0, 0, 0, 0) 56%);
		pointer-events: none;
	}
	.tpl-check {
		position: absolute;
		top: 8px;
		right: 8px;
		z-index: 3;
		width: 24px;
		height: 24px;
		border-radius: 50%;
		background: var(--pomelli-primary);
		color: #181c04;
		display: grid;
		place-items: center;
		box-shadow: 0 4px 10px rgba(0, 0, 0, 0.35);
	}
	.tpl-label {
		position: relative;
		z-index: 2;
		width: 100%;
		padding: 5px 7px;
		border-radius: 8px;
		background: rgba(24, 25, 26, 0.72);
		backdrop-filter: blur(8px);
		color: #eceee8;
		font-size: 11.5px;
		font-weight: 600;
		text-align: center;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.tpl-label.active {
		background: var(--pomelli-primary);
		color: #181c04;
	}
	.tpl-see-more {
		align-items: center;
		background: #2f3133;
		border: 1px solid rgba(255, 255, 255, 0.08);
		color: #e3e3e3;
		font-size: 13px;
		font-weight: 500;
	}
	.tpl-see-more:hover {
		background: #3a3c40;
		border-color: rgba(255, 255, 255, 0.16);
	}

	/* Clean dark frosted bottom action dock wrapped inside .sticky-scrim */
	.shoot-bar-wrap {
		position: sticky;
		bottom: 0;
		z-index: 24;
		margin: 8px -8px 0;
		padding: 36px 8px 14px;
	}
	.shoot-bar {
		padding: 12px 14px 12px 20px;
		background: rgba(24, 25, 26, 0.9);
		backdrop-filter: blur(16px);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 999px;
		box-shadow: 0 14px 36px rgba(0, 0, 0, 0.52);
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 10px;
		flex-wrap: wrap;
	}
	.sel-count {
		font-size: 13px;
		color: var(--pomelli-on-surface-variant);
		margin-right: 4px;
	}
	.gm3-pill {
		height: 38px;
		padding: 0 14px;
		border-radius: 999px;
		background: #282a2c;
		border: 1px solid rgba(255, 255, 255, 0.1);
		color: #e3e3e3;
		font-size: 13px;
		font-weight: 500;
		display: inline-flex;
		align-items: center;
		gap: 7px;
		cursor: pointer;
	}
	.gm3-pill:hover {
		background: #34363a;
	}
	.gm3-pill.ghost-pill {
		background: #232426;
	}
	.gm3-pill .material-symbols-outlined {
		font-size: 17px;
	}
	.gm3-pill .drop-icon {
		margin-left: -4px;
		margin-right: -4px;
	}
	.pop-selected {
		background: rgba(197, 209, 140, 0.12);
		color: var(--pomelli-primary);
	}
	.pop-check {
		font-size: 17px;
		color: var(--pomelli-primary);
	}

	/* Flexible Editor */
	.flex-editor-card {
		max-width: 780px;
		margin: 0 auto;
		padding: 28px;
	}
	.flex-editor-footer {
		display: flex;
		justify-content: space-between;
		align-items: center;
		flex-wrap: wrap;
		gap: 10px;
		margin-top: 14px;
	}

	/* Results view */
	.results-topbar {
		display: flex;
		justify-content: space-between;
		align-items: center;
		flex-wrap: wrap;
		gap: 10px;
		margin-bottom: 18px;
	}
	.results-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
		gap: 18px;
	}
	.result-card {
		background: #232426;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 20px;
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}
	.result-media {
		position: relative;
		width: 100%;
		overflow: hidden;
		background: #171819;
	}
	.result-media img {
		width: 100%;
		height: 100%;
		display: block;
		object-fit: cover;
	}
	.result-float-actions {
		position: absolute;
		top: 10px;
		right: 10px;
		display: flex;
		gap: 6px;
	}
	.res-float-btn {
		width: 34px;
		height: 34px;
		background: rgba(19, 19, 20, 0.68);
		backdrop-filter: blur(8px);
		border: 1px solid rgba(255, 255, 255, 0.14);
		color: #f3f3ee;
	}
	.res-float-btn:hover {
		background: rgba(19, 19, 20, 0.88);
	}
	.res-body {
		padding: 14px 16px 16px;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
	.res-body p {
		margin: 0;
		font-size: 12.5px;
		color: var(--pomelli-on-surface-variant);
		line-height: 1.45;
	}
	.res-cta-row {
		display: flex;
		gap: 8px;
		margin-top: 2px;
	}
	.res-btn {
		height: 32px;
		font-size: 12px;
		padding: 0 14px;
	}
</style>
