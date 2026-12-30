<script lang="ts">
	import { appState, attachDialogLightDismiss } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import { t } from '$lib/i18n/index.svelte';
	import type { CatalogItem } from '$lib/shared/types';

	let items = $state<CatalogItem[]>([]);
	let urlDialog = $state<HTMLDialogElement | null>(null);
	let scratchDialog = $state<HTMLDialogElement | null>(null);
	let editDialog = $state<HTMLDialogElement | null>(null);
	let importUrl = $state('');
	let importing = $state(false);
	let savingEdit = $state(false);

	let formTitle = $state('');
	let formDesc = $state('');
	let formPrice = $state('');
	let formCategory = $state('Product');
	let formImage = $state('');
	let formIsService = $state(false);

	let editingItem = $state<CatalogItem | null>(null);
	let editImagesText = $state('');

	async function load() {
		if (!appState.activeBusiness) return;
		items = await pomelliGap.listCatalog(appState.activeBusiness.id);
	}

	$effect(() => {
		if (appState.activeBusiness) load();
		const c1 = attachDialogLightDismiss(urlDialog);
		const c2 = attachDialogLightDismiss(scratchDialog);
		const c3 = attachDialogLightDismiss(editDialog);
		return () => {
			c1();
			c2();
			c3();
		};
	});

	async function addFromUrl() {
		if (!importUrl.trim() || !appState.activeBusiness) return;
		importing = true;
		try {
			const item = await pomelliGap.importCatalogFromUrl(appState.activeBusiness.id, importUrl.trim());
			importUrl = '';
			urlDialog?.close();
			await load();
			appState.toast(`Imported "${item.title}"`);
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'Failed to import URL');
		} finally {
			importing = false;
		}
	}

	async function addFromScratch() {
		if (!formTitle.trim() || !appState.activeBusiness) return;
		await pomelliGap.createCatalogItem(appState.activeBusiness.id, {
			title: formTitle.trim(),
			description: formDesc.trim(),
			price: formPrice.trim(),
			category: formCategory.trim() || 'Product',
			isService: formIsService,
			images: formImage.trim() ? [formImage.trim()] : []
		});
		formTitle = '';
		formDesc = '';
		formPrice = '';
		formCategory = 'Product';
		formImage = '';
		formIsService = false;
		scratchDialog?.close();
		await load();
		appState.toast('Added to catalog');
	}

	function openEdit(item: CatalogItem) {
		editingItem = structuredClone($state.snapshot(item));
		editImagesText = item.images.join('\n');
		editDialog?.showModal();
	}

	async function saveEdit() {
		if (!editingItem || !editingItem.title.trim()) return;
		savingEdit = true;
		try {
			const images = editImagesText
				.split('\n')
				.map((s) => s.trim())
				.filter(Boolean);
			const item = await pomelliGap.updateCatalogItem(editingItem.id, {
				title: editingItem.title.trim(),
				description: editingItem.description.trim(),
				price: editingItem.price.trim(),
				category: editingItem.category.trim() || 'Product',
				productUrl: editingItem.productUrl.trim(),
				isService: editingItem.isService,
				images
			});
			items = items.map((x) => (x.id === item.id ? item : x));
			editDialog?.close();
			appState.toast(`Updated "${item.title}"`);
		} finally {
			savingEdit = false;
		}
	}

	async function removeItem(id: string) {
		await pomelliGap.deleteCatalogItem(id);
		items = items.filter((i) => i.id !== id);
		if (editingItem?.id === id) editDialog?.close();
		appState.toast('Removed from catalog');
	}
</script>

<div class="page-head" data-tour="catalog-header">
	<h1 class="pomelli-heading" style="font-size:34px;">{t('nav.bdna')} — {t('page.catalog.title')}</h1>
	<p class="page-sub">
		{t('page.catalog.sub')}
	</p>
</div>

