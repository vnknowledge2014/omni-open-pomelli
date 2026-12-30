<script lang="ts">
	import { goto } from '$app/navigation';
	import { appState, attachDialogLightDismiss } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import { t } from '$lib/i18n/index.svelte';
	import { EDITORIAL_DEFAULTS, PHOTOSHOOT_LANDING_QUAD } from '$lib/shared/showcase-media';
	import type { AssetItem } from '$lib/shared/types';

	let assets = $state<AssetItem[]>([]);
	let urlDialog = $state<HTMLDialogElement | null>(null);
	let importUrl = $state('');
	let fileInput = $state<HTMLInputElement | null>(null);

	const mosaicImages = [
		'/images/photoshoot/cozy-winter.png',
		'/images/photoshoot/on-ice.png',
		'/images/photoshoot/ingredient.png',
		PHOTOSHOOT_LANDING_QUAD[1].image,
		'/images/photoshoot/plastique-pop.png',
		'/images/photoshoot/contextual.png',
		EDITORIAL_DEFAULTS[0],
		PHOTOSHOOT_LANDING_QUAD[0].image,
		EDITORIAL_DEFAULTS[3]
	];

	async function load() {
		if (!appState.activeBusiness) return;
		assets = await pomelliGap.listAssets(appState.activeBusiness.id);
	}

	$effect(() => {
		if (appState.activeBusiness) load();
		return attachDialogLightDismiss(urlDialog);
	});

	async function onFileSelected(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const files = input.files;
		if (!files?.length || !appState.activeBusiness) return;
		for (const file of Array.from(files)) {
			const dataUrl = await new Promise<string>((resolve, reject) => {
				const reader = new FileReader();
				reader.onload = () => resolve(typeof reader.result === 'string' ? reader.result : '');
				reader.onerror = () => reject(new Error('file read error'));
				reader.readAsDataURL(file);
			});
			await pomelliGap.createAsset(appState.activeBusiness.id, {
				kind: file.type.startsWith('video') ? 'video' : 'image',
				title: file.name,
				mimeType: file.type || 'image/png',
				urlOrData: dataUrl,
				source: 'upload'
			});
		}
		input.value = '';
		await load();
		appState.toast(`Uploaded ${files.length} asset(s)`);
	}

	async function addUrl() {
		if (!importUrl.trim() || !appState.activeBusiness) return;
		await pomelliGap.createAsset(appState.activeBusiness.id, {
			title: importUrl.split('/').pop() || 'Imported image',
			urlOrData: importUrl.trim(),
			source: 'url'
		});
		importUrl = '';
		urlDialog?.close();
		await load();
		appState.toast('Added image from URL');
	}

	async function del(id: string) {
		await pomelliGap.deleteAsset(id);
		assets = assets.filter((a) => a.id !== id);
	}
</script>

<div class="page-head" data-tour="assets-header">
	<h1 class="pomelli-heading" style="font-size:34px;">{t('nav.bdna')} — {t('page.assets.title')}</h1>
	<p class="page-sub">{t('page.assets.sub')}</p>
</div>

<h2 class="section-heading">Images</h2>

