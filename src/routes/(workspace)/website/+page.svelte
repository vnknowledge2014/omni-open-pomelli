<script lang="ts">
	import { goto } from '$app/navigation';
	import { appState } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import { t } from '$lib/i18n/index.svelte';
	import type { WebsiteVersionRecord } from '$lib/shared/types';

	let versions = $state<WebsiteVersionRecord[]>([]);
	let activeIdx = $state(0);
	let generating = $state(false);
	let editDrawerOpen = $state(false);
	let editPrompt = $state('');
	let seoScore = $state<number | null>(null);

	const activeVersion = $derived(versions[activeIdx] ?? null);
	const sanitizedHtml = $derived(
		activeVersion?.htmlContent
			.replace(/<script\b[^>]*>[\s\S]*?<\/script\s*>/gi, '')
			.replace(/<script\b[^>]*\/>/gi, '') ?? ''
	);

	function formatShortDate(iso: string): string {
		const dt = new Date(iso);
		if (Number.isNaN(dt.getTime())) return iso.slice(5, 10);
		return dt.toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
	}

	async function load() {
		if (!appState.activeBusiness) return;
		const d = await pomelliGap.listWebsites({ businessId: appState.activeBusiness.id });
		versions = d.versions ?? [];
		seoScore = typeof d.seoScore === 'number' ? d.seoScore : null;
		if (versions.length === 0) {
			await generateVersion('Initial V1 generated from Business Profile');
		}
	}

	$effect(() => {
		if (appState.activeBusiness) load();
	});

	async function generateVersion(promptText?: string) {
		if (!appState.activeBusiness) return;
		generating = true;
		try {
			const data = await pomelliGap.generateWebsite(
				appState.activeBusiness.id,
				promptText ?? editPrompt
			);
			versions = [data.version, ...versions];
			if (typeof data.seoScore === 'number') seoScore = data.seoScore;
			activeIdx = 0;
			editPrompt = '';
			appState.toast(`Generated V${data.version.versionNumber} via ${data.modelUsed}`);
		} finally {
			generating = false;
		}
	}

	async function togglePublish() {
		if (!activeVersion) return;
		const version = await pomelliGap.setWebsitePublished(
			activeVersion.id,
			!activeVersion.published
		);
		versions = versions.map((v) => (v.id === version.id ? version : v));
		appState.toast(version.published ? 'Website published!' : 'Website set to unpublished');
	}

	async function deleteVersion() {
		if (!activeVersion) return;
		await pomelliGap.deleteWebsite(activeVersion.id);
		versions = versions.filter((v) => v.id !== activeVersion.id);
		activeIdx = 0;
		appState.toast('Deleted website version');
	}

	async function shareVersion() {
		if (!activeVersion) return;
		const shareUrl = `${window.location.origin}/website/${activeVersion.slug}?version=${activeVersion.versionNumber}`;
		try {
			await navigator.clipboard.writeText(shareUrl);
			appState.toast('Copied preview link to clipboard');
		} catch {
			appState.toast(shareUrl);
		}
	}
</script>

<div class="web-intro">
	{t('page.website.intro')}
</div>