<div class="catalog-grid">
	<button type="button" class="olive-action-card" onclick={() => urlDialog?.showModal()}>
		<span class="material-symbols-outlined" style="font-size:28px;">link</span>
		<span>Add from Url</span>
	</button>
	<button type="button" class="olive-action-card" onclick={() => scratchDialog?.showModal()}>
		<span class="material-symbols-outlined" style="font-size:28px;">add</span>
		<span>Add from scratch</span>
	</button>

	{#each items as item (item.id)}
		<article class="product-card">
			<button type="button" class="prod-img-btn" onclick={() => openEdit(item)} aria-label="Edit {item.title}">
				{#if item.images[0]}
					<img src={item.images[0]} alt={item.title} loading="lazy" />
				{:else}
					<div class="prod-ph">
						<span class="material-symbols-outlined" style="font-size:40px; color:var(--pomelli-primary);">
							{item.isService ? 'home_repair_service' : 'shopping_bag'}
						</span>
					</div>
				{/if}
				{#if item.images.length > 0}
					<div class="thumb-strip">
						{#each item.images.slice(0, 3) as im (im)}
							<img src={im} alt="" />
						{/each}
						<span class="img-count">
							<span class="material-symbols-outlined" style="font-size:13px;">image</span>
							{item.images.length}
						</span>
					</div>
				{/if}
			</button>

			<div class="card-floating-actions">
				<button type="button" class="act-btn" aria-label="Edit {item.title}" onclick={() => openEdit(item)}>
					<span class="material-symbols-outlined" style="font-size:15px;">edit</span>
				</button>
				<button type="button" class="act-btn del" aria-label="Remove {item.title}" onclick={() => removeItem(item.id)}>
					<span class="material-symbols-outlined" style="font-size:15px;">delete</span>
				</button>
			</div>

			<div class="prod-foot">
				<button type="button" class="prod-title-btn" onclick={() => openEdit(item)}>
					<strong>{item.title}</strong>
				</button>
				<div class="prod-meta">
					{#if item.isService}
						<span class="chip" style="font-size:10.5px; padding:2px 8px;">Service</span>
					{/if}
					{#if item.price}
						<span class="chip chip-lime" style="font-size:11px; padding:2px 8px;">{item.price}</span>
					{/if}
				</div>
			</div>
		</article>
	{/each}
</div>

<dialog bind:this={urlDialog} class="pomelli-dialog narrow" closedby="any">
	<div class="dlg-body">
		<h2 class="pomelli-heading" style="font-size:22px;">Add Product from URL</h2>
		<input class="pomelli-input" placeholder="https://example.com/products/matcha-set" bind:value={importUrl} />
		<div class="dlg-actions">
			<button type="button" class="btn-pill btn-ghost" onclick={() => urlDialog?.close()}>Cancel</button>
			<button type="button" class="btn-pill btn-primary" onclick={addFromUrl} disabled={importing}>
				{#if importing}<span class="spinner"></span>{/if}
				Import
			</button>
		</div>
	</div>
</dialog>

<dialog bind:this={scratchDialog} class="pomelli-dialog narrow" closedby="any">
	<div class="dlg-body">
		<h2 class="pomelli-heading" style="font-size:22px;">Add Product or Service</h2>
		<input class="pomelli-input" placeholder="Title" bind:value={formTitle} />
		<textarea class="pomelli-textarea" rows="2" placeholder="Short description" bind:value={formDesc}></textarea>
		<div class="dlg-row-2">
			<input class="pomelli-input" placeholder="Price (e.g. $24)" bind:value={formPrice} />
			<input class="pomelli-input" placeholder="Category" bind:value={formCategory} />
		</div>
		<input class="pomelli-input" placeholder="Image URL (optional)" bind:value={formImage} />
		<label class="gm3-switch">
			<input type="checkbox" role="switch" bind:checked={formIsService} />
			<span class="gm3-switch-track"><span class="gm3-switch-thumb"></span></span>
			<span>This is a service offering</span>
		</label>
		<div class="dlg-actions">
			<button type="button" class="btn-pill btn-ghost" onclick={() => scratchDialog?.close()}>Cancel</button>
			<button type="button" class="btn-pill btn-primary" onclick={addFromScratch}>Add</button>
		</div>
	</div>
</dialog>

<dialog bind:this={editDialog} class="pomelli-dialog" closedby="any">
	{#if editingItem}
		<div class="dlg-body">
			<div class="dlg-head">
				<h2 class="pomelli-heading" style="font-size:24px;">Edit Catalog Item</h2>
				<button type="button" class="btn-icon" aria-label="Close" onclick={() => editDialog?.close()}>
					<span class="material-symbols-outlined">close</span>
				</button>
			</div>
			<label class="field-lbl">
				<span>Title</span>
				<input class="pomelli-input" bind:value={editingItem.title} />
			</label>
			<label class="field-lbl">
				<span>Description</span>
				<textarea class="pomelli-textarea" rows="3" bind:value={editingItem.description}></textarea>
			</label>
			<div class="dlg-row-2">
				<label class="field-lbl">
					<span>Price</span>
					<input class="pomelli-input" placeholder="$42" bind:value={editingItem.price} />
				</label>
				<label class="field-lbl">
					<span>Category</span>
					<input class="pomelli-input" placeholder="Product" bind:value={editingItem.category} />
				</label>
			</div>
			<label class="field-lbl">
				<span>Product URL</span>
				<input class="pomelli-input" placeholder="https://..." bind:value={editingItem.productUrl} />
			</label>
			<label class="field-lbl">
				<span>Image URLs (one per line)</span>
				<textarea class="pomelli-textarea" rows="3" bind:value={editImagesText}></textarea>
			</label>
			<label class="gm3-switch">
				<input type="checkbox" role="switch" bind:checked={editingItem.isService} />
				<span class="gm3-switch-track"><span class="gm3-switch-thumb"></span></span>
				<span>This is a service offering</span>
			</label>
			<div class="dlg-actions between">
				<button type="button" class="btn-pill btn-ghost" style="color:#ff9b9b;" onclick={() => editingItem && removeItem(editingItem.id)}>
					<span class="material-symbols-outlined" style="font-size:16px;">delete</span>
					Delete
				</button>
				<div class="dlg-actions">
					<button type="button" class="btn-pill btn-ghost" onclick={() => editDialog?.close()}>Cancel</button>
					<button type="button" class="btn-pill btn-primary" onclick={saveEdit} disabled={savingEdit}>
						{#if savingEdit}<span class="spinner"></span>{/if}
						Save Changes
					</button>
				</div>
			</div>
		</div>
	{/if}
</dialog>

<style>
	.page-head {
		text-align: center;
		padding: 18px 0 28px;
	}
	.page-sub {
		color: var(--pomelli-on-surface-variant);
		margin: 6px 0 0;
	}
	.catalog-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(264px, 1fr));
		gap: 16px;
	}
	.olive-action-card {
		min-height: 294px;
		border-radius: 22px;
		border: 1px solid rgba(197, 209, 140, 0.2);
		background: var(--pomelli-olive-tile);
		color: #e4ebb8;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 10px;
		font-size: 16px;
		font-weight: 500;
		cursor: pointer;
		transition: background-color 0.15s ease, transform 0.15s ease;
	}
	.olive-action-card:hover {
		background: var(--pomelli-olive-tile-hover);
		transform: translateY(-2px);
	}
	.product-card {
		position: relative;
		background: #232426;
		border-radius: 22px;
		overflow: hidden;
		border: 1px solid rgba(255, 255, 255, 0.08);
		display: flex;
		flex-direction: column;
		transition: border-color 0.15s ease, transform 0.15s ease;
	}
	.product-card:hover {
		border-color: rgba(197, 209, 140, 0.42);
		transform: translateY(-2px);
	}
	.prod-img-btn {
		position: relative;
		height: 244px;
		width: 100%;
		padding: 0;
		border: none;
		background: #f8f8f6;
		overflow: hidden;
		cursor: pointer;
		display: block;
	}
	.prod-img-btn > img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.prod-ph {
		width: 100%;
		height: 100%;
		background: #1c1d1f;
		display: grid;
		place-items: center;
	}
	.card-floating-actions {
		position: absolute;
		top: 10px;
		right: 10px;
		display: flex;
		gap: 6px;
		z-index: 2;
	}
	.act-btn {
		width: 30px;
		height: 30px;
		border-radius: 50%;
		border: 1px solid rgba(255, 255, 255, 0.14);
		background: rgba(19, 19, 20, 0.78);
		color: #f3f3ee;
		display: grid;
		place-items: center;
		cursor: pointer;
		backdrop-filter: blur(6px);
	}
	.act-btn.del {
		color: #ff9f9f;
	}
	.thumb-strip {
		position: absolute;
		left: 10px;
		bottom: 10px;
		display: flex;
		gap: 6px;
		align-items: center;
	}
	.thumb-strip img {
		width: 38px;
		height: 38px;
		border-radius: 8px;
		object-fit: cover;
		border: 2px solid #fff;
		box-shadow: 0 2px 8px rgba(0, 0, 0, 0.25);
	}
	.img-count {
		display: inline-flex;
		align-items: center;
		gap: 3px;
		padding: 6px 9px;
		border-radius: 8px;
		background: rgba(235, 238, 224, 0.94);
		color: #181c04;
		font-size: 11.5px;
		font-weight: 700;
	}
	.prod-foot {
		padding: 13px 16px;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}
	.prod-title-btn {
		background: none;
		border: none;
		padding: 0;
		text-align: left;
		cursor: pointer;
		font-size: 13.5px;
		color: #f3f3ee;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.prod-meta {
		display: flex;
		gap: 6px;
		align-items: center;
		flex-shrink: 0;
	}
	.dlg-body {
		padding: 24px 26px;
		display: flex;
		flex-direction: column;
		gap: 13px;
		overflow-y: auto;
	}
	.dlg-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
	}
	.dlg-row-2 {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 10px;
	}
	.dlg-actions {
		display: flex;
		justify-content: flex-end;
		gap: 10px;
	}
	.dlg-actions.between {
		justify-content: space-between;
		align-items: center;
		margin-top: 6px;
	}
	.field-lbl {
		display: flex;
		flex-direction: column;
		gap: 5px;
		font-size: 12.5px;
		color: var(--pomelli-on-surface-variant);
	}
</style>
