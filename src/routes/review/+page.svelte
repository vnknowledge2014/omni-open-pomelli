<script lang="ts">
	import { goto } from '$app/navigation';
	import { appState, attachDialogLightDismiss } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import PomelliAgentPanel from '$lib/components/PomelliAgentPanel.svelte';
	import { MODEL_PREF_FAN_IMAGE } from '$lib/shared/showcase-media';
	import { BRAND_FONT_OPTIONS, type BusinessProfile } from '$lib/shared/types';

	let activeTab = $state<'overview' | 'details'>('overview');
	let readyDialog = $state<HTMLDialogElement | null>(null);
	let modelPrefDialog = $state<HTMLDialogElement | null>(null);
	let saving = $state(false);
	let biz = $state<BusinessProfile | null>(null);

	$effect(() => {
		if (appState.activeBusiness && !biz) {
			biz = structuredClone($state.snapshot(appState.activeBusiness));
		}
		const c1 = attachDialogLightDismiss(readyDialog);
		const c2 = attachDialogLightDismiss(modelPrefDialog);
		return () => {
			c1();
			c2();
		};
	});

	async function save() {
		if (!biz) return;
		saving = true;
		try {
			await pomelliGap.updateBusiness(biz.id, biz);
			await appState.refreshBusinesses();
			appState.toast('Saved Business Profile');
		} finally {
			saving = false;
		}
	}

	const completeness = $derived.by(() => {
		if (!biz) return 0;
		const checks = [
			Boolean(biz.name),
			Boolean(biz.tagline),
			Boolean(biz.overview),
			biz.colors.length >= 2,
			biz.fonts.length >= 1,
			biz.brandValues.length >= 2,
			biz.brandAesthetic.length >= 2,
			biz.toneOfVoice.length >= 2
		];
		return Math.round((checks.filter(Boolean).length / checks.length) * 100);
	});
</script>

