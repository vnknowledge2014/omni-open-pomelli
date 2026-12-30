<script lang="ts">
	import { goto } from '$app/navigation';
	import { appState, attachDialogLightDismiss } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import { t } from '$lib/i18n/index.svelte';
	import { recordStoryboardWebm } from '$lib/client/studio';
	import {
		VIDEO_HOOK_FORMULAS,
		VIDEO_CAPTION_STYLES,
		VIDEO_MOTION_STYLES,
		generateSrtSubtitles,
		generateVttSubtitles,
		generateFfmpegCommand,
		generateRemotionTsxSpec
	} from '$lib/shared/growth-skills';
	import { EDITORIAL_DEFAULTS, VIDEO_MODE_POSTERS } from '$lib/shared/showcase-media';
	import type {
		AssetItem,
		CaptionStyleId,
		MotionStyleId,
		PromoVideoRecord,
		PromoVideoType,
		VideoHookId
	} from '$lib/shared/types';

	let selectedType = $state<PromoVideoType | null>(null);
	let preset = $state('Brand Education');
	let hookFormula = $state<VideoHookId>('visual-proof-2s');
	let captionStyle = $state<CaptionStyleId>('clean-editorial');
	let motionStyle = $state<MotionStyleId>('editorial-ken-burns');
	let exportDialog = $state<HTMLDialogElement | null>(null);
	let exportTab = $state<'ffmpeg' | 'remotion'>('ffmpeg');
	let prompt = $state('');
	let durationLabel = $state('Roughly 30 seconds');
	let musicEnabled = $state(true);
	let captionsEnabled = $state(true);
	let kenBurnsActive = $state(true);
	let activeSceneIdx = $state(0);
	let selectedAssets = $state<string[]>([]);
	let generating = $state(false);
	let exporting = $state(false);
	let exportPct = $state(0);

	let assets = $state<AssetItem[]>([]);
	let videos = $state<PromoVideoRecord[]>([]);
	let activeVideo = $state<PromoVideoRecord | null>(null);
	let webmObjectUrl = $state('');

	async function load() {
		if (!appState.activeBusiness) return;
		const id = appState.activeBusiness.id;
		const [vData, aData] = await Promise.all([
			pomelliGap.listVideos(id),
			pomelliGap.listAssets(id)
		]);
		videos = vData ?? [];
		assets = aData ?? [];
		if (!prompt && appState.activeBusiness) {
			prompt = `Create a video showcasing what makes ${appState.activeBusiness.name} unique. Highlight our commitment to ${appState.activeBusiness.brandValues.slice(0, 3).join(', ')} and direct viewers to learn more.`;
		}
	}

	$effect(() => {
		if (appState.activeBusiness) load();
		return attachDialogLightDismiss(exportDialog);
	});

	const activeCaptionSpec = $derived(
		VIDEO_CAPTION_STYLES.find((c) => c.id === captionStyle) ?? VIDEO_CAPTION_STYLES[0]
	);
	const activeMotionSpec = $derived(
		VIDEO_MOTION_STYLES.find((m) => m.id === motionStyle) ?? VIDEO_MOTION_STYLES[0]
	);

	function downloadTextFile(filename: string, content: string, mime: string) {
		const blob = new Blob([content], { type: mime });
		const url = URL.createObjectURL(blob);
		const a = document.createElement('a');
		a.href = url;
		a.download = filename;
		a.click();
		setTimeout(() => URL.revokeObjectURL(url), 1000);
	}

	async function copyCodeSpec(text: string, label: string) {
		try {
			await navigator.clipboard.writeText(text);
			appState.toast(`Copied ${label}`);
		} catch {
			appState.toast(`Unable to copy ${label}`);
		}
	}

	const types: Array<{ id: PromoVideoType; title: string; subtitle: string; desc: string }> = [
		{
			id: 'animation',
			title: 'Animation',
			subtitle: 'An 8-second animation of your product or service photo',
			desc: 'Best for capturing quick attention on social feeds and bringing static product catalogs to life'
		},
		{
			id: 'narrative',
			title: 'Narrative',
			subtitle: 'A ~20-30 second multi-scene video pairing visuals and on-screen text',
			desc: 'Best for communicating core brand values, introducing promos, and educating customers'
		},
		{
			id: 'demo',
			title: 'Demo',
			subtitle: 'A 10-second video of your products in use by AI models',
			desc: 'Best for driving conversions, demonstrating functionality, and building buyer confidence'
		},
		{
			id: 'supercut',
			title: 'Supercut',
			subtitle: 'Length varies for this video featuring peak moments from longer footage',
			desc: 'Best for maximizing engagement, repurposing real long-form footage, and boosting performance'
		}
	];

	const narrativePresets = ['Brand Education', 'Sale', 'New Product', 'Seasonal Special'];

	let selectedMeta = $derived(types.find((x) => x.id === selectedType) ?? types[0]);
	let activeScene = $derived(
		activeVideo?.storyboard.scenes[activeSceneIdx] ?? activeVideo?.storyboard.scenes[0] ?? null
	);

	let stageImageSrc = $derived.by(() => {
		if (activeScene?.imageUrl?.trim()) return activeScene.imageUrl;
		if (selectedAssets[activeSceneIdx]) return selectedAssets[activeSceneIdx];
		if (selectedAssets[0]) return selectedAssets[0];
		if (activeVideo) return EDITORIAL_DEFAULTS[activeSceneIdx % EDITORIAL_DEFAULTS.length];
		return selectedType ? VIDEO_MODE_POSTERS[selectedType] : EDITORIAL_DEFAULTS[0];
	});

	let stageHeadline = $derived.by(() => {
		if (activeScene?.headline) return activeScene.headline;
		const biz = appState.activeBusiness;
		if (selectedType === 'narrative') return preset === 'Sale' ? 'Limited Seasonal Offer' : biz?.tagline || `${biz?.name || 'Your Brand'} Story`;
		return biz?.tagline || `${biz?.name || 'Brand'} in Motion`;
	});

	let stageCaption = $derived.by(() => {
		if (activeScene?.caption) return activeScene.caption;
		const cleaned = prompt.trim();
		if (cleaned) return cleaned.length > 96 ? `${cleaned.slice(0, 96)}…` : cleaned;
		return 'Crafted with intention for every moment.';
	});

	async function generateVideo() {
		if (!selectedType || !appState.activeBusiness) return;
		generating = true;
		webmObjectUrl = '';
		try {
			const data = await pomelliGap.generateVideo(appState.activeBusiness.id, {
				videoType: selectedType,
				preset,
				prompt,
				durationLabel,
				musicEnabled,
				captionsEnabled,
				inputAssets: selectedAssets,
				hookFormula: VIDEO_HOOK_FORMULAS.find((h) => h.id === hookFormula)?.label,
				motionStyle: activeMotionSpec.label
			});
			activeVideo = data.video;
			activeSceneIdx = 0;
			videos = [data.video, ...videos];
			appState.toast(`Generated ${selectedType} storyboard!`);
		} finally {
			generating = false;
		}
	}

	async function renderAndExportWebm() {
		if (!activeVideo || !appState.activeBusiness) return;
		exporting = true;
		exportPct = 0;
		try {
			const blob = await recordStoryboardWebm(
				activeVideo.storyboard,
				appState.activeBusiness.name,
				{
					musicEnabled,
					captionsEnabled,
					captionStyle,
					motionStyle,
					onProgress: (p) => (exportPct = p)
				}
			);
			webmObjectUrl = URL.createObjectURL(blob);
			appState.toast('Rendered downloadable .webm video!');
		} finally {
			exporting = false;
		}
	}
