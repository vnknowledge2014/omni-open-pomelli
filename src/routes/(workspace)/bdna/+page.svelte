<script lang="ts">
	import { goto } from '$app/navigation';
	import { appState, attachDialogLightDismiss } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import { t } from '$lib/i18n/index.svelte';
	import { MODEL_PREF_FAN_IMAGE } from '$lib/shared/showcase-media';
	import { wcagContrastRatio, rgbToHslCmyk } from '$lib/wasm/engine';
	import { BRAND_FONT_OPTIONS, type BusinessProfile, type SystemOneBatchResult } from '$lib/shared/types';

	let biz = $state<BusinessProfile | null>(null);
	let activeTab = $state<'overview' | 'details'>('overview');
	let saving = $state(false);
	let contrasts = $state<Record<string, { onDark: string; onLight: string; cmyk: string }>>({});
	let sys1Audit = $state<SystemOneBatchResult | null>(null);
	let auditing = $state(false);
	let logoUrlEditOpen = $state(false);
	let logoFileInput = $state<HTMLInputElement | null>(null);
	let modelPrefDialog = $state<HTMLDialogElement | null>(null);
	let newValue = $state('');
	let newAesthetic = $state('');
	let newTone = $state('');
	let newCtaLabel = $state('');
	let newCtaUrl = $state('');

	$effect(() => {
		if (appState.activeBusiness && (!biz || biz.id !== appState.activeBusiness.id)) {
			biz = structuredClone($state.snapshot(appState.activeBusiness));
		}
	});

	$effect(() => {
		return attachDialogLightDismiss(modelPrefDialog);
	});

	$effect(() => {
		if (!biz) return;
		const colors = [...biz.colors];
		(async () => {
			const map: typeof contrasts = {};
			for (const c of colors) {
				try {
					const onDark = await wcagContrastRatio(c.hex, '#131314');
					const onLight = await wcagContrastRatio(c.hex, '#ffffff');
					const cs = await rgbToHslCmyk(c.hex);
					map[c.hex] = { onDark: onDark.toFixed(1), onLight: onLight.toFixed(1), cmyk: cs.cmyk.label };
				} catch {
					// ignore invalid hex during live typing
				}
			}
			contrasts = map;
		})();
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

	async function runBrandAudit() {
		if (!biz) return;
		auditing = true;
		try {
			sys1Audit = await pomelliGap.evaluateSystem1({
				state: `Brand: ${biz.name}\nTagline: ${biz.tagline}\nOverview: ${biz.overview}\nValues: ${biz.brandValues.join(', ')}\nAesthetic: ${biz.brandAesthetic.join(', ')}\nVoice: ${biz.toneOfVoice.join(', ')}`,
				questions: {
					coherence: {
						type: 'score',
						instructions: 'Rate brand positioning clarity and coherence',
						criteria: ['weak', 'generic', 'clear', 'strong', 'iconic']
					},
					primary_channel: {
						type: 'choice',
						instructions: 'Best social channel for this brand?',
						criteria: {
							instagram: 'Visual lifestyle',
							linkedin: 'B2B authority',
							tiktok: 'Short video virality',
							youtube: 'Deep storytelling'
						}
					},
					ready: {
						type: 'choice',
						instructions: 'Ready to launch full multi-channel marketing campaigns?',
						criteria: {
							ready: 'Enough brand context to launch marketing campaigns',
							needs_more_info: 'Missing key brand positioning or details'
						}
					}
				}
			});
		} finally {
			auditing = false;
		}
	}

	function addChip(field: 'brandValues' | 'brandAesthetic' | 'toneOfVoice', val: string) {
		if (!biz || !val.trim()) return;
		biz[field] = [...biz[field], val.trim()];
		if (field === 'brandValues') newValue = '';
		if (field === 'brandAesthetic') newAesthetic = '';
		if (field === 'toneOfVoice') newTone = '';
	}

	function handleLogoUpload(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		if (!file || !biz) return;
		const reader = new FileReader();
		reader.onload = () => {
			if (biz && typeof reader.result === 'string') {
				biz.logoUrl = reader.result;
				appState.toast('Logo updated — click Save Changes to persist');
			}
		};
		reader.readAsDataURL(file);
		input.value = '';
	}

	function addCtaLink() {
		if (!biz || !newCtaLabel.trim() || !newCtaUrl.trim()) return;
		biz.businessDetails.ctaLinks = [
			...biz.businessDetails.ctaLinks,
			{ label: newCtaLabel.trim(), url: newCtaUrl.trim() }
		];
		newCtaLabel = '';
		newCtaUrl = '';
	}

	function removeCtaLink(idx: number) {
		if (!biz) return;
		biz.businessDetails.ctaLinks = biz.businessDetails.ctaLinks.filter((_, i) => i !== idx);
	}

	function addSwatch() {
		if (!biz) return;
		biz.colors = [...biz.colors, { hex: '#c5d18c', name: 'New Swatch', role: 'accent' }];
	}

	function removeSwatch(idx: number) {
		if (!biz || biz.colors.length <= 1) return;
		biz.colors = biz.colors.filter((_, i) => i !== idx);
	}
</script>

{#if !biz}
	<div class="pomelli-card empty-card">
		<h1 class="pomelli-heading" style="font-size:32px;">No Business Profile yet</h1>
		<p style="color:var(--pomelli-on-surface-variant);">
			Generate your Business DNA from a website URL or build from scratch.
		</p>
		<button type="button" class="btn-pill btn-primary" onclick={() => goto('/onboarding?step=url')}>
			Create Business Profile
		</button>
	</div>
{:else}
	<div class="bdna-page">
		<div class="page-head" data-tour="bdna-header">
			<h1 class="pomelli-heading" style="font-size:34px;">{t('page.bdna.title')}</h1>
			<p class="page-sub">
				{t('page.bdna.sub')}
			</p>
		</div>

		<section class="profile-shell" aria-label={t('page.bdna.title')}>
			<div class="seg-tabs" role="tablist" aria-label="Business profile sections">
				<button
					type="button"
					role="tab"
					aria-selected={activeTab === 'overview'}
					class={['seg-tab', activeTab === 'overview' && 'active']}
					onclick={() => (activeTab = 'overview')}
				>
					{t('page.bdna.tabOverview')}
				</button>
				<button
					type="button"
					role="tab"
					aria-selected={activeTab === 'details'}
					class={['seg-tab', activeTab === 'details' && 'active']}
					onclick={() => (activeTab = 'details')}
				>
					{t('page.bdna.tabDetails')}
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
					{#if biz.modelPreferences.enabled && (biz.modelPreferences.stylingVibe || biz.modelPreferences.ageRange)}
						<div class="pref-pill-row">
							<span class="chip chip-lime">
								Active · {[biz.modelPreferences.ageRange, biz.modelPreferences.stylingVibe].filter(Boolean).join(' · ')}
							</span>
						</div>
					{/if}
				</div>
				<button
					type="button"
					class="btn-pill btn-primary pref-btn"
					onclick={() => modelPrefDialog?.showModal()}
				>
					{biz.modelPreferences.enabled ? 'Edit' : 'Try now'}
				</button>
			</div>

			{#if activeTab === 'overview'}
				<div class="section-head">
					<div>
						<h2 class="section-title">Brand overview</h2>
						<p class="section-sub">
							Guidelines that'll keep your brand consistent across all marketing assets generated
						</p>
					</div>
					<button
						type="button"
						class="btn-pill btn-olive audit-btn"
						onclick={runBrandAudit}
						disabled={auditing}
					>
						{#if auditing}<span class="spinner"></span>{/if}
						<span class="material-symbols-outlined" style="font-size:15px;">bolt</span>
						System-1 Brand Audit
					</button>
				</div>

				{#if sys1Audit}
					<div class="audit-bar">
						<div class="audit-chips">
							<span class="chip chip-lime">{sys1Audit.backend} · {sys1Audit.model}</span>
							<span class="chip">Coherence: <strong>{sys1Audit.verdicts.coherence?.answer} / 4</strong></span>
							<span class="chip">Top Channel: <strong>{sys1Audit.verdicts.primary_channel?.answer}</strong></span>
							<span class="chip">Ready: <strong>{Math.round(Number(sys1Audit.verdicts.ready?.answer ?? 0) * 100)}%</strong></span>
						</div>
						<span class="audit-ms">{sys1Audit.latencyMs}ms</span>
					</div>
				{/if}

				<div class="dna-stack">
					<div class="hero-dna">
						<input class="hero-name" bind:value={biz.name} aria-label="Brand Name" />
						<div class="url-row">
							<span class="material-symbols-outlined" style="font-size:17px;">link</span>
							<input
								class="bare-url"
								bind:value={biz.url}
								placeholder="https://example.com"
								aria-label="Website URL"
							/>
						</div>
					</div>

					<div class="dna-grid-2">
						<div class="bento-box">
							<span class="lbl">Logo</span>
							<div class="logo-row">
								{#if biz.logoUrl}
									<div class="logo-tile has-img">
										<img src={biz.logoUrl} alt="{biz.name} logo" />
									</div>
								{:else}
									<div class="logo-tile emblem" aria-hidden="true">
										{biz.name.slice(0, 1).toUpperCase()}
									</div>
								{/if}
								<div class="logo-actions">
									<input
										bind:this={logoFileInput}
										type="file"
										accept="image/*"
										class="sr-only-file"
										onchange={handleLogoUpload}
										aria-label="Upload brand logo"
									/>
									<button
										type="button"
										class="btn-pill btn-olive compact-pill"
										onclick={() => logoFileInput?.click()}
									>
										<span class="material-symbols-outlined" style="font-size:15px;">upload</span>
										Upload logo
									</button>
									<button
										type="button"
										class="btn-pill btn-ghost compact-pill"
										onclick={() => (logoUrlEditOpen = !logoUrlEditOpen)}
									>
										<span class="material-symbols-outlined" style="font-size:15px;">link</span>
										{logoUrlEditOpen ? 'Hide URL' : 'Edit URL'}
									</button>
									{#if biz.logoUrl}
										<button
											type="button"
											class="text-clear-btn"
											onclick={() => {
												if (biz) biz.logoUrl = '';
											}}
										>
											Remove
										</button>
									{/if}
								</div>
							</div>
							{#if logoUrlEditOpen}
								<input
									class="pomelli-input compact-input"
									bind:value={biz.logoUrl}
									placeholder="https://example.com/logo.png"
									aria-label="Logo image URL"
								/>
							{/if}
						</div>

						<div class="bento-box">
							<span class="lbl">Typography</span>
							<div class="fonts-list">
								{#each biz.fonts as f, idx}
									<div class="font-row">
										<span
											class="font-specimen"
											style="font-family:'{f.family}', serif;"
											aria-hidden="true"
										>
											Aa
										</span>
										<div class="font-select-wrap">
											<span class="font-role">{f.role}</span>
											<select
												class="pomelli-select compact-select"
												bind:value={biz.fonts[idx].family}
												aria-label="{f.role} font family"
											>
												{#each BRAND_FONT_OPTIONS as opt}<option value={opt}>{opt}</option>{/each}
											</select>
										</div>
									</div>
								{/each}
							</div>
						</div>
					</div>

					<div class="bento-box">
						<div class="colors-head">
							<div class="colors-title-group">
								<span class="lbl">Colors</span>
								<span class="meta-hint">WASM WCAG 2.1 · CMYK</span>
							</div>
							<button
								type="button"
								class="btn-pill btn-ghost compact-pill"
								onclick={addSwatch}
							>
								<span class="material-symbols-outlined" style="font-size:15px;">add</span>
								Add Swatch
							</button>
						</div>
						<div class="swatch-grid">
							{#each biz.colors as c, idx}
								<div class="swatch-card">
									{#if biz.colors.length > 1}
										<button
											type="button"
											class="swatch-remove"
											aria-label="Remove {c.name}"
											onclick={() => removeSwatch(idx)}
										>
											×
										</button>
									{/if}
									<label class="color-dot-wrap" title="Pick color for {c.name}">
										<span class="color-dot" style="background:{c.hex};"></span>
										<input
											type="color"
											bind:value={biz.colors[idx].hex}
											aria-label="{c.name} color picker"
										/>
									</label>
									<input
										class="swatch-name"
										bind:value={biz.colors[idx].name}
										aria-label="Swatch name"
									/>
									<div class="swatch-hex">{c.hex.toUpperCase()}</div>
									{#if contrasts[c.hex]}
										<div class="swatch-metrics">
											<span>D {contrasts[c.hex].onDark}:1 · L {contrasts[c.hex].onLight}:1</span>
											<span>CMYK {contrasts[c.hex].cmyk}</span>
										</div>
									{/if}
								</div>
							{/each}
						</div>
					</div>

					<div class="dna-grid-2">
						<div class="bento-box">
							<span class="lbl">Tagline</span>
							<textarea
								class="pomelli-textarea bare-area"
								rows="2"
								bind:value={biz.tagline}
								aria-label="Brand tagline"
							></textarea>
						</div>
						<div class="bento-box">
							<span class="lbl">Business overview</span>
							<textarea
								class="pomelli-textarea bare-area"
								rows="3"
								bind:value={biz.overview}
								aria-label="Business overview"
							></textarea>
						</div>
					</div>

					<div class="dna-grid-3">
						<div class="bento-box">
							<span class="lbl">Brand values</span>
							<div class="chips-wrap">
								{#each biz.brandValues as v, idx}
									<span class="chip">
										{v}
										<button
											type="button"
											class="x"
											aria-label="Remove value {v}"
											onclick={() => {
												if (biz) biz.brandValues = biz.brandValues.filter((_, i) => i !== idx);
											}}
										>
											×
										</button>
									</span>
								{/each}
							</div>
							<input
								class="pomelli-input compact-input"
								placeholder="+ Add value (Enter)"
								aria-label="Add brand value"
								bind:value={newValue}
								onkeydown={(e) => e.key === 'Enter' && addChip('brandValues', newValue)}
							/>
						</div>
						<div class="bento-box">
							<span class="lbl">Brand aesthetic</span>
							<div class="chips-wrap">
								{#each biz.brandAesthetic as a, idx}
									<span class="chip">
										{a}
										<button
											type="button"
											class="x"
											aria-label="Remove aesthetic {a}"
											onclick={() => {
												if (biz) biz.brandAesthetic = biz.brandAesthetic.filter((_, i) => i !== idx);
											}}
										>
											×
										</button>
									</span>
								{/each}
							</div>
							<input
								class="pomelli-input compact-input"
								placeholder="+ Add aesthetic (Enter)"
								aria-label="Add brand aesthetic"
								bind:value={newAesthetic}
								onkeydown={(e) => e.key === 'Enter' && addChip('brandAesthetic', newAesthetic)}
							/>
						</div>
						<div class="bento-box">
							<span class="lbl">Brand tone of voice</span>
							<div class="chips-wrap">
								{#each biz.toneOfVoice as t, idx}
									<span class="chip chip-lime">
										{t}
										<button
											type="button"
											class="x"
											aria-label="Remove tone {t}"
											onclick={() => {
												if (biz) biz.toneOfVoice = biz.toneOfVoice.filter((_, i) => i !== idx);
											}}
										>
											×
										</button>
									</span>
								{/each}
							</div>
							<input
								class="pomelli-input compact-input"
								placeholder="+ Add tone (Enter)"
								aria-label="Add brand tone of voice"
								bind:value={newTone}
								onkeydown={(e) => e.key === 'Enter' && addChip('toneOfVoice', newTone)}
							/>
						</div>
					</div>
				</div>
			{:else}
				<div class="section-head">
					<div>
						<h2 class="section-title">Business details</h2>
						<p class="section-sub">
							Where to reach you, when you're open, and how to get in touch
						</p>
					</div>
				</div>

				<div class="dna-stack">
					<div class="dna-grid-2">
						<div class="bento-box">
							<span class="lbl">Address &amp; phone number</span>
							<input
								class="pomelli-input compact-input"
								placeholder="Street address, city, ZIP"
								aria-label="Business address"
								bind:value={biz.businessDetails.address}
							/>
							<input
								class="pomelli-input compact-input"
								placeholder="Phone number"
								aria-label="Phone number"
								bind:value={biz.businessDetails.phone}
							/>
						</div>

						<div class="bento-box">
							<span class="lbl">Open hours</span>
							<input
								class="pomelli-input compact-input"
								placeholder="e.g. Mon–Sun 7:00 AM – 6:00 PM"
								aria-label="Open hours"
								bind:value={biz.businessDetails.openHours}
							/>
							<span class="meta-hint">Displayed across your generated website footer and contact cards.</span>
						</div>

						<div class="bento-box">
							<span class="lbl">Social media</span>
							<div class="field-stack">
								<input class="pomelli-input compact-input" placeholder="Instagram URL" aria-label="Instagram URL" bind:value={biz.businessDetails.socials.instagram} />
								<input class="pomelli-input compact-input" placeholder="Facebook URL" aria-label="Facebook URL" bind:value={biz.businessDetails.socials.facebook} />
								<input class="pomelli-input compact-input" placeholder="X (Twitter) URL" aria-label="X URL" bind:value={biz.businessDetails.socials.x} />
								<input class="pomelli-input compact-input" placeholder="YouTube URL" aria-label="YouTube URL" bind:value={biz.businessDetails.socials.youtube} />
								<input class="pomelli-input compact-input" placeholder="LinkedIn URL" aria-label="LinkedIn URL" bind:value={biz.businessDetails.socials.linkedin} />
								<input class="pomelli-input compact-input" placeholder="TikTok URL" aria-label="TikTok URL" bind:value={biz.businessDetails.socials.tiktok} />
							</div>
						</div>

						<div class="bento-box">
							<span class="lbl">Industry &amp; subcategory</span>
							<div class="field-stack">
								<input
									class="pomelli-input compact-input"
									placeholder="Industry (e.g. Specialty Coffee)"
									aria-label="Industry"
									bind:value={biz.businessDetails.industry}
								/>
								<input
									class="pomelli-input compact-input"
									placeholder="Subcategory (e.g. Artisan Roastery)"
									aria-label="Subcategory"
									bind:value={biz.businessDetails.subcategory}
								/>
							</div>

							<span class="lbl" style="margin-top:8px;">Call-to-action links</span>
							{#if biz.businessDetails.ctaLinks.length > 0}
								<div class="cta-list">
									{#each biz.businessDetails.ctaLinks as link, idx}
										<div class="cta-row">
											<span class="chip">{link.label}</span>
											<span class="cta-url">{link.url}</span>
											<button
												type="button"
												class="x"
												aria-label="Remove CTA link {link.label}"
												onclick={() => removeCtaLink(idx)}
											>
												×
											</button>
										</div>
									{/each}
								</div>
							{/if}
							<div class="cta-add-row">
								<input class="pomelli-input compact-input" placeholder="Label" aria-label="CTA label" bind:value={newCtaLabel} />
								<input class="pomelli-input compact-input" placeholder="https://..." aria-label="CTA URL" bind:value={newCtaUrl} />
								<button type="button" class="btn-pill btn-olive compact-pill" onclick={addCtaLink}>Add</button>
							</div>
						</div>
					</div>
				</div>
			{/if}
		</section>
	</div>

	<div class="sticky-scrim bdna-dock no-print">
		<div class="sticky-actions">
			<button type="button" class="btn-pill btn-olive" onclick={() => goto('/onboarding?step=url')}>
				<span class="material-symbols-outlined" style="font-size:17px;">restart_alt</span>
				Reset
			</button>
			<button type="button" class="btn-pill btn-ghost save-pill" onclick={save} disabled={saving}>
				{#if saving}<span class="spinner"></span>{:else}<span class="material-symbols-outlined" style="font-size:17px;">save</span>{/if}
				Save Changes
			</button>
			<button
				type="button"
				class="btn-pill btn-primary"
				onclick={async () => {
					await save();
					goto('/brand-book');
				}}
			>
				<span class="material-symbols-outlined" style="font-size:17px;">menu_book</span>
				Create Brand Book
			</button>
			<button
				type="button"
				class="btn-pill btn-primary"
				onclick={async () => {
					await save();
					goto('/website');
				}}
			>
				<span class="material-symbols-outlined" style="font-size:17px;">web</span>
				Create Website
			</button>
		</div>
	</div>

	<dialog bind:this={modelPrefDialog} class="pomelli-dialog narrow" closedby="any" aria-labelledby="mp-title">
		<div class="mp-body">
			<div class="mp-head">
				<div>
					<span class="mp-eyebrow">Business Profile</span>
					<h2 id="mp-title" class="pomelli-heading" style="font-size:24px;">Model Preferences</h2>
				</div>
				<button type="button" class="btn-icon" aria-label="Close" onclick={() => modelPrefDialog?.close()}>
					<span class="material-symbols-outlined">close</span>
				</button>
			</div>

			<div class="mp-preview">
				<img src={MODEL_PREF_FAN_IMAGE} alt="Editorial model portrait references" />
				<p>Define consistent casting, styling, and wardrobe traits applied to campaigns and photoshoots.</p>
			</div>

			<label class="gm3-switch mp-switch">
				<span>Enable consistent AI model traits</span>
				<input type="checkbox" role="switch" bind:checked={biz.modelPreferences.enabled} />
				<span class="gm3-switch-track"><span class="gm3-switch-thumb"></span></span>
			</label>

			<div class="mp-grid">
				<label class="mp-f">
					<span>Age Range</span>
					<input class="pomelli-input compact-input" placeholder="e.g. Late 20s – Mid 30s" bind:value={biz.modelPreferences.ageRange} />
				</label>
				<label class="mp-f">
					<span>Presentation</span>
					<input class="pomelli-input compact-input" placeholder="e.g. Warm, approachable" bind:value={biz.modelPreferences.genderPresentation} />
				</label>
			</div>
			<label class="mp-f">
				<span>Diversity / Traits</span>
				<input class="pomelli-input compact-input" placeholder="e.g. Authentic, natural textures" bind:value={biz.modelPreferences.ethnicityTraits} />
			</label>
			<div class="mp-grid">
				<label class="mp-f">
					<span>Styling Vibe</span>
					<input class="pomelli-input compact-input" placeholder="e.g. Minimal editorial" bind:value={biz.modelPreferences.stylingVibe} />
				</label>
				<label class="mp-f">
					<span>Wardrobe Palette</span>
					<input class="pomelli-input compact-input" placeholder="e.g. Linen, charcoal, sage" bind:value={biz.modelPreferences.wardrobeColors} />
				</label>
			</div>
			<label class="mp-f">
				<span>Creative Notes</span>
				<textarea class="pomelli-textarea compact-input" rows="2" placeholder="Optional lighting, pose, or framing cues" bind:value={biz.modelPreferences.notes}></textarea>
			</label>

			<div class="mp-footer">
				<button type="button" class="btn-pill btn-ghost" onclick={() => modelPrefDialog?.close()}>Cancel</button>
				<button
					type="button"
					class="btn-pill btn-primary"
					onclick={async () => {
						modelPrefDialog?.close();
						await save();
					}}
				>
					Save Preferences
				</button>
			</div>
		</div>
	</dialog>
{/if}

<style>
	.empty-card {
		max-width: 520px;
		margin: 56px auto 0;
		padding: 48px 36px;
		text-align: center;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 10px;
	}
	.bdna-page {
		padding-bottom: 108px;
	}
	.page-head {
		text-align: center;
		padding: 14px 0 22px;
	}
	.page-sub {
		color: var(--pomelli-on-surface-variant);
		margin: 6px 0 0;
		font-size: 13.5px;
	}
	.profile-shell {
		max-width: 820px;
		margin: 0 auto;
		background: #1e2022;
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: 26px;
		padding: 20px 24px 28px;
		box-shadow: 0 24px 60px rgba(0, 0, 0, 0.36);
	}
	@media (max-width: 640px) {
		.profile-shell {
			padding: 16px;
			border-radius: 20px;
		}
	}
	.seg-tabs {
		display: grid;
		grid-template-columns: 1fr 1fr;
		background: #131416;
		padding: 5px;
		border-radius: 14px;
		gap: 6px;
		margin-bottom: 18px;
	}
	.seg-tab {
		height: 40px;
		border-radius: 10px;
		border: none;
		background: transparent;
		color: var(--pomelli-on-surface-variant);
		font-size: 13.5px;
		font-weight: 500;
		cursor: pointer;
		transition: background-color 0.16s ease, color 0.16s ease;
	}
	.seg-tab:hover {
		color: #f3f3ee;
	}
	.seg-tab.active {
		background: #2c2e31;
		color: #f3f3ee;
		box-shadow: 0 2px 10px rgba(0, 0, 0, 0.28);
	}
	.pref-banner {
		display: flex;
		align-items: center;
		gap: 18px;
		background: #282a2d;
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 18px;
		padding: 14px 18px;
		margin-bottom: 22px;
	}
	@media (max-width: 640px) {
		.pref-banner {
			flex-wrap: wrap;
		}
	}
	.fan-stage {
		position: relative;
		width: 112px;
		height: 70px;
		flex-shrink: 0;
	}
	.fan-card {
		position: absolute;
		bottom: 2px;
		width: 50px;
		height: 60px;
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
		left: 29px;
		bottom: 5px;
		background-position: 50% 14%;
		transform: rotate(-3deg);
		z-index: 2;
	}
	.fan-3 {
		left: 58px;
		bottom: 6px;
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
	.pref-pill-row {
		margin-top: 7px;
	}
	.pref-btn {
		height: 36px;
		padding: 0 20px;
		flex-shrink: 0;
	}
	.section-head {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 16px;
		margin-bottom: 14px;
		flex-wrap: wrap;
	}
	.section-title {
		margin: 0;
		font-size: 20px;
		font-weight: 500;
		color: #f3f3ee;
	}
	.section-sub {
		margin: 3px 0 0;
		font-size: 12.5px;
		color: var(--pomelli-muted);
	}
	.audit-btn {
		height: 32px;
		font-size: 12px;
		padding: 0 14px;
	}
	.audit-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
		background: #252726;
		border: 1px solid rgba(197, 209, 140, 0.35);
		border-radius: 14px;
		padding: 12px 14px;
		margin-bottom: 14px;
	}
	.audit-chips {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}
	.audit-ms {
		font-family: var(--font-mono);
		font-size: 11.5px;
		color: var(--pomelli-muted);
	}
	.dna-stack {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.hero-dna {
		background: #27292c;
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: 18px;
		padding: 22px 24px;
		transition: border-color 0.16s ease, box-shadow 0.16s ease;
	}
	.hero-dna:focus-within {
		border-color: rgba(197, 209, 140, 0.52);
		box-shadow: 0 0 0 2px rgba(197, 209, 140, 0.14);
	}
	.hero-name {
		width: 100%;
		background: transparent;
		border: none;
		outline: none;
		font-size: 32px;
		font-weight: 500;
		color: #f3f3ee;
		margin-bottom: 6px;
		letter-spacing: -0.015em;
	}
	.url-row {
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--pomelli-on-surface-variant);
	}
	.bare-url {
		background: transparent;
		border: none;
		outline: none;
		color: var(--pomelli-on-surface-variant);
		font-size: 13.5px;
		flex: 1;
		min-width: 0;
	}
	.dna-grid-2 {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 14px;
	}
	.dna-grid-3 {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 14px;
	}
	@media (max-width: 740px) {
		.dna-grid-2,
		.dna-grid-3 {
			grid-template-columns: 1fr;
		}
	}
	.bento-box {
		background: #27292c;
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: 18px;
		padding: 16px 18px;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.lbl {
		font-size: 12px;
		color: var(--pomelli-muted);
		font-weight: 500;
		letter-spacing: 0.01em;
	}
	.meta-hint {
		font-size: 11px;
		color: var(--pomelli-muted);
		opacity: 0.85;
	}
	.logo-row {
		display: flex;
		align-items: center;
		gap: 14px;
	}
	.logo-tile {
		width: 68px;
		height: 68px;
		border-radius: 16px;
		flex-shrink: 0;
		display: grid;
		place-items: center;
		overflow: hidden;
	}
	.logo-tile.has-img {
		background: #f5f5f2;
		padding: 8px;
	}
	.logo-tile.has-img img {
		width: 100%;
		height: 100%;
		object-fit: contain;
	}
	.logo-tile.emblem {
		background: var(--pomelli-primary);
		color: #181c04;
		font-family: var(--font-display);
		font-style: italic;
		font-size: 30px;
		font-weight: 700;
	}
	.logo-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}
	.sr-only-file {
		position: absolute;
		width: 1px;
		height: 1px;
		opacity: 0;
		pointer-events: none;
	}
	.compact-pill {
		height: 30px;
		padding: 0 12px;
		font-size: 12px;
	}
	.text-clear-btn {
		background: none;
		border: none;
		color: var(--pomelli-muted);
		font-size: 12px;
		cursor: pointer;
		padding: 4px 6px;
	}
	.text-clear-btn:hover {
		color: #f08a8a;
	}
	.compact-input {
		padding: 8px 12px;
		font-size: 13px;
		border-radius: 12px;
	}
	.compact-select {
		padding: 7px 10px;
		font-size: 13px;
		border-radius: 11px;
	}
	.bare-area {
		background: #1a1b1d;
		font-size: 13.5px;
		line-height: 1.5;
		resize: vertical;
	}
	.fonts-list {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}
	.font-row {
		display: flex;
		align-items: center;
		gap: 12px;
	}
	.font-specimen {
		font-size: 30px;
		color: var(--pomelli-primary);
		width: 44px;
		text-align: center;
		line-height: 1;
		flex-shrink: 0;
	}
	.font-select-wrap {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 3px;
	}
	.font-role {
		font-size: 10.5px;
		text-transform: uppercase;
		letter-spacing: 0.08em;
		color: var(--pomelli-muted);
	}
	.colors-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 10px;
	}
	.colors-title-group {
		display: flex;
		align-items: center;
		gap: 10px;
		flex-wrap: wrap;
	}
	.swatch-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
		gap: 12px;
	}
	.swatch-card {
		position: relative;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
		background: #1a1b1d;
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 16px;
		padding: 16px 12px 12px;
		text-align: center;
	}
	.swatch-remove {
		position: absolute;
		top: 6px;
		right: 8px;
		background: none;
		border: none;
		color: var(--pomelli-muted);
		font-size: 16px;
		line-height: 1;
		cursor: pointer;
		padding: 2px 4px;
	}
	.swatch-remove:hover {
		color: #f3f3ee;
	}
	.swatch-card .color-dot-wrap {
		width: 52px;
		height: 52px;
		padding: 3px;
	}
	.swatch-name {
		width: 100%;
		background: transparent;
		border: none;
		outline: none;
		text-align: center;
		font-size: 13px;
		font-weight: 600;
		color: #f3f3ee;
	}
	.swatch-hex {
		font-family: var(--font-mono);
		font-size: 11px;
		color: var(--pomelli-on-surface-variant);
		background: rgba(255, 255, 255, 0.05);
		padding: 2px 8px;
		border-radius: 999px;
	}
	.swatch-metrics {
		display: flex;
		flex-direction: column;
		gap: 1px;
		font-size: 10px;
		color: var(--pomelli-muted);
		line-height: 1.35;
	}
	.chips-wrap {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		min-height: 28px;
	}
	.x {
		background: none;
		border: none;
		color: inherit;
		cursor: pointer;
		padding: 0 2px;
		opacity: 0.7;
	}
	.x:hover {
		opacity: 1;
	}
	.field-stack {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
	.cta-list {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}
	.cta-row {
		display: flex;
		align-items: center;
		gap: 8px;
		background: #1a1b1d;
		border-radius: 10px;
		padding: 5px 10px;
	}
	.cta-url {
		flex: 1;
		min-width: 0;
		font-size: 11.5px;
		color: var(--pomelli-muted);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.cta-add-row {
		display: grid;
		grid-template-columns: 0.9fr 1.2fr auto;
		gap: 6px;
		align-items: center;
	}
	.bdna-dock {
		position: sticky;
		bottom: 0;
		z-index: 25;
		width: 100%;
		margin-top: -88px;
		padding: 42px 16px 20px;
	}
	.sticky-actions {
		display: flex;
		justify-content: center;
		align-items: center;
		gap: 10px;
		flex-wrap: wrap;
		pointer-events: auto;
	}
	.save-pill {
		background: #252729;
		border-color: rgba(255, 255, 255, 0.12);
	}
	.mp-body {
		padding: 24px 26px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.mp-head {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 12px;
	}
	.mp-eyebrow {
		display: block;
		font-size: 11.5px;
		color: var(--pomelli-muted);
		margin-bottom: 2px;
	}
	.mp-preview {
		display: flex;
		align-items: center;
		gap: 14px;
		background: #1b1c1e;
		border-radius: 14px;
		padding: 10px 12px;
		border: 1px solid rgba(255, 255, 255, 0.06);
	}
	.mp-preview img {
		width: 88px;
		height: 54px;
		border-radius: 10px;
		object-fit: cover;
		flex-shrink: 0;
	}
	.mp-preview p {
		margin: 0;
		font-size: 12px;
		color: var(--pomelli-on-surface-variant);
		line-height: 1.4;
	}
	.mp-switch {
		justify-content: space-between;
		padding: 8px 12px;
		background: #1b1c1e;
		border-radius: 12px;
	}
	.mp-grid {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 10px;
	}
	.mp-f {
		display: flex;
		flex-direction: column;
		gap: 4px;
		font-size: 12px;
		color: var(--pomelli-on-surface-variant);
	}
	.mp-footer {
		display: flex;
		justify-content: flex-end;
		gap: 10px;
		margin-top: 4px;
	}
</style>