<div class="review-shell">
	<header class="rev-header">
		<button type="button" class="btn-pill btn-ghost back-btn" onclick={() => goto('/onboarding?step=url')}>
			<span class="material-symbols-outlined" style="font-size:17px;">arrow_back</span>
			Back
		</button>
		<div class="header-right">
			<button type="button" class="chip chip-lime provider-chip" onclick={() => (appState.providerHubOpen = true)}>
				<span class="material-symbols-outlined" style="font-size:14px;">hub</span>
				{appState.activeChatLabel}
			</button>
		</div>
	</header>

	{#if !biz}
		<div class="empty-wrap">
			<div class="pomelli-card empty-card">
				<h1 class="pomelli-heading" style="font-size:28px;">No Business Profile Yet</h1>
				<p style="color:var(--pomelli-on-surface-variant);">Start onboarding to generate your Business DNA.</p>
				<button type="button" class="btn-pill btn-primary" onclick={() => goto('/onboarding?step=url')}>Enter Website</button>
			</div>
		</div>
	{:else}
		<main class="review-grid">
			<section class="review-left">
				<div class="review-head">
					<h1 class="pomelli-heading" style="font-size:32px;">Your Business Profile</h1>
					<p class="review-sub">
						Unlock the power to generate product photos, marketing campaigns, and more
					</p>
				</div>

				<div class="rev-card">
					<div class="seg-tabs" role="tablist" aria-label="Business profile sections">
						<button
							type="button"
							role="tab"
							aria-selected={activeTab === 'overview'}
							class={['seg-tab', activeTab === 'overview' && 'active']}
							onclick={() => (activeTab = 'overview')}
						>
							Brand overview
						</button>
						<button
							type="button"
							role="tab"
							aria-selected={activeTab === 'details'}
							class={['seg-tab', activeTab === 'details' && 'active']}
							onclick={() => (activeTab = 'details')}
						>
							Business details
						</button>
					</div>

					<div class="pref-banner">
						<div class="fan-stage" aria-hidden="true">
							<span class="fan-card fan-1" style="background-image:url('{MODEL_PREF_FAN_IMAGE}');"></span>
							<span class="fan-card fan-2" style="background-image:url('{MODEL_PREF_FAN_IMAGE}');"></span>
							<span class="fan-card fan-3" style="background-image:url('{MODEL_PREF_FAN_IMAGE}');"></span>
						</div>
						<div class="pref-copy">
							<div class="pref-title">Choose model preferences</div>
							<div class="pref-desc">
								Define consistent traits for your AI-generated models across all outputs
							</div>
						</div>
						<button type="button" class="btn-pill btn-primary pref-btn" onclick={() => modelPrefDialog?.showModal()}>
							{biz.modelPreferences.enabled ? 'Edit' : 'Try now'}
						</button>
					</div>

					{#if activeTab === 'overview'}
						<div class="sec-heading">
							<h2>Brand overview</h2>
							<p>Guidelines that'll keep your brand consistent across all marketing assets generated</p>
						</div>

						<div class="bento-hero">
							<input class="hero-name-input" bind:value={biz.name} aria-label="Business Name" />
							<div class="url-row">
								<span class="material-symbols-outlined" style="font-size:16px;">link</span>
								<input class="plain-input" bind:value={biz.url} placeholder="https://yourbrand.com" aria-label="Website URL" />
							</div>
						</div>

						<div class="bento-2">
							<div class="bento-box">
								<span class="b-label">Logo</span>
								{#if biz.logoUrl}
									<img src={biz.logoUrl} alt="{biz.name} logo" class="logo-img" />
								{:else}
									<div class="logo-emblem" aria-hidden="true">{biz.name.slice(0, 1).toUpperCase()}</div>
								{/if}
								<input class="pomelli-input compact-input" placeholder="Logo URL" aria-label="Logo URL" bind:value={biz.logoUrl} />
							</div>
							<div class="bento-box">
								<span class="b-label">Fonts</span>
								<div class="fonts-stack">
									{#each biz.fonts as f, idx}
										<div class="font-row">
											<span class="font-aa" style="font-family:'{f.family}', serif;" aria-hidden="true">Aa</span>
											<select class="pomelli-select compact-select" bind:value={biz.fonts[idx].family} aria-label="{f.role} font family">
												{#each BRAND_FONT_OPTIONS as opt}<option value={opt}>{opt}</option>{/each}
											</select>
										</div>
									{/each}
								</div>
							</div>
						</div>

						<div class="bento-box gap-top">
							<span class="b-label">Colors</span>
							<div class="swatch-row">
								{#each biz.colors as c, idx}
									<div class="swatch-item">
										<label class="color-dot-wrap" title="Pick color for {c.name}">
											<span class="color-dot" style="background:{c.hex};"></span>
											<input type="color" bind:value={biz.colors[idx].hex} aria-label="{c.name} color picker" />
										</label>
										<span class="swatch-hex">{c.hex.toUpperCase()}</span>
									</div>
								{/each}
							</div>
						</div>

						<div class="bento-2 gap-top">
							<div class="bento-box">
								<span class="b-label">Tagline</span>
								<textarea class="pomelli-textarea" rows="2" aria-label="Tagline" bind:value={biz.tagline}></textarea>
							</div>
							<div class="bento-box">
								<span class="b-label">Brand values</span>
								<div class="chip-row">
									{#each biz.brandValues as v}<span class="chip">{v}</span>{/each}
								</div>
							</div>
							<div class="bento-box">
								<span class="b-label">Brand aesthetic</span>
								<div class="chip-row">
									{#each biz.brandAesthetic as a}<span class="chip">{a}</span>{/each}
								</div>
							</div>
							<div class="bento-box">
								<span class="b-label">Brand tone of voice</span>
								<div class="chip-row">
									{#each biz.toneOfVoice as t}<span class="chip chip-lime">{t}</span>{/each}
								</div>
							</div>
						</div>

						<div class="bento-box gap-top">
							<span class="b-label">Business overview</span>
							<textarea class="pomelli-textarea" rows="3" aria-label="Business overview" bind:value={biz.overview}></textarea>
						</div>
					{:else}
						<div class="sec-heading">
							<h2>Business details</h2>
							<p>Where to reach you, when you're open, and how to get in touch</p>
						</div>
						<div class="bento-2">
							<div class="bento-box">
								<span class="b-label">Address &amp; phone number</span>
								<input class="pomelli-input" placeholder="Address" aria-label="Address" bind:value={biz.businessDetails.address} />
								<input class="pomelli-input" placeholder="Phone number" aria-label="Phone number" bind:value={biz.businessDetails.phone} />
							</div>
							<div class="bento-box">
								<span class="b-label">Open hours</span>
								<input class="pomelli-input" placeholder="e.g. Mon–Sun 7:00 AM – 6:00 PM" aria-label="Open hours" bind:value={biz.businessDetails.openHours} />
							</div>
							<div class="bento-box">
								<span class="b-label">Social media</span>
								<div class="socials-stack">
									<input class="pomelli-input" placeholder="Instagram URL" aria-label="Instagram URL" bind:value={biz.businessDetails.socials.instagram} />
									<input class="pomelli-input" placeholder="Facebook URL" aria-label="Facebook URL" bind:value={biz.businessDetails.socials.facebook} />
									<input class="pomelli-input" placeholder="X (Twitter) URL" aria-label="X URL" bind:value={biz.businessDetails.socials.x} />
									<input class="pomelli-input" placeholder="YouTube URL" aria-label="YouTube URL" bind:value={biz.businessDetails.socials.youtube} />
								</div>
							</div>
							<div class="bento-box">
								<span class="b-label">Industry / subcategory</span>
								<input class="pomelli-input" placeholder="Industry" aria-label="Industry" bind:value={biz.businessDetails.industry} />
								<input class="pomelli-input" placeholder="Subcategory" aria-label="Subcategory" bind:value={biz.businessDetails.subcategory} />
							</div>
						</div>
					{/if}
				</div>

				<div class="rev-footer">
					<div class="meter-wrap">
						<div class="meter-label">{completeness}% complete</div>
						<div class="meter-track">
							<div class="meter-fill" style="width:{completeness}%;"></div>
						</div>
					</div>
					<div class="footer-actions">
						<button type="button" class="btn-pill btn-ghost" onclick={save} disabled={saving}>Save Changes</button>
						<button type="button" class="btn-pill btn-primary" onclick={async () => { await save(); readyDialog?.showModal(); }}>
							Let's go
						</button>
					</div>
				</div>
			</section>

			<section class="review-right">
				<PomelliAgentPanel businessId={biz.id} />
			</section>
		</main>
	{/if}
</div>

<dialog bind:this={readyDialog} class="pomelli-dialog" closedby="any" aria-labelledby="ready-title">
	<div class="dialog-pad">
		<div class="dialog-head">
			<div>
				<h2 id="ready-title" class="dialog-h2">Your Business Profile is ready</h2>
				<p class="dialog-sub">
					You've unlocked the power to create marketing materials. What do you want to do next?
				</p>
			</div>
			<button type="button" class="btn-icon" aria-label="Close" onclick={() => readyDialog?.close()}>
				<span class="material-symbols-outlined">close</span>
			</button>
		</div>
		<div class="ready-grid">
			<button type="button" class="ready-card" onclick={() => goto('/campaigns')}>
				<strong>Campaigns</strong>
				<span>Generate creatives for social media campaigns</span>
			</button>
			<button type="button" class="ready-card" onclick={() => goto('/photoshoot')}>
				<strong>Photoshoot</strong>
				<span>Generate professional on-brand product shots</span>
			</button>
			<button type="button" class="ready-card" onclick={() => goto('/video')}>
				<strong>Promo Video</strong>
				<span>Generate short, on-brand videos for your business</span>
			</button>
			<button type="button" class="ready-card" onclick={() => goto('/brand-book')}>
				<strong>Brand Book</strong>
				<span>Generate a shareable guide of your brand's specs</span>
			</button>
		</div>
	</div>
</dialog>

{#if biz}
	<dialog bind:this={modelPrefDialog} class="pomelli-dialog narrow" closedby="any" aria-labelledby="mp-title">
		<div class="mp-body">
			<div class="dialog-head">
				<h2 id="mp-title" class="pomelli-heading" style="font-size:22px;">Model Preferences</h2>
				<button type="button" class="btn-icon" aria-label="Close" onclick={() => modelPrefDialog?.close()}>
					<span class="material-symbols-outlined">close</span>
				</button>
			</div>
			<label class="gm3-switch mp-switch">
				<span>Enable consistent AI model traits</span>
				<input type="checkbox" role="switch" bind:checked={biz.modelPreferences.enabled} />
				<span class="gm3-switch-track"><span class="gm3-switch-thumb"></span></span>
			</label>
			<label class="mp-f"><span>Age Range</span><input class="pomelli-input" bind:value={biz.modelPreferences.ageRange} /></label>
			<label class="mp-f"><span>Presentation</span><input class="pomelli-input" bind:value={biz.modelPreferences.genderPresentation} /></label>
			<label class="mp-f"><span>Styling Vibe</span><input class="pomelli-input" bind:value={biz.modelPreferences.stylingVibe} /></label>
			<label class="mp-f"><span>Wardrobe Palette</span><input class="pomelli-input" bind:value={biz.modelPreferences.wardrobeColors} /></label>
			<div class="mp-actions">
				<button type="button" class="btn-pill btn-ghost" onclick={() => modelPrefDialog?.close()}>Cancel</button>
				<button type="button" class="btn-pill btn-primary" onclick={() => { modelPrefDialog?.close(); save(); }}>Save Preferences</button>
			</div>
		</div>
	</dialog>
{/if}

<style>
	.review-shell {
		min-height: 100dvh;
		display: flex;
		flex-direction: column;
		background: #131314;
	}
	.rev-header {
		height: 60px;
		padding: 0 22px;
		display: flex;
		align-items: center;
		justify-content: space-between;
	}
	.back-btn {
		border: 1px solid rgba(197, 209, 140, 0.22);
	}
	.header-right {
		display: flex;
		gap: 10px;
		align-items: center;
	}
	.provider-chip {
		cursor: pointer;
	}
	.empty-wrap {
		display: grid;
		place-items: center;
		flex: 1;
		padding: 48px;
	}
	.empty-card {
		padding: 36px;
		text-align: center;
		max-width: 440px;
	}
	.review-grid {
		flex: 1;
		display: grid;
		grid-template-columns: minmax(0, 1.55fr) minmax(300px, 0.72fr);
		gap: 20px;
		padding: 0 22px 22px;
		max-width: 1420px;
		width: 100%;
		margin: 0 auto;
	}
	@media (max-width: 980px) {
		.review-grid {
			grid-template-columns: 1fr;
		}
	}
	.review-left {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}
	.review-head {
		text-align: center;
		margin-bottom: 20px;
	}
	.review-sub {
		margin: 6px 0 0;
		font-size: 13.5px;
		color: var(--pomelli-on-surface-variant);
	}
	.review-right {
		height: calc(100dvh - 88px);
		position: sticky;
		top: 68px;
	}
	.rev-card {
		background: #1c1d1f;
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: 24px;
		padding: 20px;
	}
	.seg-tabs {
		display: grid;
		grid-template-columns: 1fr 1fr;
		background: #121314;
		padding: 5px;
		border-radius: 14px;
		gap: 6px;
		margin-bottom: 16px;
	}
	.seg-tab {
		height: 40px;
		border-radius: 10px;
		border: none;
		background: transparent;
		color: var(--pomelli-on-surface-variant);
		font-weight: 500;
		cursor: pointer;
	}
	.seg-tab.active {
		background: #2b2c2f;
		color: #f3f3ee;
	}
	.pref-banner {
		display: flex;
		align-items: center;
		gap: 16px;
		background: #282a2c;
		border-radius: 16px;
		padding: 14px 18px;
	}
	@media (max-width: 640px) {
		.pref-banner {
			flex-wrap: wrap;
		}
	}
	.fan-stage {
		position: relative;
		width: 106px;
		height: 66px;
		flex-shrink: 0;
	}
	.fan-card {
		position: absolute;
		bottom: 2px;
		width: 48px;
		height: 56px;
		border-radius: 10px;
		background-size: 336% auto;
		background-repeat: no-repeat;
		border: 1.5px solid rgba(255, 255, 255, 0.72);
		box-shadow: 0 6px 14px rgba(0, 0, 0, 0.42);
	}
	.fan-1 {
		left: 2px;
		background-position: 4% 16%;
		transform: rotate(-11deg);
		z-index: 1;
	}
	.fan-2 {
		left: 27px;
		bottom: 4px;
		background-position: 50% 14%;
		transform: rotate(-3deg);
		z-index: 2;
	}
	.fan-3 {
		left: 54px;
		bottom: 5px;
		background-position: 96% 16%;
		transform: rotate(5deg);
		z-index: 3;
	}
	.pref-copy {
		flex: 1;
		min-width: 0;
	}
	.pref-title {
		font-weight: 600;
		font-size: 15px;
		color: #f3f3ee;
	}
	.pref-desc {
		font-size: 12.5px;
		color: var(--pomelli-on-surface-variant);
		margin-top: 2px;
	}
	.pref-btn {
		height: 36px;
		flex-shrink: 0;
	}
	.sec-heading {
		margin: 18px 0 12px;
	}
	.sec-heading h2 {
		margin: 0;
		font-size: 19px;
	}
	.sec-heading p {
		margin: 2px 0 0;
		font-size: 12.5px;
		color: var(--pomelli-muted);
	}
	.bento-hero {
		background: #252628;
		border: 1px solid rgba(197, 209, 140, 0.25);
		border-radius: 18px;
		padding: 20px;
		margin-bottom: 12px;
		transition: border-color 0.15s ease, box-shadow 0.15s ease;
	}
	.bento-hero:focus-within {
		border-color: var(--pomelli-primary);
		box-shadow: 0 0 0 2px rgba(197, 209, 140, 0.14);
	}
	.hero-name-input {
		width: 100%;
		background: transparent;
		border: none;
		outline: none;
		font-size: 32px;
		font-weight: 500;
		color: #f3f3ee;
		margin-bottom: 6px;
	}
	.url-row {
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: 13px;
		color: var(--pomelli-on-surface-variant);
	}
	.plain-input {
		flex: 1;
		background: transparent;
		border: none;
		outline: none;
		color: var(--pomelli-on-surface-variant);
		font-size: 13px;
	}
	.bento-2 {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
		gap: 12px;
	}
	.bento-box {
		background: #252628;
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: 16px;
		padding: 14px 16px;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
	.gap-top {
		margin-top: 12px;
	}
	.b-label {
		font-size: 12px;
		color: var(--pomelli-muted);
		font-weight: 500;
	}
	.logo-img {
		height: 64px;
		max-width: 140px;
		object-fit: contain;
		border-radius: 10px;
		background: #fff;
		padding: 6px;
	}
	.logo-emblem {
		width: 64px;
		height: 64px;
		border-radius: 16px;
		background: var(--pomelli-primary);
		color: #181c04;
		display: grid;
		place-items: center;
		font-family: var(--font-display);
		font-style: italic;
		font-size: 28px;
		font-weight: 700;
	}
	.compact-input {
		font-size: 12.5px;
		padding: 8px 12px;
	}
	.compact-select {
		padding: 6px 10px;
		font-size: 12.5px;
	}
	.fonts-stack,
	.socials-stack {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
	.font-row {
		display: flex;
		align-items: center;
		gap: 10px;
	}
	.font-aa {
		font-size: 26px;
		width: 36px;
		text-align: center;
		color: var(--pomelli-primary);
	}
	.swatch-row {
		display: flex;
		flex-wrap: wrap;
		gap: 16px;
		margin-top: 4px;
	}
	.swatch-item {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
	}
	.swatch-item .color-dot-wrap {
		width: 48px;
		height: 48px;
		padding: 3px;
	}
	.swatch-hex {
		font-family: var(--font-mono);
		font-size: 11px;
		color: var(--pomelli-on-surface-variant);
	}
	.chip-row {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		margin-top: 2px;
	}
	.rev-footer {
		position: sticky;
		bottom: 0;
		margin-top: 14px;
		padding: 14px 18px;
		border-radius: 18px;
		background: rgba(24, 25, 26, 0.94);
		backdrop-filter: blur(8px);
		border: 1px solid rgba(255, 255, 255, 0.07);
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
	}
	.meter-wrap {
		width: 180px;
	}
	.meter-label {
		font-size: 12px;
		color: var(--pomelli-on-surface-variant);
		margin-bottom: 5px;
	}
	.meter-track {
		height: 6px;
		border-radius: 99px;
		background: #2f3133;
		overflow: hidden;
	}
	.meter-fill {
		height: 100%;
		background: var(--pomelli-primary);
	}
	.footer-actions {
		display: flex;
		gap: 10px;
	}
	.dialog-pad {
		padding: 26px 28px;
	}
	.dialog-head {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 12px;
	}
	.dialog-h2 {
		margin: 0;
		font-size: 20px;
	}
	.dialog-sub {
		margin: 4px 0 0;
		font-size: 13.5px;
		color: var(--pomelli-on-surface-variant);
	}
	.ready-grid {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 12px;
		margin-top: 20px;
	}
	.ready-card {
		background: #2d2f31;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 18px;
		padding: 20px;
		text-align: left;
		cursor: pointer;
		display: flex;
		flex-direction: column;
		gap: 6px;
		transition: border-color 0.15s ease, transform 0.15s ease;
	}
	.ready-card:hover {
		border-color: var(--pomelli-primary);
		transform: translateY(-2px);
	}
	.ready-card strong {
		font-size: 16px;
		color: #f3f3ee;
	}
	.ready-card span {
		font-size: 12.5px;
		color: var(--pomelli-on-surface-variant);
	}
	.mp-body {
		padding: 24px 26px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}
	.mp-switch {
		justify-content: space-between;
		padding: 8px 12px;
		background: #1b1c1e;
		border-radius: 12px;
	}
	.mp-f {
		display: flex;
		flex-direction: column;
		gap: 4px;
		font-size: 12.5px;
		color: var(--pomelli-on-surface-variant);
	}
	.mp-actions {
		display: flex;
		justify-content: flex-end;
		gap: 10px;
		margin-top: 6px;
	}
</style>