<div class={['web-grid', editDrawerOpen && 'with-drawer']}>
	<div class="web-main">
		<div class="preview-shell">
			{#if !generating}
				<div class="web-bar" data-tour="website-bar">
					<span class={['chip', activeVersion?.published ? 'chip-success' : 'chip-danger']}>
						{activeVersion?.published ? 'Your website is published' : 'Your website is not published'}
					</span>
					<div class="web-bar-actions">
						{#if seoScore !== null}
							<a
								href="/growth"
								class={['chip', seoScore >= 75 ? 'chip-success' : 'chip-lime']}
								style="font-size:11.5px; padding:4px 10px;"
								title="Open Growth & SEO Studio"
							>
								<span class="material-symbols-outlined" style="font-size:13px;">travel_explore</span>
								SEO {seoScore}/100
							</a>
						{/if}
						<label class="gm3-switch">
							<span>Publish</span>
							<input
								type="checkbox"
								role="switch"
								checked={Boolean(activeVersion?.published)}
								onchange={togglePublish}
								disabled={!activeVersion}
							/>
							<span class="gm3-switch-track"><span class="gm3-switch-thumb"></span></span>
						</label>
						<button
							type="button"
							class="btn-icon"
							aria-label="Delete version"
							title="Delete version"
							onclick={deleteVersion}
							disabled={!activeVersion}
						>
							<span class="material-symbols-outlined" style="font-size:19px;">delete</span>
						</button>
						<button
							type="button"
							class="btn-icon"
							aria-label="Share preview link"
							title="Copy preview link"
							onclick={shareVersion}
							disabled={!activeVersion}
						>
							<span class="material-symbols-outlined" style="font-size:19px;">share</span>
						</button>
					</div>
				</div>
			{/if}

			<div class={['iframe-wrap', generating && 'generating']}>
				{#if generating}
					<div class="gen-stage">
						<svg
							width="46"
							height="46"
							viewBox="0 0 48 48"
							fill="none"
							aria-hidden="true"
							class="gen-icon"
						>
							<rect x="6" y="9" width="36" height="30" rx="5" stroke="currentColor" stroke-width="2.4" />
							<line x1="6" y1="18" x2="42" y2="18" stroke="currentColor" stroke-width="2.2" />
							<path
								d="M24 22.5L25.8 27.2L30.5 29L25.8 30.8L24 35.5L22.2 30.8L17.5 29L22.2 27.2L24 22.5Z"
								fill="currentColor"
							/>
						</svg>
						<h2 class="gen-title">Generating your Website ...</h2>
						<p class="gen-sub">This may take a few minutes.</p>
						<span class="gen-model">Building with {appState.activeChatLabel}</span>
					</div>
				{:else if activeVersion}
					<iframe
						title="Website Preview V{activeVersion.versionNumber}"
						sandbox="allow-same-origin"
						srcdoc={sanitizedHtml}
						class="preview-frame"
					></iframe>
				{:else}
					<div class="gen-stage empty">
						<span class="material-symbols-outlined" style="font-size:36px; color:var(--pomelli-primary);">web</span>
						<h2 class="gen-title" style="font-size:22px;">No website versions yet</h2>
						<button type="button" class="btn-pill btn-primary" onclick={() => generateVersion('Initial V1 generated from Business Profile')}>
							Generate V1
						</button>
					</div>
				{/if}
			</div>
		</div>

		<div class="version-strip">
			<div class="ver-list">
				<button
					type="button"
					class="ver-slot"
					onclick={() => generateVersion('Fresh layout regeneration')}
					disabled={generating}
				>
					<span class="ver-thumb regen">
						<span class="material-symbols-outlined" style="font-size:22px;">add</span>
					</span>
					<span class="ver-caption">Regenerate</span>
				</button>

				{#if generating}
					<div class="ver-slot">
						<span class="ver-thumb gen-thumb active">
							<span class="ver-spinner"></span>
						</span>
						<span class="ver-caption">
							<strong>V{versions.length + 1}</strong>
							<span>Now</span>
						</span>
					</div>
				{/if}

				{#each versions as v, idx (v.id)}
					<button
						type="button"
						class="ver-slot"
						onclick={() => (activeIdx = idx)}
						aria-pressed={!generating && idx === activeIdx}
					>
						<span class={['ver-thumb', !generating && idx === activeIdx && 'active']}>
							<span class="mini-browser-bar" aria-hidden="true">
								<i></i><i></i><i></i>
							</span>
							<span class="mini-browser-body" aria-hidden="true">
								<span class="mini-line wide"></span>
								<span class="mini-line short"></span>
								<span class="mini-blocks"><span></span><span></span></span>
							</span>
						</span>
						<span class="ver-caption">
							<strong>V{v.versionNumber}</strong>
							<span>{formatShortDate(v.createdAt)}</span>
						</span>
					</button>
				{/each}
			</div>

			<div class="ver-actions">
				{#if activeVersion && !generating}
					<a
						href="/website/{activeVersion.slug}?version={activeVersion.versionNumber}"
						target="_blank"
						rel="noreferrer"
						class="btn-pill btn-olive"
					>
						Preview in New Tab
					</a>
				{/if}
				<button
					type="button"
					class="btn-pill btn-primary"
					onclick={() => (editDrawerOpen = !editDrawerOpen)}
					disabled={generating}
				>
					Edit
				</button>
			</div>
		</div>
	</div>

	{#if editDrawerOpen}
		<aside class="edit-drawer" aria-label="Edit website prompt">
			<div class="drawer-head">
				<h2>Edit</h2>
				<button type="button" class="btn-icon" aria-label="Close edit drawer" onclick={() => (editDrawerOpen = false)}>
					<span class="material-symbols-outlined">close</span>
				</button>
			</div>
			<label for="web-edit-prompt" class="drawer-label">Your Prompt</label>
			<textarea
				id="web-edit-prompt"
				class="pomelli-textarea drawer-area"
				rows="6"
				placeholder="Please describe the specific changes you'd like to see. Submit all edits in a single prompt to generate a new version."
				bind:value={editPrompt}
			></textarea>
			<div class="drawer-cta-row">
				<button
					type="button"
					class="btn-pill btn-primary"
					onclick={() => generateVersion()}
					disabled={generating || !editPrompt.trim()}
				>
					Edit Website
				</button>
			</div>
			<hr class="drawer-divider" />
			<p class="drawer-hint">
				Want to change brand colors, fonts, or assets? Edit them on the Business Profile page.
			</p>
			<button type="button" class="btn-pill btn-olive drawer-full" onclick={() => goto('/bdna')}>
				<span class="material-symbols-outlined" style="font-size:17px;">edit</span>
				Edit Business Profile
			</button>
		</aside>
	{/if}
</div>

<style>
	.web-intro {
		text-align: center;
		padding: 10px 0 14px;
		font-size: 13px;
		color: var(--pomelli-on-surface-variant);
	}
	.web-grid {
		display: grid;
		grid-template-columns: 1fr;
		gap: 20px;
		max-width: 1040px;
		margin: 0 auto;
	}
	.web-grid.with-drawer {
		max-width: 1220px;
		grid-template-columns: 1fr 324px;
	}
	@media (max-width: 960px) {
		.web-grid.with-drawer {
			grid-template-columns: 1fr;
		}
	}
	.preview-shell {
		border-radius: 18px;
		overflow: hidden;
		border: 1px solid rgba(255, 255, 255, 0.09);
		background: #1b1c1d;
		box-shadow: 0 24px 56px rgba(0, 0, 0, 0.34);
	}
	.web-bar {
		display: flex;
		justify-content: space-between;
		align-items: center;
		background: #1f2122;
		border-bottom: 1px solid rgba(255, 255, 255, 0.08);
		padding: 10px 16px;
		gap: 12px;
		flex-wrap: wrap;
	}
	.web-bar-actions {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.iframe-wrap {
		height: 60vh;
		min-height: 440px;
		background: #fff;
	}
	.iframe-wrap.generating {
		background: #232619;
	}
	.preview-frame {
		width: 100%;
		height: 100%;
		border: none;
		background: #fff;
		display: block;
	}
	.gen-stage {
		height: 100%;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		text-align: center;
		padding: 36px;
		gap: 10px;
		background: radial-gradient(ellipse at 50% 45%, #5b6339 0%, #373c24 55%, #232619 100%);
		color: #f3f4ee;
	}
	.gen-stage.empty {
		background: #1e2022;
	}
	.gen-icon {
		color: #eef1de;
		margin-bottom: 4px;
		opacity: 0.95;
	}
	.gen-title {
		margin: 0;
		font-size: 26px;
		font-weight: 500;
		letter-spacing: -0.015em;
		color: #f6f7f0;
	}
	.gen-sub {
		margin: 0;
		font-size: 13.5px;
		color: rgba(240, 242, 228, 0.78);
	}
	.gen-model {
		margin-top: 8px;
		font-size: 11.5px;
		color: rgba(240, 242, 228, 0.56);
		background: rgba(0, 0, 0, 0.18);
		padding: 4px 12px;
		border-radius: 999px;
	}
	.version-strip {
		margin-top: 18px;
		display: flex;
		align-items: flex-end;
		justify-content: space-between;
		gap: 16px;
		flex-wrap: wrap;
	}
	.ver-list {
		display: flex;
		gap: 12px;
		align-items: flex-start;
		flex-wrap: wrap;
	}
	.ver-slot {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
		background: none;
		border: none;
		padding: 0;
		cursor: pointer;
		color: var(--pomelli-on-surface-variant);
	}
	.ver-slot:disabled {
		opacity: 0.55;
		cursor: not-allowed;
	}
	.ver-thumb {
		width: 114px;
		height: 70px;
		border-radius: 12px;
		border: 1.5px solid rgba(255, 255, 255, 0.1);
		background: #232527;
		display: flex;
		flex-direction: column;
		overflow: hidden;
		transition: border-color 0.15s ease, box-shadow 0.15s ease, transform 0.12s ease;
	}
	.ver-slot:hover:not(:disabled) .ver-thumb {
		border-color: rgba(197, 209, 140, 0.5);
		transform: translateY(-1px);
	}
	.ver-thumb.regen {
		background: #363928;
		border-color: rgba(197, 209, 140, 0.18);
		color: #dfe6b8;
		align-items: center;
		justify-content: center;
	}
	.ver-thumb.gen-thumb {
		background: radial-gradient(ellipse at 50% 45%, #5b6339 0%, #313520 70%, #232619 100%);
		align-items: center;
		justify-content: center;
	}
	.ver-thumb.active {
		border-color: var(--pomelli-primary);
		box-shadow: 0 0 18px -6px rgba(197, 209, 140, 0.55);
	}
	.ver-spinner {
		width: 22px;
		height: 22px;
		border: 2.2px solid rgba(197, 209, 140, 0.28);
		border-top-color: var(--pomelli-primary);
		border-radius: 50%;
		animation: pomelli-spin 0.85s linear infinite;
	}
	.mini-browser-bar {
		height: 14px;
		background: #1a1b1d;
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 0 7px;
		border-bottom: 1px solid rgba(255, 255, 255, 0.06);
	}
	.mini-browser-bar i {
		width: 4px;
		height: 4px;
		border-radius: 50%;
		background: rgba(255, 255, 255, 0.24);
	}
	.mini-browser-body {
		flex: 1;
		padding: 8px 9px;
		display: flex;
		flex-direction: column;
		gap: 5px;
		background: linear-gradient(180deg, #f3f3ee 0%, #e4e4dc 100%);
	}
	.mini-line {
		height: 5px;
		border-radius: 3px;
		background: rgba(24, 28, 4, 0.72);
	}
	.mini-line.wide {
		width: 68%;
	}
	.mini-line.short {
		width: 44%;
		background: rgba(24, 28, 4, 0.28);
	}
	.mini-blocks {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 5px;
		flex: 1;
		margin-top: 2px;
	}
	.mini-blocks span {
		border-radius: 4px;
		background: rgba(24, 28, 4, 0.14);
	}
	.ver-caption {
		display: flex;
		align-items: center;
		gap: 5px;
		font-size: 11px;
		color: var(--pomelli-muted);
	}
	.ver-caption strong {
		color: #e9ebe4;
		font-weight: 600;
	}
	.ver-actions {
		display: flex;
		gap: 10px;
		align-items: center;
	}
	.edit-drawer {
		background: #1b1c1e;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 20px;
		padding: 22px;
		height: fit-content;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.drawer-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 6px;
	}
	.drawer-head h2 {
		margin: 0;
		font-size: 20px;
		font-weight: 500;
	}
	.drawer-label {
		font-size: 13px;
		color: var(--pomelli-on-surface-variant);
		font-weight: 500;
	}
	.drawer-area {
		resize: vertical;
		line-height: 1.5;
	}
	.drawer-cta-row {
		display: flex;
		justify-content: flex-end;
		margin-top: 4px;
	}
	.drawer-divider {
		border: none;
		border-top: 1px solid rgba(255, 255, 255, 0.08);
		margin: 14px 0 10px;
	}
	.drawer-hint {
		font-size: 12.5px;
		color: var(--pomelli-muted);
		margin: 0 0 4px;
		line-height: 1.45;
	}
	.drawer-full {
		width: 100%;
	}
</style>
