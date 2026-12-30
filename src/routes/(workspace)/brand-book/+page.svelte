<script lang="ts">
	import { goto } from '$app/navigation';
	import { appState, attachDialogLightDismiss } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import { t } from '$lib/i18n/index.svelte';
	import { EDITORIAL_DEFAULTS } from '$lib/shared/showcase-media';
	import { rgbToHslCmyk, type ColorSpaceInfo } from '$lib/wasm/engine';
	import type { AssetItem, BrandBookRecord } from '$lib/shared/types';

	let book = $state<BrandBookRecord | null>(null);
	let assets = $state<AssetItem[]>([]);
	let colorSpecs = $state<ColorSpaceInfo[]>([]);
	let setupDialog = $state<HTMLDialogElement | null>(null);
	let coverFileInput = $state<HTMLInputElement | null>(null);
	let setupStep = $state<1 | 2>(1);
	let draftCover = $state<string>(EDITORIAL_DEFAULTS[0]);
	let draftImages = $state<string[]>([]);
	let editorialIdx = $state(0);
	let showUrlField = $state(false);

	const biz = $derived(appState.activeBusiness);

	function isPresetCover(val: string | undefined): boolean {
		return val === 'preset:accent' || val === 'preset:white' || val === 'preset:obsidian';
	}

	function contrastText(hex: string): string {
		const clean = hex.replace('#', '');
		if (clean.length !== 6) return '#ffffff';
		const r = parseInt(clean.slice(0, 2), 16);
		const g = parseInt(clean.slice(2, 4), 16);
		const b = parseInt(clean.slice(4, 6), 16);
		const lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
		return lum > 0.62 ? '#111111' : '#ffffff';
	}

	const accentHex = $derived(biz?.colors[0]?.hex || '#00a9e0');

	const coverStyle = $derived.by(() => {
		const val = book?.coverImage?.trim() || '';
		if (val === 'preset:accent') {
			return {
				bg: accentHex,
				color: contrastText(accentHex),
				isLight: contrastText(accentHex) === '#111111'
			};
		}
		if (val === 'preset:white') {
			return { bg: '#ffffff', color: '#111111', isLight: true };
		}
		if (val === 'preset:obsidian') {
			return { bg: '#090a0b', color: '#f6f6f2', isLight: false };
		}
		const photo = val || EDITORIAL_DEFAULTS[0];
		return {
			bg: `linear-gradient(180deg, rgba(16,18,14,0.34) 0%, rgba(16,18,14,0.58) 100%), url("${photo}")`,
			color: '#ffffff',
			isLight: false
		};
	});

	const editorialPreviewUrl = $derived(
		draftCover && !isPresetCover(draftCover) ? draftCover : EDITORIAL_DEFAULTS[editorialIdx]
	);

	async function load() {
		if (!appState.activeBusiness) return;
		const id = appState.activeBusiness.id;
		const [bData, aData] = await Promise.all([
			pomelliGap.getBrandBook({ businessId: id }),
			pomelliGap.listAssets(id)
		]);
		assets = aData ?? [];
		book = bData.brandBook;
		if (!book) {
			book = await pomelliGap.upsertBrandBook(id, {});
		}
		draftCover = book?.coverImage || EDITORIAL_DEFAULTS[0];
		draftImages = book?.selectedImages || assets.slice(0, 5).map((a) => a.urlOrData);
		if (appState.activeBusiness.colors.length) {
			colorSpecs = await Promise.all(appState.activeBusiness.colors.map((c) => rgbToHslCmyk(c.hex)));
		}
	}

	$effect(() => {
		if (appState.activeBusiness) load();
		return attachDialogLightDismiss(setupDialog);
	});

	async function togglePublish() {
		if (!book) return;
		book = await pomelliGap.upsertBrandBook(book.businessId, { published: !book.published });
		appState.toast(book?.published ? 'Brand Book published!' : 'Brand Book set to unpublished');
	}

	function openEditModal() {
		setupStep = 1;
		draftCover = book?.coverImage || EDITORIAL_DEFAULTS[0];
		draftImages = book?.selectedImages || assets.slice(0, 5).map((a) => a.urlOrData);
		showUrlField = false;
		setupDialog?.showModal();
	}

	function handleCoverUpload(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		if (!file) return;
		const reader = new FileReader();
		reader.onload = () => {
			if (typeof reader.result === 'string') {
				draftCover = reader.result;
			}
		};
		reader.readAsDataURL(file);
		input.value = '';
	}

	function cycleEditorialCover() {
		editorialIdx = (editorialIdx + 1) % EDITORIAL_DEFAULTS.length;
		draftCover = EDITORIAL_DEFAULTS[editorialIdx];
	}

	async function saveSetup() {
		if (!book) return;
		book = await pomelliGap.upsertBrandBook(book.businessId, {
			coverImage: draftCover,
			selectedImages: draftImages
		});
		setupDialog?.close();
		appState.toast('Updated Brand Book cover & imagery');
	}