</script>

<div class="page-head">
	<h1 class="pomelli-heading" style="font-size:38px;">{t('page.video.title')}</h1>
	<p class="page-sub">{t('page.video.sub')}</p>
</div>

{#if !selectedType}
	<!-- Exact 4 vertical editorial video posters (matching step_47_media_0.png) -->
	<div class="video-grid" data-tour="video-modes">
		{#each types as t (t.id)}
			<button
				type="button"
				class="vid-card"
				onclick={() => {
					selectedType = t.id;
					activeVideo = null;
					activeSceneIdx = 0;
					webmObjectUrl = '';
				}}
			>
				<div class="vid-poster">
					<img src={VIDEO_MODE_POSTERS[t.id]} alt={t.title} class="vid-poster-img" loading="lazy" />
					<div class="vid-poster-scrim"></div>
					<span class="vid-play" aria-hidden="true">
						<span class="material-symbols-outlined" style="font-size:30px;">play_arrow</span>
					</span>
				</div>
				<h3>{t.title}</h3>
				<p>{t.desc}</p>
			</button>
		{/each}
	</div>

	{#if videos.length}
		<h2 class="recent-head">Generated Videos</h2>
		<div class="hist-grid">
			{#each videos as v (v.id)}
				<button
					type="button"
					class="pomelli-card hist-card"
					onclick={() => {
						selectedType = v.videoType;
						activeVideo = v;
						activeSceneIdx = 0;
						webmObjectUrl = '';
					}}
				>
					<img src={VIDEO_MODE_POSTERS[v.videoType]} alt="" class="hist-thumb" />
					<div class="hist-meta">
						<strong>{v.storyboard.title || v.videoType}</strong>
						<span>{v.videoType} · {v.durationLabel} · {v.storyboard.scenes.length} scenes</span>
					</div>
				</button>
			{/each}
		</div>
	{/if}
{:else}
	<div class="vid-builder">
		<div class="vid-left">
			<button
				type="button"
				class="btn-icon stage-back"
				aria-label="Back to video types"
				onclick={() => (selectedType = null)}
			>
				<span class="material-symbols-outlined">arrow_back</span>
			</button>

			<div class="vid-preview-box">
				{#if webmObjectUrl}
					<video
						src={webmObjectUrl}
						muted
						controls
						autoplay
						loop
						playsinline
						class="stage-video"
					>
						<track kind="captions" label="Storyboard captions" />
					</video>
				{:else}
					<img
						src={stageImageSrc}
						alt={stageHeadline}
						class={['stage-photo', kenBurnsActive && 'ken-burns']}
					/>
					<div class="stage-scrim"></div>

					<div class="stage-top-chrome">
						<span class="stage-brand-pill">{appState.activeBusiness?.name || 'Brand'}</span>
						<button
							type="button"
							class="btn-icon stage-motion-btn"
							aria-label={kenBurnsActive ? 'Pause preview motion' : 'Play preview motion'}
							aria-pressed={kenBurnsActive}
							onclick={() => (kenBurnsActive = !kenBurnsActive)}
						>
							<span class="material-symbols-outlined" style="font-size:18px;">
								{kenBurnsActive ? 'pause' : 'motion_photos_on'}
							</span>
						</button>
					</div>

					<div class="stage-copy">
						<div class="stage-mode-tag">
							{activeScene ? `Scene ${activeScene.index + 1} · ${activeScene.durationSec}s` : `${selectedMeta.title} Preview`}
						</div>
						<div class="stage-headline">{stageHeadline}</div>
						{#if captionsEnabled}
							<div
								class="stage-caption-bar"
								style="background:{activeCaptionSpec.bg}; color:{activeCaptionSpec.fg}; border-color:{activeCaptionSpec.border}; font-weight:{activeCaptionSpec.fontWeight}; text-transform:{activeCaptionSpec.uppercase ? 'uppercase' : 'none'};"
							>
								{stageCaption}
							</div>
						{/if}
						{#if activeMotionSpec.letterbox}
							<div class="letterbox-bar top" aria-hidden="true"></div>
							<div class="letterbox-bar bottom" aria-hidden="true"></div>
						{/if}
						{#if activeVideo && activeVideo.storyboard.scenes.length > 1}
							<div class="scene-dots" role="tablist" aria-label="Storyboard scenes">
								{#each activeVideo.storyboard.scenes as sc, idx (sc.index)}
									<button
										type="button"
										role="tab"
										class={['scene-dot', idx === activeSceneIdx && 'active']}
										aria-selected={idx === activeSceneIdx}
										aria-label="Preview scene {idx + 1}"
										onclick={() => (activeSceneIdx = idx)}
									></button>
								{/each}
							</div>
						{/if}
					</div>
				{/if}
			</div>
		</div>

		<div class="vid-right">
			<h2 class="pomelli-heading" style="font-size:34px;">{selectedMeta.title}</h2>
			<p class="builder-sub">{selectedMeta.subtitle}</p>

			{#if selectedType === 'narrative'}
				<div class="prompt-panel">
					<div class="preset-row">
						{#each narrativePresets as pr (pr)}
							<button
								type="button"
								class={['preset-chip', preset === pr && 'active']}
								onclick={() => (preset = pr)}
							>
								{pr}
							</button>
						{/each}
					</div>
					<textarea
						class="pomelli-textarea"
						rows="4"
						maxlength="500"
						aria-label="Video narrative prompt"
						bind:value={prompt}
					></textarea>
					<div class="char-count">{prompt.length} / 500</div>
				</div>
			{:else if selectedType === 'supercut'}
				<div class="duration-field">
					<label for="supercut-duration">Approximate duration</label>
					<select id="supercut-duration" class="pomelli-select" style="max-width:260px;" bind:value={durationLabel}>
						<option>Roughly 30 seconds</option>
						<option>Roughly 1 minute</option>
						<option>Roughly 2 minutes</option>
					</select>
				</div>
			{/if}

			<div class="toggles-row">
				<label class="gm3-switch" for="video-music-switch">
					<input id="video-music-switch" type="checkbox" role="switch" bind:checked={musicEnabled} />
					<span class="gm3-switch-track"><span class="gm3-switch-thumb"></span></span>
					<span>Generate background music</span>
				</label>
				<label class="gm3-switch" for="video-captions-switch">
					<input id="video-captions-switch" type="checkbox" role="switch" bind:checked={captionsEnabled} />
					<span class="gm3-switch-track"><span class="gm3-switch-thumb"></span></span>
					<span>Generate captions</span>
				</label>
			</div>

			<div class="pro-controls-grid">
				<label class="pro-field">
					<span>Hook Formula (vargHQ)</span>
					<select class="pomelli-select" bind:value={hookFormula}>
						{#each VIDEO_HOOK_FORMULAS as h (h.id)}
							<option value={h.id}>{h.label}</option>
						{/each}
					</select>
				</label>
				<label class="pro-field">
					<span>Caption Style (WCAG)</span>
					<select class="pomelli-select" bind:value={captionStyle}>
						{#each VIDEO_CAPTION_STYLES as c (c.id)}
							<option value={c.id}>{c.label}</option>
						{/each}
					</select>
				</label>
				<label class="pro-field">
					<span>Motion Style (Remotion)</span>
					<select class="pomelli-select" bind:value={motionStyle}>
						{#each VIDEO_MOTION_STYLES as m (m.id)}
							<option value={m.id}>{m.label}</option>
						{/each}
					</select>
				</label>
			</div>

			<div class="slots-block">
				<div class="slots-label">
					{selectedType === 'supercut' ? 'Select up to 5 clips or assets' : 'Add images, or skip to let system pick for you'}
				</div>
				<div class="slots-row">
					{#each [0, 1, 2, 3, 4] as idx (idx)}
						<button
							type="button"
							class="slot"
							aria-label={selectedAssets[idx] ? `Remove image ${idx + 1}` : `Add image ${idx + 1}`}
							onclick={() => {
								const pool = assets.length > 0 ? assets.map((a) => a.urlOrData) : [...EDITORIAL_DEFAULTS];
								const nextAsset = pool[idx % pool.length];
								if (nextAsset) {
									const copy = [...selectedAssets];
									copy[idx] = copy[idx] ? '' : nextAsset;
									selectedAssets = copy.filter(Boolean);
								}
							}}
						>
							{#if selectedAssets[idx]}
								<img src={selectedAssets[idx]} alt="Selected asset {idx + 1}" />
							{:else}
								<span class="material-symbols-outlined">add</span>
								<span>{selectedType === 'supercut' ? 'Add video' : 'Add image'}</span>
							{/if}
						</button>
					{/each}
				</div>
			</div>

			<div class="generate-row">
				<button type="button" class="btn-pill btn-primary" onclick={generateVideo} disabled={generating}>
					{#if generating}
						<span class="spinner"></span> Building Storyboard...
					{:else}
						<span class="material-symbols-outlined" style="font-size:17px;">auto_awesome</span>
						Generate video
					{/if}
				</button>
			</div>

			{#if activeVideo}
				<div class="pomelli-card storyboard-card">
					<div class="storyboard-head">
						<div>
							<strong>{activeVideo.storyboard.title}</strong>
							<div class="sb-meta">
								{activeVideo.storyboard.musicMood} · {activeVideo.storyboard.bpm} BPM · {activeVideo.storyboard.totalDurationSec}s
							</div>
						</div>
						<div style="display:flex; gap:8px; flex-wrap:wrap;">
							<button type="button" class="btn-pill btn-olive" style="height:34px; font-size:12.5px;" onclick={renderAndExportWebm} disabled={exporting}>
								{#if exporting}<span class="spinner"></span> Rendering {exportPct}%{:else}Render Real .webm{/if}
							</button>
							<button type="button" class="btn-pill btn-ghost" style="height:34px; font-size:12px;" onclick={() => activeVideo && downloadTextFile(`${activeVideo.videoType}-captions.srt`, generateSrtSubtitles(activeVideo.storyboard), 'text/plain')}>
								.SRT
							</button>
							<button type="button" class="btn-pill btn-ghost" style="height:34px; font-size:12px;" onclick={() => activeVideo && downloadTextFile(`${activeVideo.videoType}-captions.vtt`, generateVttSubtitles(activeVideo.storyboard), 'text/vtt')}>
								.VTT
							</button>
							<button type="button" class="btn-pill btn-ghost" style="height:34px; font-size:12px;" onclick={() => { exportTab = 'ffmpeg'; exportDialog?.showModal(); }}>
								FFmpeg / Remotion
							</button>
							<button type="button" class="btn-pill btn-ghost" style="height:34px; font-size:12px;" onclick={() => goto('/growth')}>
								Check Compliance
							</button>
							{#if webmObjectUrl}
								<a href={webmObjectUrl} download="{activeVideo.videoType}-promo.webm" class="btn-pill btn-primary" style="height:34px; font-size:12.5px;">
									Download .webm
								</a>
							{/if}
						</div>
					</div>
					<div class="scenes-grid">
						{#each activeVideo.storyboard.scenes as sc, idx (sc.index)}
							<button
								type="button"
								class={['scene-tile', idx === activeSceneIdx && 'active']}
								style="border-left-color:{sc.accentColor};"
								onclick={() => {
									activeSceneIdx = idx;
									webmObjectUrl = '';
								}}
							>
								<div class="sc-kicker">Scene {sc.index + 1} · {sc.durationSec}s · {sc.cameraMotion}</div>
								<div class="sc-title">{sc.headline}</div>
								<div class="sc-cap">{sc.caption}</div>
							</button>
						{/each}
					</div>
				</div>
			{/if}
		</div>
	</div>
{/if}

<dialog bind:this={exportDialog} class="pomelli-dialog wide" closedby="any">
	{#if activeVideo}
		<div style="padding:22px 26px; display:flex; flex-direction:column; gap:14px; overflow-y:auto;">
			<div style="display:flex; justify-content:space-between; align-items:center;">
				<h2 class="pomelli-heading" style="font-size:24px;">Code-First Video Export Spec</h2>
				<button type="button" class="btn-icon" aria-label="Close" onclick={() => exportDialog?.close()}>
					<span class="material-symbols-outlined">close</span>
				</button>
			</div>
			<div style="display:flex; gap:8px;">
				<button type="button" class={['btn-pill', exportTab === 'ffmpeg' ? 'btn-primary' : 'btn-ghost']} style="height:34px; font-size:12.5px;" onclick={() => (exportTab = 'ffmpeg')}>
					FFmpeg 9:16 CLI
				</button>
				<button type="button" class={['btn-pill', exportTab === 'remotion' ? 'btn-primary' : 'btn-ghost']} style="height:34px; font-size:12.5px;" onclick={() => (exportTab = 'remotion')}>
					Remotion TSX
				</button>
			</div>
			{#if exportTab === 'ffmpeg'}
				<pre class="export-code">{generateFfmpegCommand(activeVideo.storyboard, `${activeVideo.videoType}-promo.mp4`)}</pre>
				<div style="display:flex; justify-content:flex-end;">
					<button type="button" class="btn-pill btn-olive" onclick={() => activeVideo && copyCodeSpec(generateFfmpegCommand(activeVideo.storyboard, `${activeVideo.videoType}-promo.mp4`), 'FFmpeg command')}>
						Copy FFmpeg Command
					</button>
				</div>
			{:else}
				<pre class="export-code">{generateRemotionTsxSpec(activeVideo.storyboard, appState.activeBusiness?.name || 'Brand', motionStyle, captionStyle)}</pre>
				<div style="display:flex; justify-content:flex-end;">
					<button type="button" class="btn-pill btn-olive" onclick={() => activeVideo && copyCodeSpec(generateRemotionTsxSpec(activeVideo.storyboard, appState.activeBusiness?.name || 'Brand', motionStyle, captionStyle), 'Remotion TSX')}>
						Copy Remotion TSX
					</button>
				</div>
			{/if}
		</div>
	{/if}
</dialog>

<style>
	.page-head {
		text-align: center;
		padding: 18px 0 30px;
	}
	.pro-controls-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
		gap: 10px;
		margin: 14px 0 4px;
	}
	.pro-field {
		display: flex;
		flex-direction: column;
		gap: 5px;
		font-size: 11.5px;
		color: var(--pomelli-muted);
	}
	.letterbox-bar {
		position: absolute;
		left: 0;
		right: 0;
		height: 22px;
		background: #09090a;
		z-index: 3;
		pointer-events: none;
	}
	.letterbox-bar.top {
		top: 0;
	}
	.letterbox-bar.bottom {
		bottom: 0;
	}
	.export-code {
		margin: 0;
		background: #121314;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
		padding: 14px;
		font-family: var(--font-mono);
		font-size: 11.5px;
		line-height: 1.5;
		overflow: auto;
		max-height: 360px;
		white-space: pre-wrap;
		color: #dce3c6;
	}
	.page-sub {
		color: var(--pomelli-on-surface-variant);
		margin: 8px 0 0;
		font-size: 14px;
	}

	/* 4 vertical editorial posters (matching step_47_media_0.png) */
	.video-grid {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 20px;
		max-width: 1120px;
		margin: 0 auto;
	}
	@media (max-width: 960px) {
		.video-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
	@media (max-width: 560px) {
		.video-grid {
			grid-template-columns: 1fr;
		}
	}
	.vid-card {
		background: transparent;
		border: none;
		padding: 0;
		text-align: left;
		cursor: pointer;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
	.vid-poster {
		position: relative;
		aspect-ratio: 9 / 15.5;
		border-radius: 20px;
		overflow: hidden;
		background: #1c1d1e;
		border: 1px solid rgba(255, 255, 255, 0.08);
		transition: transform 0.2s ease, border-color 0.2s ease;
	}
	.vid-poster-img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
		transition: transform 0.35s ease;
	}
	.vid-poster-scrim {
		position: absolute;
		inset: 0;
		background: linear-gradient(to top, rgba(12, 13, 12, 0.56) 0%, rgba(0, 0, 0, 0) 44%);
		pointer-events: none;
	}
	.vid-play {
		position: absolute;
		inset: 0;
		margin: auto;
		width: 56px;
		height: 56px;
		border-radius: 50%;
		background: rgba(19, 19, 20, 0.64);
		backdrop-filter: blur(8px);
		border: 1px solid rgba(255, 255, 255, 0.18);
		color: #fff;
		display: grid;
		place-items: center;
		opacity: 0.78;
		transform: scale(0.94);
		transition: opacity 0.2s ease, transform 0.2s ease, background-color 0.2s ease;
	}
	.vid-card:hover .vid-poster,
	.vid-card:focus-visible .vid-poster {
		transform: translateY(-3px);
		border-color: var(--pomelli-primary);
	}
	.vid-card:hover .vid-poster-img {
		transform: scale(1.04);
	}
	.vid-card:hover .vid-play,
	.vid-card:focus-visible .vid-play {
		opacity: 1;
		transform: scale(1.04);
		background: rgba(19, 19, 20, 0.86);
	}
	.vid-card:focus-visible {
		outline: none;
	}
	.vid-card h3 {
		margin: 6px 0 0;
		font-size: 16.5px;
		font-weight: 600;
		color: #f3f3ee;
	}
	.vid-card p {
		margin: 0;
		font-size: 12.5px;
		color: var(--pomelli-on-surface-variant);
		line-height: 1.46;
	}

	.recent-head {
		font-size: 16px;
		font-weight: 500;
		margin: 36px 0 12px;
	}
	.hist-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
		gap: 12px;
	}
	.hist-card {
		padding: 10px 12px;
		display: flex;
		align-items: center;
		gap: 12px;
		text-align: left;
		cursor: pointer;
	}
	.hist-thumb {
		width: 42px;
		height: 62px;
		border-radius: 8px;
		object-fit: cover;
		flex-shrink: 0;
	}
	.hist-meta {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.hist-meta span {
		font-size: 12px;
		color: var(--pomelli-muted);
	}

	/* Builder view with interactive 9:16 motion preview */
	.vid-builder {
		display: grid;
		grid-template-columns: 312px 1fr;
		gap: 30px;
		align-items: start;
		max-width: 1120px;
		margin: 0 auto;
	}
	@media (max-width: 860px) {
		.vid-builder {
			grid-template-columns: 1fr;
		}
	}
	.vid-left {
		position: relative;
		max-width: 320px;
		width: 100%;
		margin: 0 auto;
	}
	.stage-back {
		position: absolute;
		top: 14px;
		left: 14px;
		z-index: 6;
		background: var(--pomelli-olive-tile);
		color: #e6edb9;
		border: 1px solid rgba(197, 209, 140, 0.25);
	}
	.vid-preview-box {
		position: relative;
		aspect-ratio: 9 / 16;
		border-radius: 24px;
		overflow: hidden;
		background: #171819;
		border: 1px solid rgba(255, 255, 255, 0.1);
		box-shadow: 0 24px 60px rgba(0, 0, 0, 0.48);
	}
	.stage-video {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.stage-photo {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
		transform: scale(1.02);
		transition: transform 0.6s ease;
	}
	.stage-photo.ken-burns {
		animation: pomelli-kenburns 14s ease-in-out infinite alternate;
	}
	@keyframes pomelli-kenburns {
		0% {
			transform: scale(1.02) translate(0, 0);
		}
		100% {
			transform: scale(1.13) translate(-1.8%, -1.6%);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.stage-photo.ken-burns {
			animation: none;
		}
	}
	.stage-scrim {
		position: absolute;
		inset: 0;
		background: linear-gradient(
			to top,
			rgba(11, 12, 11, 0.92) 0%,
			rgba(11, 12, 11, 0.42) 42%,
			rgba(11, 12, 11, 0.24) 100%
		);
		z-index: 1;
	}
	.stage-top-chrome {
		position: absolute;
		top: 14px;
		right: 14px;
		left: 60px;
		z-index: 4;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}
	.stage-brand-pill {
		padding: 6px 12px;
		border-radius: 999px;
		background: rgba(19, 19, 20, 0.66);
		backdrop-filter: blur(8px);
		border: 1px solid rgba(255, 255, 255, 0.14);
		color: var(--pomelli-primary);
		font-family: var(--font-display);
		font-style: italic;
		font-size: 13px;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		max-width: 170px;
	}
	.stage-motion-btn {
		width: 32px;
		height: 32px;
		background: rgba(19, 19, 20, 0.66);
		backdrop-filter: blur(8px);
		color: #f3f3ee;
		border: 1px solid rgba(255, 255, 255, 0.14);
		flex-shrink: 0;
	}
	.stage-copy {
		position: absolute;
		inset: auto 18px 20px 18px;
		z-index: 4;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.stage-mode-tag {
		font-size: 10.5px;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.08em;
		color: var(--pomelli-primary);
	}
	.stage-headline {
		font-family: var(--font-display);
		font-style: italic;
		font-size: 24px;
		font-weight: 600;
		line-height: 1.14;
		color: #f6f6f0;
		text-shadow: 0 2px 12px rgba(0, 0, 0, 0.45);
	}
	.stage-caption-bar {
		padding: 8px 11px;
		border-radius: 10px;
		background: rgba(18, 19, 18, 0.78);
		backdrop-filter: blur(8px);
		border: 1px solid rgba(255, 255, 255, 0.12);
		color: #f3f3ee;
		font-size: 12px;
		line-height: 1.38;
	}
	.scene-dots {
		display: flex;
		gap: 6px;
		padding-top: 2px;
	}
	.scene-dot {
		flex: 1;
		height: 4px;
		border-radius: 999px;
		border: none;
		padding: 0;
		background: rgba(255, 255, 255, 0.28);
		cursor: pointer;
		transition: background-color 0.16s ease;
	}
	.scene-dot.active {
		background: var(--pomelli-primary);
	}

	.builder-sub {
		margin: 6px 0 18px;
		color: var(--pomelli-on-surface-variant);
		font-size: 14px;
	}
	.prompt-panel {
		background: #232426;
		border-radius: 20px;
		padding: 16px;
		border: 1px solid rgba(255, 255, 255, 0.08);
	}
	.preset-row {
		display: flex;
		gap: 8px;
		flex-wrap: wrap;
		margin-bottom: 12px;
	}
	.preset-chip {
		padding: 7px 14px;
		border-radius: 999px;
		border: 1px solid rgba(255, 255, 255, 0.14);
		background: #2f3033;
		color: #e3e3e3;
		font-size: 12.5px;
		cursor: pointer;
	}
	.preset-chip.active {
		background: #f2f2ee;
		color: #181c04;
		font-weight: 600;
		border-color: transparent;
	}
	.char-count {
		text-align: right;
		font-size: 11.5px;
		color: var(--pomelli-muted);
		margin-top: 4px;
	}
	.duration-field {
		margin-bottom: 16px;
		display: flex;
		flex-direction: column;
		gap: 6px;
		font-size: 12.5px;
		color: var(--pomelli-on-surface-variant);
	}
	.toggles-row {
		display: flex;
		gap: 22px;
		flex-wrap: wrap;
		margin: 18px 0;
	}
	.slots-block {
		margin-top: 16px;
	}
	.slots-label {
		font-size: 13px;
		color: var(--pomelli-on-surface-variant);
		margin-bottom: 10px;
	}
	.slots-row {
		display: grid;
		grid-template-columns: repeat(5, minmax(0, 1fr));
		gap: 10px;
	}
	@media (max-width: 560px) {
		.slots-row {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}
	}
	.slot {
		aspect-ratio: 1 / 1.05;
		border-radius: 14px;
		background: #232426;
		border: 1px dashed rgba(255, 255, 255, 0.16);
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 4px;
		font-size: 11px;
		color: var(--pomelli-on-surface-variant);
		cursor: pointer;
		overflow: hidden;
		padding: 0;
		transition: border-color 0.14s ease;
	}
	.slot:hover {
		border-color: var(--pomelli-primary);
	}
	.slot img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.generate-row {
		display: flex;
		justify-content: flex-end;
		gap: 10px;
		margin-top: 24px;
	}

	.storyboard-card {
		padding: 18px;
		margin-top: 22px;
	}
	.storyboard-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		flex-wrap: wrap;
		gap: 10px;
		margin-bottom: 12px;
	}
	.sb-meta {
		font-size: 12px;
		color: var(--pomelli-muted);
	}
	.scenes-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
		gap: 10px;
	}
	.scene-tile {
		background: #171819;
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-left: 3px solid var(--pomelli-primary);
		border-radius: 12px;
		padding: 10px 12px;
		text-align: left;
		cursor: pointer;
		transition: border-color 0.15s ease, background-color 0.15s ease;
	}
	.scene-tile.active {
		background: #20231b;
		border-color: rgba(197, 209, 140, 0.35);
	}
	.sc-kicker {
		font-size: 11px;
		color: var(--pomelli-muted);
	}
	.sc-title {
		font-weight: 600;
		font-size: 13px;
		margin: 4px 0;
		color: #f3f3ee;
	}
	.sc-cap {
		font-size: 11.5px;
		color: var(--pomelli-on-surface-variant);
		line-height: 1.38;
	}
</style>