<div class="promo-banner">
	<div class="mosaic-viewport" aria-hidden="true">
		<div class="mosaic">
			{#each mosaicImages as src, idx (src + idx)}
				<div class="mosaic-cell">
					<img {src} alt="" loading="lazy" />
				</div>
			{/each}
		</div>
	</div>
	<div class="banner-copy">
		<div class="banner-title">Endless creatives, ready in minutes</div>
		<p class="banner-desc">
			Skip the cost and complexity of traditional photoshoots and generate compelling, on-brand images that drive your sales.
		</p>
		<button type="button" class="btn-pill btn-primary" onclick={() => goto('/photoshoot')}>
			<span class="material-symbols-outlined" style="font-size:17px;">add_photo_alternate</span>
			Try Photoshoot
		</button>
	</div>
</div>

<input bind:this={fileInput} type="file" multiple accept="image/*,video/*" style="display:none;" onchange={onFileSelected} />

<div class="assets-grid">
	<button type="button" class="olive-tile" onclick={() => fileInput?.click()}>
		<span class="material-symbols-outlined" style="font-size:28px;">upload</span>
		<span>Upload images</span>
	</button>
	<button type="button" class="olive-tile" onclick={() => urlDialog?.showModal()}>
		<span class="material-symbols-outlined" style="font-size:28px;">link</span>
		<span>Add from URL</span>
	</button>
	<button type="button" class="olive-tile" onclick={() => goto('/photoshoot')}>
		<span class="material-symbols-outlined" style="font-size:28px;">auto_awesome</span>
		<span>Create in Photoshoot</span>
	</button>

	{#each assets as asset (asset.id)}
		<div class="asset-tile">
			{#if asset.kind === 'video'}
				<video src={asset.urlOrData} muted playsinline style="width:100%;height:100%;object-fit:cover;"></video>
			{:else}
				<img src={asset.urlOrData} alt={asset.title} loading="lazy" />
			{/if}
			<div class="asset-overlay">
				<span class="asset-name">{asset.title}</span>
				<div class="asset-actions">
					<a href={asset.urlOrData} download={asset.title} class="btn-icon asset-btn" aria-label="Download {asset.title}">
						<span class="material-symbols-outlined" style="font-size:16px;">download</span>
					</a>
					<button type="button" class="btn-icon asset-btn danger" aria-label="Delete {asset.title}" onclick={() => del(asset.id)}>
						<span class="material-symbols-outlined" style="font-size:16px;">delete</span>
					</button>
				</div>
			</div>
		</div>
	{/each}
</div>

<dialog bind:this={urlDialog} class="pomelli-dialog narrow" closedby="any">
	<div class="dialog-pad">
		<h2 class="pomelli-heading" style="font-size:22px;">Add Image from URL</h2>
		<input class="pomelli-input" placeholder="https://..." bind:value={importUrl} />
		<div class="dialog-actions">
			<button type="button" class="btn-pill btn-ghost" onclick={() => urlDialog?.close()}>Cancel</button>
			<button type="button" class="btn-pill btn-primary" onclick={addUrl}>Add</button>
		</div>
	</div>
</dialog>

<style>
	.page-head {
		text-align: center;
		padding: 18px 0 20px;
	}
	.section-heading {
		font-size: 17px;
		font-weight: 500;
		margin: 0 0 12px;
	}
	.promo-banner {
		display: flex;
		align-items: stretch;
		background: #474d3b;
		border-radius: 20px;
		overflow: hidden;
		margin-bottom: 20px;
		border: 1px solid rgba(197, 209, 140, 0.2);
		min-height: 176px;
	}
	.mosaic-viewport {
		width: 248px;
		overflow: hidden;
		flex-shrink: 0;
		background: #23261d;
		position: relative;
	}
	.mosaic {
		position: absolute;
		inset: -24px -18px;
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 6px;
		transform: rotate(-11deg) scale(1.08);
	}
	.mosaic-cell {
		border-radius: 10px;
		overflow: hidden;
		box-shadow: 0 4px 12px rgba(0, 0, 0, 0.28);
		background: #1b1d1a;
	}
	.mosaic-cell img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	@media (max-width: 720px) {
		.mosaic-viewport {
			display: none;
		}
	}
	.banner-copy {
		flex: 1;
		padding: 24px 28px;
		display: flex;
		flex-direction: column;
		justify-content: center;
		align-items: flex-start;
	}
	.banner-title {
		font-size: 20px;
		font-weight: 500;
		color: #f3f5ea;
	}
	.banner-desc {
		margin: 6px 0 16px;
		color: #dfe3ce;
		font-size: 13.5px;
		max-width: 560px;
	}
	.assets-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
		gap: 14px;
	}
	.olive-tile {
		aspect-ratio: 1 / 1;
		border-radius: 18px;
		border: 1px solid rgba(197, 209, 140, 0.2);
		background: var(--pomelli-olive-tile);
		color: #e6edb9;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 10px;
		font-weight: 500;
		cursor: pointer;
		transition: background-color 0.16s ease, transform 0.15s ease;
	}
	.olive-tile:hover {
		background: var(--pomelli-olive-tile-hover);
		transform: translateY(-2px);
	}
	.asset-tile {
		position: relative;
		aspect-ratio: 1 / 1;
		border-radius: 18px;
		overflow: hidden;
		background: #1e1f21;
		border: 1px solid rgba(255, 255, 255, 0.08);
	}
	.asset-tile img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.asset-overlay {
		position: absolute;
		inset: auto 0 0 0;
		padding: 10px 10px 8px;
		background: linear-gradient(transparent, rgba(0, 0, 0, 0.85));
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
		opacity: 0;
		transition: opacity 0.16s ease;
	}
	.asset-tile:hover .asset-overlay,
	.asset-tile:focus-within .asset-overlay {
		opacity: 1;
	}
	.asset-name {
		font-size: 11.5px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: #f3f3ee;
	}
	.asset-actions {
		display: flex;
		gap: 4px;
	}
	.asset-btn {
		width: 28px;
		height: 28px;
		color: #fff;
	}
	.asset-btn.danger {
		color: #ff9b9b;
	}
	.dialog-pad {
		padding: 24px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.dialog-actions {
		display: flex;
		justify-content: flex-end;
		gap: 10px;
	}
</style>