</script>

<div class="page-head no-print">
	<h1 class="pomelli-heading" style="font-size:34px;">Your Brand Book</h1>
	<p class="page-sub">{t('page.brandBook.intro')}</p>
</div>

{#if book && biz}
	<div class="bb-shell">
		<div class="bb-topbar no-print" data-tour="brand-book-bar">
			<span class={['chip', book.published ? 'chip-success' : 'chip-danger']}>
				{book.published ? 'Brand Book published' : 'Brand Book not published'}
			</span>
			<div class="topbar-actions">
				<label class="gm3-switch">
					<span>Publish</span>
					<input
						type="checkbox"
						role="switch"
						checked={book.published}
						onchange={togglePublish}
					/>
					<span class="gm3-switch-track"><span class="gm3-switch-thumb"></span></span>
				</label>
			</div>
		</div>

		<article class="brand-book-canvas">
			<header
				class="bb-cover"
				style="background:{coverStyle.bg}; background-size:cover; background-position:center; color:{coverStyle.color};"
			>
				<div class={['bb-made-by', coverStyle.isLight && 'light']}>
					Brand Book made by <span>Pomelli</span>
				</div>
				<h2 style="font-family:'{biz.fonts[0]?.family || 'Playfair Display'}', serif;">
					{biz.name}
				</h2>
				<div class="bb-cover-kicker">BRAND BOOK</div>
			</header>

			<section class="bb-sec">
				<div class="bb-sec-num">01 Brand Overview</div>
				<div class="bb-two">
					<p class="bb-body-copy">{biz.overview}</p>
					<blockquote
						class="bb-quote"
						style="font-family:'{biz.fonts[0]?.family || 'Playfair Display'}', serif;"
					>
						"{biz.tagline}"
					</blockquote>
				</div>
				<div class="bb-dot-row">
					{#each biz.colors as c}
						<span
							class="bb-swatch-dot"
							style="background:{c.hex};"
							title="{c.name} {c.hex}"
						></span>
					{/each}
				</div>
			</section>

			<section class="bb-sec bb-sec-alt">
				<div class="bb-sec-num">02. Brand Logo</div>
				<div class="bb-two">
					<div class="bb-logo-box">
						{#if biz.logoUrl}
							<img src={biz.logoUrl} alt={biz.name} class="bb-logo-img" />
						{:else}
							<div
								class="bb-logo-wordmark"
								style="font-family:'{biz.fonts[0]?.family || 'Playfair Display'}', serif; color:{biz.colors[0]?.hex || '#181c04'};"
							>
								{biz.name}
							</div>
						{/if}
					</div>
					<div>
						<h3 class="bb-subhead">Logo Clear Space</h3>
						<div class="bb-clear-box">
							<span>{biz.name}</span>
						</div>
						<p class="bb-rule-copy">
							Clear Space: <strong>{book.sections.logoRules.clearSpacePx} px on each side</strong><br />
							Minimum Size: <strong>{book.sections.logoRules.minWidthInch} / {book.sections.logoRules.minWidthPx} px width</strong>
						</p>
						<p class="bb-rule-note">{book.sections.logoRules.note}</p>
					</div>
				</div>
			</section>

			<section class="bb-sec">
				<div class="bb-sec-num">03 Typography</div>
				<div class="bb-two">
					{#each biz.fonts as f}
						<div class="bb-type-col">
							<div class="bb-type-role">{f.role}</div>
							<div class="bb-type-aa" style="font-family:'{f.family}', serif;">Aa</div>
							<div class="bb-type-name">{f.family}</div>
							<div class="bb-type-alpha" style="font-family:'{f.family}', serif;">
								ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz 0123456789
							</div>
						</div>
					{/each}
				</div>
			</section>

			<section class="bb-sec bb-sec-alt">
				<div class="bb-sec-num">04. Color Palette</div>
				<div class="bb-palette-grid">
					{#each biz.colors as c, idx}
						<div class="bb-color-card">
							<div class="bb-color-fill" style="background:{c.hex};"></div>
							<div class="bb-color-meta">
								<div class="bb-color-name">{c.name}</div>
								<div>HEX: {c.hex.toUpperCase()}</div>
								{#if colorSpecs[idx]}
									<div>RGB: {colorSpecs[idx].rgb.label}</div>
									<div>CMYK: {colorSpecs[idx].cmyk.label}</div>
									<div>HSL: {colorSpecs[idx].hsl.label}</div>
								{/if}
							</div>
						</div>
					{/each}
				</div>
			</section>

			<section class="bb-sec">
				<div class="bb-sec-num">05. Brand Voice</div>
				<div class="bb-voice-grid">
					<div>
						<h4 class="bb-voice-head">Values</h4>
						{#each biz.brandValues as v}<div class="bb-voice-item">· {v}</div>{/each}
					</div>
					<div>
						<h4 class="bb-voice-head">Aesthetic</h4>
						{#each biz.brandAesthetic as a}<div class="bb-voice-item">· {a}</div>{/each}
					</div>
					<div>
						<h4 class="bb-voice-head">Tone of Voice</h4>
						{#each biz.toneOfVoice as t}<div class="bb-voice-item">· {t}</div>{/each}
					</div>
				</div>
			</section>
		</article>

		<div class="bb-bottom no-print">
			<button type="button" class="btn-pill btn-outline" onclick={openEditModal}>
				<span class="material-symbols-outlined" style="font-size:17px;">edit</span>
				Edit
			</button>
			<button type="button" class="btn-pill btn-outline" onclick={() => window.print()}>
				<span class="material-symbols-outlined" style="font-size:17px;">download</span>
				Download PDF
			</button>
			<a href="/brand-book/{book.slug}" target="_blank" rel="noreferrer" class="btn-pill btn-primary">
				<span class="material-symbols-outlined" style="font-size:17px;">open_in_new</span>
				Open in New Tab
			</a>
		</div>
	</div>
{/if}

<dialog bind:this={setupDialog} class="pomelli-dialog narrow cover-dialog" closedby="any" aria-labelledby="cover-modal-title">
	<div class="modal-body">
		<div class="modal-head">
			<div>
				<span class="modal-eyebrow">Brand Book</span>
				<h2 id="cover-modal-title" class="modal-title">
					{setupStep === 1 ? 'Step 1 of 2: Choose a Brand Book cover' : 'Step 2 of 2: Confirm your images'}
				</h2>
				<p class="modal-sub">
					{#if setupStep === 1}
						Pick from one of these covers generated based on your Business Profile, or upload your own image as a cover.
					{:else}
						Choose up to 7 images from your brand library to feature inside your Brand Book.
					{/if}
				</p>
			</div>
			<button type="button" class="modal-close" aria-label="Close" onclick={() => setupDialog?.close()}>
				<span class="material-symbols-outlined" style="font-size:19px;">close</span>
			</button>
		</div>

		{#if setupStep === 1 && biz}
			<input
				bind:this={coverFileInput}
				type="file"
				accept="image/*"
				class="sr-only-file"
				onchange={handleCoverUpload}
				aria-label="Upload cover image"
			/>

			<div class="cover-action-grid">
				<button type="button" class="cover-action-tile" onclick={() => coverFileInput?.click()}>
					<span class="material-symbols-outlined">add_photo_alternate</span>
					<span>Select image</span>
				</button>
				<button type="button" class="cover-action-tile" onclick={cycleEditorialCover}>
					<span class="material-symbols-outlined">photo_library</span>
					<span>Use brand editorial</span>
				</button>
			</div>

			<div class="cover-preset-grid">
				<button
					type="button"
					class={['cover-preset', !isPresetCover(draftCover) && 'selected']}
					style="background-image:linear-gradient(180deg, rgba(16,18,14,0.28), rgba(16,18,14,0.56)), url('{editorialPreviewUrl}'); color:#ffffff;"
					onclick={() => (draftCover = editorialPreviewUrl)}
				>
					{#if !isPresetCover(draftCover)}
						<span class="preset-check" aria-hidden="true">
							<span class="material-symbols-outlined" style="font-size:15px;">check</span>
						</span>
					{/if}
					<span class="preset-brand">{biz.name}</span>
					<span class="preset-kicker">BRAND BOOK</span>
					<span class="material-symbols-outlined preset-sparkle" aria-hidden="true">auto_awesome</span>
				</button>

				<button
					type="button"
					class={['cover-preset', draftCover === 'preset:accent' && 'selected']}
					style="background:{accentHex}; color:{contrastText(accentHex)};"
					onclick={() => (draftCover = 'preset:accent')}
				>
					{#if draftCover === 'preset:accent'}
						<span class="preset-check" aria-hidden="true">
							<span class="material-symbols-outlined" style="font-size:15px;">check</span>
						</span>
					{/if}
					<span class="preset-brand">{biz.name}</span>
					<span class="preset-kicker">BRAND BOOK</span>
				</button>

				<button
					type="button"
					class={['cover-preset', draftCover === 'preset:white' && 'selected']}
					style="background:#ffffff; color:#111111;"
					onclick={() => (draftCover = 'preset:white')}
				>
					{#if draftCover === 'preset:white'}
						<span class="preset-check" aria-hidden="true">
							<span class="material-symbols-outlined" style="font-size:15px;">check</span>
						</span>
					{/if}
					<span class="preset-brand">{biz.name}</span>
					<span class="preset-kicker">BRAND BOOK</span>
				</button>

				<button
					type="button"
					class={['cover-preset', draftCover === 'preset:obsidian' && 'selected']}
					style="background:#050607; color:#f6f6f2;"
					onclick={() => (draftCover = 'preset:obsidian')}
				>
					{#if draftCover === 'preset:obsidian'}
						<span class="preset-check" aria-hidden="true">
							<span class="material-symbols-outlined" style="font-size:15px;">check</span>
						</span>
					{/if}
					<span class="preset-brand">{biz.name}</span>
					<span class="preset-kicker">BRAND BOOK</span>
				</button>
			</div>

			<div class="cover-extra-row">
				<button type="button" class="link-toggle" onclick={() => (showUrlField = !showUrlField)}>
					{showUrlField ? 'Hide custom image URL' : 'Paste custom image URL'}
				</button>
				<button type="button" class="link-toggle" onclick={() => goto('/bdna')}>
					Edit Business Profile
				</button>
			</div>

			{#if showUrlField}
				<input
					class="pomelli-input"
					placeholder="https://example.com/cover.jpg"
					aria-label="Custom cover image URL"
					bind:value={draftCover}
				/>
			{/if}

			<div class="modal-footer">
				<button type="button" class="btn-text-cancel" onclick={() => setupDialog?.close()}>
					Cancel
				</button>
				<div class="modal-footer-right">
					<button type="button" class="btn-pill btn-olive step-btn" onclick={() => (setupStep = 2)}>
						Step 2: Images
					</button>
					<button type="button" class="btn-pill btn-primary" onclick={saveSetup}>
						Confirm
					</button>
				</div>
			</div>
		{:else}
			<div class="asset-grid">
				{#each assets as a}
					<button
						type="button"
						class={['asset-tile', draftImages.includes(a.urlOrData) && 'selected']}
						onclick={() => {
							draftImages = draftImages.includes(a.urlOrData)
								? draftImages.filter((u) => u !== a.urlOrData)
								: [...draftImages, a.urlOrData].slice(0, 7);
						}}
					>
						<img src={a.urlOrData} alt={a.title} />
						{#if draftImages.includes(a.urlOrData)}
							<span class="preset-check small" aria-hidden="true">
								<span class="material-symbols-outlined" style="font-size:13px;">check</span>
							</span>
						{/if}
					</button>
				{/each}
			</div>
			{#if assets.length === 0}
				<div class="empty-assets">
					No saved assets yet. Upload images in Business Profile → Assets or generate a Photoshoot.
				</div>
			{/if}
			<div class="modal-footer">
				<button type="button" class="btn-pill btn-ghost" onclick={() => (setupStep = 1)}>Back</button>
				<button type="button" class="btn-pill btn-primary" onclick={saveSetup}>Confirm</button>
			</div>
		{/if}
	</div>
</dialog>

<style>
	.page-head {
		text-align: center;
		padding: 14px 0 20px;
	}
	.page-sub {
		color: var(--pomelli-on-surface-variant);
		margin: 4px 0 0;
		font-size: 13.5px;
	}
	.bb-shell {
		max-width: 960px;
		margin: 0 auto;
	}
	.bb-topbar {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 12px 18px;
		background: #1b1c1d;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-bottom: none;
		border-radius: 18px 18px 0 0;
	}
	.topbar-actions {
		display: flex;
		align-items: center;
		gap: 14px;
	}
	.brand-book-canvas {
		background: #fff;
		color: #111;
		border-radius: 0 0 18px 18px;
		overflow: hidden;
		max-height: 62vh;
		overflow-y: auto;
		border: 1px solid rgba(255, 255, 255, 0.12);
	}
	.bb-cover {
		position: relative;
		min-height: 360px;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 10px;
		padding: 36px;
		text-align: center;
	}
	.bb-cover h2 {
		margin: 0;
		font-size: clamp(34px, 5vw, 56px);
	}
	.bb-cover-kicker {
		letter-spacing: 0.32em;
		font-size: 14px;
		font-weight: 500;
		opacity: 0.9;
	}
	.bb-made-by {
		position: absolute;
		top: 18px;
		right: 20px;
		font-size: 12px;
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.bb-made-by.light {
		color: #333;
	}
	.bb-made-by span {
		background: var(--pomelli-primary);
		color: #181c04;
		padding: 5px 12px;
		border-radius: 999px;
		font-weight: 600;
	}
	.bb-sec {
		padding: 48px 42px;
	}
	.bb-sec-alt {
		background: #f3f3f0;
	}
	.bb-sec-num {
		font-size: 14px;
		font-weight: 600;
		color: #111;
		margin-bottom: 22px;
	}
	.bb-two {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
		gap: 28px;
		align-items: start;
	}
	.bb-body-copy {
		font-size: 14px;
		color: #333;
		line-height: 1.6;
		margin: 0;
	}
	.bb-quote {
		margin: 0;
		font-size: 28px;
		line-height: 1.2;
		color: #111;
	}
	.bb-dot-row {
		display: flex;
		gap: 14px;
		margin-top: 26px;
		flex-wrap: wrap;
	}
	.bb-swatch-dot {
		width: 52px;
		height: 52px;
		border-radius: 50%;
		border: 1px solid rgba(0, 0, 0, 0.12);
	}
	.bb-logo-box {
		display: grid;
		place-items: center;
		padding: 32px;
		background: #fff;
		border-radius: 16px;
	}
	.bb-logo-img {
		max-height: 96px;
		max-width: 220px;
		object-fit: contain;
	}
	.bb-logo-wordmark {
		font-style: italic;
		font-size: 44px;
	}
	.bb-subhead {
		margin: 0 0 10px;
		font-size: 16px;
		color: #111;
	}
	.bb-clear-box {
		display: inline-flex;
		padding: 20px;
		border: 1px dashed #666;
		background: #fff;
		margin-bottom: 10px;
		font-weight: 600;
		color: #111;
	}
	.bb-rule-copy {
		font-size: 13px;
		color: #444;
		margin: 6px 0;
	}
	.bb-rule-note {
		font-size: 12.5px;
		color: #555;
		margin: 0;
	}
	.bb-type-col {
		border-top: 2px solid #111;
		padding-top: 16px;
	}
	.bb-type-role {
		font-size: 12px;
		text-transform: uppercase;
		letter-spacing: 0.1em;
		color: #666;
	}
	.bb-type-aa {
		font-size: 48px;
		color: #111;
		margin: 8px 0;
	}
	.bb-type-name {
		font-weight: 600;
		color: #111;
	}
	.bb-type-alpha {
		font-size: 13px;
		color: #555;
		margin-top: 6px;
	}
	.bb-palette-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
		gap: 14px;
	}
	.bb-color-card {
		background: #fff;
		border-radius: 14px;
		overflow: hidden;
		border: 1px solid rgba(0, 0, 0, 0.08);
	}
	.bb-color-fill {
		height: 108px;
	}
	.bb-color-meta {
		padding: 12px;
		font-size: 11.5px;
		color: #222;
	}
	.bb-color-name {
		font-weight: 700;
		font-size: 13.5px;
		margin-bottom: 6px;
	}
	.bb-voice-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
		gap: 20px;
	}
	.bb-voice-head {
		margin: 0 0 8px;
		color: #111;
	}
	.bb-voice-item {
		font-size: 13.5px;
		color: #444;
		margin-bottom: 4px;
	}
	.bb-bottom {
		display: flex;
		justify-content: center;
		gap: 12px;
		flex-wrap: wrap;
		margin-top: 20px;
	}
	.cover-dialog {
		background: #232527;
	}
	.modal-body {
		padding: 24px 26px 22px;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
	.modal-head {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 14px;
	}
	.modal-eyebrow {
		display: block;
		font-size: 12px;
		color: var(--pomelli-on-surface-variant);
		margin-bottom: 10px;
	}
	.modal-title {
		margin: 0;
		font-size: 23px;
		font-weight: 500;
		color: #f3f3ee;
		line-height: 1.25;
	}
	.modal-sub {
		margin: 6px 0 0;
		font-size: 13px;
		color: var(--pomelli-on-surface-variant);
		line-height: 1.45;
	}
	.modal-close {
		width: 34px;
		height: 34px;
		border-radius: 50%;
		border: none;
		background: #3b3d3f;
		color: #e3e3e3;
		display: grid;
		place-items: center;
		cursor: pointer;
		flex-shrink: 0;
	}
	.modal-close:hover {
		background: #4b4e50;
	}
	.sr-only-file {
		position: absolute;
		width: 1px;
		height: 1px;
		opacity: 0;
		pointer-events: none;
	}
	.cover-action-grid {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 12px;
	}
	.cover-action-tile {
		height: 112px;
		border-radius: 14px;
		border: 1px solid rgba(197, 209, 140, 0.14);
		background: #434733;
		color: #dfe6b8;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 8px;
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
		transition: background-color 0.15s ease, border-color 0.15s ease;
	}
	.cover-action-tile:hover {
		background: #4f543b;
		border-color: rgba(197, 209, 140, 0.36);
	}
	.cover-preset-grid {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 12px;
	}
	.cover-preset {
		position: relative;
		height: 118px;
		border-radius: 14px;
		border: 2px solid rgba(255, 255, 255, 0.08);
		background-size: cover;
		background-position: center;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 3px;
		padding: 12px;
		cursor: pointer;
		overflow: hidden;
		transition: border-color 0.15s ease, transform 0.12s ease;
	}
	.cover-preset:hover {
		transform: translateY(-1px);
	}
	.cover-preset.selected {
		border-color: var(--pomelli-primary);
		box-shadow: 0 0 0 1px rgba(197, 209, 140, 0.35);
	}
	.preset-brand {
		font-size: 16px;
		font-weight: 700;
		letter-spacing: -0.01em;
		text-align: center;
		line-height: 1.15;
	}
	.preset-kicker {
		font-size: 8.5px;
		letter-spacing: 0.24em;
		opacity: 0.85;
	}
	.preset-check {
		position: absolute;
		top: 8px;
		right: 8px;
		width: 22px;
		height: 22px;
		border-radius: 50%;
		background: var(--pomelli-primary);
		color: #181c04;
		display: grid;
		place-items: center;
	}
	.preset-check.small {
		top: 6px;
		right: 6px;
		width: 19px;
		height: 19px;
	}
	.preset-sparkle {
		position: absolute;
		bottom: 8px;
		right: 10px;
		font-size: 20px;
		color: rgba(255, 255, 255, 0.92);
	}
	.cover-extra-row {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 10px;
	}
	.link-toggle {
		background: none;
		border: none;
		padding: 0;
		color: var(--pomelli-muted);
		font-size: 12px;
		cursor: pointer;
		text-decoration: underline;
		text-underline-offset: 3px;
	}
	.link-toggle:hover {
		color: var(--pomelli-primary);
	}
	.modal-footer {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 10px;
		margin-top: 4px;
	}
	.modal-footer-right {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.btn-text-cancel {
		background: none;
		border: none;
		color: var(--pomelli-primary);
		font-size: 13.5px;
		font-weight: 600;
		padding: 8px 12px;
		cursor: pointer;
	}
	.step-btn {
		height: 40px;
		padding: 0 16px;
	}
	.asset-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
		gap: 10px;
	}
	.asset-tile {
		position: relative;
		border: 2px solid transparent;
		border-radius: 12px;
		padding: 0;
		overflow: hidden;
		cursor: pointer;
		background: #111;
	}
	.asset-tile.selected {
		border-color: var(--pomelli-primary);
	}
	.asset-tile img {
		width: 100%;
		height: 92px;
		object-fit: cover;
		display: block;
	}
	.empty-assets {
		text-align: center;
		padding: 28px 16px;
		border-radius: 14px;
		background: #1a1c1e;
		color: var(--pomelli-muted);
		font-size: 13px;
	}
</style>
