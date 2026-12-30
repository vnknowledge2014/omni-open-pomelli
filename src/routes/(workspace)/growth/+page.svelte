<script lang="ts">
	import { goto } from '$app/navigation';
	import { appState } from '$lib/client/state.svelte';
	import { pomelliGap } from '$lib/gap/pomelli-client';
	import { INSTALLED_SKILL_PACKS } from '$lib/shared/growth-skills';
	import type {
		AdComplianceResult,
		AdPackResult,
		CroCopyAuditResult,
		GrowthReportRecord,
		SeoGeoAuditResult
	} from '$lib/shared/types';

	type TabId = 'seo' | 'cro' | 'compliance' | 'packs';
	let activeTab = $state<TabId>('seo');

	let reports = $state<GrowthReportRecord[]>([]);
	let loadingReports = $state(false);

	// Tab 1: SEO & GEO Audit
	let seoSource = $state<'website' | 'url'>('website');
	let seoUrl = $state('');
	let runningSeo = $state(false);
	let seoResult = $state<SeoGeoAuditResult | null>(null);
	let seoVerdictText = $state('');

	// Tab 2: CRO & Ad Copy Lab
	let croCopy = $state('');
	let croGoal = $state('Convert visitors to explore signature offerings');
	let runningCro = $state(false);
	let croResult = $state<CroCopyAuditResult | null>(null);
	let adOffer = $state('');
	let runningAdPack = $state(false);
	let adPackResult = $state<AdPackResult | null>(null);

	// Tab 3: AI Ad Compliance
	let compScript = $state('');
	let compCategory = $state('Food & Beverage / Tea');
	let compPlatforms = $state<string[]>(['TikTok Shop', 'Meta', 'YouTube']);
	let compAiVisuals = $state(true);
	let compAiVoice = $state(false);
	let runningComp = $state(false);
	let compResult = $state<AdComplianceResult | null>(null);

	// Tab 4: Skill Packs filter
	let packQuery = $state('');

	const filteredPacks = $derived(
		INSTALLED_SKILL_PACKS.filter((p) => {
			const q = packQuery.trim().toLowerCase();
			if (!q) return true;
			return (
				p.repo.toLowerCase().includes(q) ||
				p.category.toLowerCase().includes(q) ||
				p.description.toLowerCase().includes(q) ||
				p.highlights.some((h) => h.toLowerCase().includes(q))
			);
		})
	);

	async function loadReports() {
		if (!appState.activeBusiness) return;
		loadingReports = true;
		try {
			reports = await pomelliGap.listGrowthReports(appState.activeBusiness.id);
		} finally {
			loadingReports = false;
		}
	}

	$effect(() => {
		const b = appState.activeBusiness;
		if (b) {
			if (!seoUrl) seoUrl = b.url || '';
			if (!croCopy) croCopy = `${b.name} — ${b.tagline}. ${b.overview}`;
			if (!adOffer) adOffer = `Signature ${b.name} experience`;
			if (!compScript) compScript = `Introducing ${b.name}: ${b.tagline}. Crafted with ${b.brandValues.slice(0, 2).join(' and ') || 'care'}.`;
			loadReports();
		}
	});

	async function runSeo(applyToWebsite = false) {
		if (!appState.activeBusiness) return;
		runningSeo = true;
		try {
			const data = (await pomelliGap.runSeoAudit(appState.activeBusiness.id, {
				source: seoSource,
				targetUrl: seoSource === 'url' ? seoUrl : undefined,
				applyToWebsite
			})) as {
				audit: SeoGeoAuditResult;
				report?: GrowthReportRecord;
				updatedWebsiteVersion?: { versionNumber: number } | null;
			};
			seoResult = data.audit;
			seoVerdictText = data.report?.system1Verdict?.verdicts?.priority_fix?.answer
				? `System-1 priority: ${data.report.system1Verdict.verdicts.priority_fix.answer}`
				: '';
			if (applyToWebsite && data.updatedWebsiteVersion) {
				appState.toast(`Saved Website V${data.updatedWebsiteVersion.versionNumber} with SEO & JSON-LD!`);
			} else {
				appState.toast(`SEO & GEO Audit complete (${data.audit.overallScore}/100)`);
			}
			await loadReports();
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'SEO audit failed');
		} finally {
			runningSeo = false;
		}
	}

	async function runCro() {
		if (!appState.activeBusiness || !croCopy.trim()) return;
		runningCro = true;
		try {
			const data = (await pomelliGap.runCroCopy(appState.activeBusiness.id, {
				mode: 'cro',
				copyText: croCopy,
				pageGoal: croGoal
			})) as { audit: CroCopyAuditResult };
			croResult = data.audit;
			appState.toast(`CRO Copy Audit complete (${data.audit.overallScore}/100)`);
			await loadReports();
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'CRO audit failed');
		} finally {
			runningCro = false;
		}
	}

	async function runAdPack() {
		if (!appState.activeBusiness || !adOffer.trim()) return;
		runningAdPack = true;
		try {
			const data = (await pomelliGap.runCroCopy(appState.activeBusiness.id, {
				mode: 'ad-pack',
				offer: adOffer
			})) as { pack: AdPackResult };
			adPackResult = data.pack;
			appState.toast('Generated 4-platform Ad Creative Testing Pack');
			await loadReports();
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'Ad pack generation failed');
		} finally {
			runningAdPack = false;
		}
	}

	function togglePlatform(plat: string) {
		if (compPlatforms.includes(plat)) {
			if (compPlatforms.length > 1) compPlatforms = compPlatforms.filter((p) => p !== plat);
		} else {
			compPlatforms = [...compPlatforms, plat];
		}
	}

	async function runCompliance() {
		if (!appState.activeBusiness || !compScript.trim()) return;
		runningComp = true;
		try {
			const data = (await pomelliGap.runAdCompliance(appState.activeBusiness.id, {
				scriptOrCopy: compScript,
				platforms: compPlatforms,
				category: compCategory,
				usesAiVisuals: compAiVisuals,
				usesAiVoiceOrAvatar: compAiVoice
			})) as { compliance: AdComplianceResult };
			compResult = data.compliance;
			appState.toast(`Compliance check: ${data.compliance.status}`);
			await loadReports();
		} catch (err) {
			appState.toast(err instanceof Error ? err.message : 'Compliance check failed');
		} finally {
			runningComp = false;
		}
	}

	async function deleteReport(id: string) {
		await pomelliGap.deleteGrowthReport(id);
		reports = reports.filter((r) => r.id !== id);
	}

	async function copyText(text: string, label: string) {
		try {
			await navigator.clipboard.writeText(text);
			appState.toast(`Copied ${label}`);
		} catch {
			appState.toast(`Unable to copy ${label}`);
		}
	}

	function openSavedReport(r: GrowthReportRecord) {
		if (r.kind === 'seo-geo') {
			activeTab = 'seo';
			seoResult = r.payload as SeoGeoAuditResult;
		} else if (r.kind === 'cro-copy') {
			activeTab = 'cro';
			croResult = r.payload as CroCopyAuditResult;
		} else if (r.kind === 'ad-pack') {
			activeTab = 'cro';
			adPackResult = r.payload as AdPackResult;
		} else if (r.kind === 'ad-compliance') {
			activeTab = 'compliance';
			compResult = r.payload as AdComplianceResult;
		}
	}
</script>

<div class="page-head">
	<h1 class="pomelli-heading" style="font-size:36px;">Growth &amp; SEO Studio</h1>
	<p class="page-sub">
		Beyond Pomelli: Technical SEO &amp; GEO, Unslop CRO Copy, Multi-Platform Ad Testing &amp; 21-Rule Compliance powered by 4 open skill packs.
	</p>
</div>

<div class="tabs-bar" role="tablist" aria-label="Growth Studio modules">
	<button
		type="button"
		role="tab"
		aria-selected={activeTab === 'seo'}
		class={['tab-pill', activeTab === 'seo' && 'active']}
		onclick={() => (activeTab = 'seo')}
	>
		<span class="material-symbols-outlined" style="font-size:17px;">travel_explore</span>
		SEO &amp; GEO Audit
	</button>
	<button
		type="button"
		role="tab"
		aria-selected={activeTab === 'cro'}
		class={['tab-pill', activeTab === 'cro' && 'active']}
		onclick={() => (activeTab = 'cro')}
	>
		<span class="material-symbols-outlined" style="font-size:17px;">trending_up</span>
		CRO &amp; Ad Copy Lab
	</button>
	<button
		type="button"
		role="tab"
		aria-selected={activeTab === 'compliance'}
		class={['tab-pill', activeTab === 'compliance' && 'active']}
		onclick={() => (activeTab = 'compliance')}
	>
		<span class="material-symbols-outlined" style="font-size:17px;">verified_user</span>
		AI Ad Compliance
	</button>
	<button
		type="button"
		role="tab"
		aria-selected={activeTab === 'packs'}
		class={['tab-pill', activeTab === 'packs' && 'active']}
		onclick={() => (activeTab = 'packs')}
	>
		<span class="material-symbols-outlined" style="font-size:17px;">extension</span>
		Skill Packs (4 Repos)
	</button>
</div>

{#if activeTab === 'seo'}
	<section class="panel-card">
		<div class="panel-head-row">
			<div>
				<h2>Technical SEO, GEO Citability &amp; Unslop Voice Audit</h2>
				<p>Inspects Title, Meta, H1/H2/H3, Canonical, OpenGraph, Image Alt %, JSON-LD Schema, llms.txt &amp; AI cliché markers.</p>
			</div>
			<div class="seg-inline">
				<button type="button" class={['seg-btn', seoSource === 'website' && 'active']} onclick={() => (seoSource = 'website')}>
					Latest Generated Site
				</button>
				<button type="button" class={['seg-btn', seoSource === 'url' && 'active']} onclick={() => (seoSource = 'url')}>
					External URL
				</button>
			</div>
		</div>

		<div class="controls-row">
			{#if seoSource === 'url'}
				<input class="pomelli-input" style="flex:1;" placeholder="https://yourbrand.com" bind:value={seoUrl} />
			{:else}
				<div class="chip chip-lime">Target: Latest Pomelli Website version for {appState.activeBusiness?.name || 'Brand'}</div>
			{/if}
			<button type="button" class="btn-pill btn-primary" onclick={() => runSeo(false)} disabled={runningSeo}>
				{#if runningSeo}<span class="spinner"></span>{/if}
				<span class="material-symbols-outlined" style="font-size:17px;">search_check</span>
				Run SEO &amp; GEO Audit
			</button>
			<button type="button" class="btn-pill btn-olive" onclick={() => runSeo(true)} disabled={runningSeo}>
				<span class="material-symbols-outlined" style="font-size:17px;">auto_fix_high</span>
				Inject SEO &amp; Schema into Website
			</button>
		</div>
	</section>

	{#if seoResult}
		<div class="score-grid">
			<div class="score-card primary">
				<div class="score-num">{seoResult.overallScore}<span>/100</span></div>
				<div class="score-lbl">Overall Readiness</div>
				{#if seoVerdictText}<div class="chip chip-lime" style="margin-top:8px; font-size:11px;">{seoVerdictText}</div>{/if}
			</div>
			<div class="score-card">
				<div class="score-num">{seoResult.technicalSeoScore}</div>
				<div class="score-lbl">Technical SEO</div>
				<div class="bar"><span style="width:{seoResult.technicalSeoScore}%;"></span></div>
			</div>
			<div class="score-card">
				<div class="score-num">{seoResult.geoCitabilityScore}</div>
				<div class="score-lbl">GEO / AI Search</div>
				<div class="bar"><span style="width:{seoResult.geoCitabilityScore}%;"></span></div>
			</div>
			<div class="score-card">
				<div class="score-num">{seoResult.unslopVoiceScore}</div>
				<div class="score-lbl">Unslop Human Voice</div>
				<div class="bar"><span style="width:{seoResult.unslopVoiceScore}%;"></span></div>
			</div>
		</div>

		<section class="panel-card">
			<h3 class="sub-head">Check Diagnostics ({seoResult.checks.length} checks · {seoResult.metrics.wordCount} words · {seoResult.metrics.altCoveragePct}% alt coverage)</h3>
			<div class="checks-list">
				{#each seoResult.checks as ck (ck.id)}
					<div class="check-row">
						<span class={['ck-dot', ck.status]}></span>
						<div style="flex:1; min-width:0;">
							<div class="ck-top">
								<strong>{ck.title}</strong>
								<span class="chip" style="font-size:10.5px; padding:2px 8px;">{ck.category}</span>
								<span class="ck-val">{ck.value}</span>
							</div>
							<p>{ck.recommendation}</p>
						</div>
					</div>
				{/each}
			</div>
		</section>

		<div class="two-col">
			<section class="panel-card">
				<div class="code-head">
					<h3>Generated JSON-LD Schema</h3>
					<button type="button" class="btn-pill btn-ghost" style="height:30px; font-size:12px;" onclick={() => seoResult && copyText(JSON.stringify(seoResult.jsonLd, null, 2), 'JSON-LD')}>
						Copy JSON-LD
					</button>
				</div>
				<pre class="code-box">{JSON.stringify(seoResult.jsonLd, null, 2)}</pre>
			</section>

			<section class="panel-card">
				<div class="code-head">
					<h3>Generated <code>llms.txt</code></h3>
					<button type="button" class="btn-pill btn-ghost" style="height:30px; font-size:12px;" onclick={() => seoResult && copyText(seoResult.llmsTxt, 'llms.txt')}>
						Copy llms.txt
					</button>
				</div>
				<pre class="code-box">{seoResult.llmsTxt}</pre>
			</section>
		</div>
	{/if}
{:else if activeTab === 'cro'}
	<div class="two-col">
		<section class="panel-card">
			<h2>CRO &amp; Anti-Slop Copy Audit</h2>
			<p>Scores clarity, headline strength &amp; AI tells (<code>coreyhaines31/marketingskills</code> + <code>Illyism/unslop-seo</code>).</p>
			<label class="field">
				<span>Page Goal</span>
				<input class="pomelli-input" bind:value={croGoal} />
			</label>
			<label class="field">
				<span>Copy to Audit</span>
				<textarea class="pomelli-textarea" rows="5" bind:value={croCopy}></textarea>
			</label>
			<button type="button" class="btn-pill btn-primary" style="align-self:flex-start;" onclick={runCro} disabled={runningCro}>
				{#if runningCro}<span class="spinner"></span>{/if}
				Audit &amp; Rewrite Copy
			</button>

			{#if croResult}
				<div class="mini-scores">
					<span class="chip chip-lime">Overall {croResult.overallScore}/100</span>
					<span class="chip">Headline {croResult.headlineScore}</span>
					<span class="chip">Clarity {croResult.clarityScore}</span>
					<span class="chip">Unslop {croResult.unslopScore}</span>
				</div>
				<div class="rewrite-box">
					<span class="chip chip-success" style="margin-bottom:8px;">Recommended Rewrite</span>
					<div class="rw-head">{croResult.rewrittenHero.headline}</div>
					<p>{croResult.rewrittenHero.subheadline}</p>
					<div style="display:flex; gap:10px; align-items:center; flex-wrap:wrap;">
						<span class="btn-pill btn-primary" style="height:32px; font-size:12px; cursor:default;">{croResult.rewrittenHero.cta}</span>
						<span style="font-size:12px; color:var(--pomelli-muted);">{croResult.rewrittenHero.rationale}</span>
					</div>
				</div>
				<div class="ab-list">
					{#each croResult.abTests as t (t.name)}
						<div class="ab-card">
							<strong>{t.name}</strong>
							<div class="ab-meta">{t.metric} · {t.liftTarget}</div>
							<div><span>A:</span> {t.variantA}</div>
							<div><span>B:</span> {t.variantB}</div>
						</div>
					{/each}
				</div>
			{/if}
		</section>

		<section class="panel-card">
			<h2>Multi-Platform Ad Testing Pack</h2>
			<p>Generates 4 distinct test hypotheses for Meta, Google Search, LinkedIn &amp; TikTok.</p>
			<label class="field">
				<span>Offer / Campaign Focus</span>
				<input class="pomelli-input" bind:value={adOffer} placeholder="e.g. First-harvest ceremonial matcha tin ($42)" />
			</label>
			<button type="button" class="btn-pill btn-olive" style="align-self:flex-start;" onclick={runAdPack} disabled={runningAdPack}>
				{#if runningAdPack}<span class="spinner"></span>{/if}
				<span class="material-symbols-outlined" style="font-size:17px;">science</span>
				Generate 4-Platform Ad Pack
			</button>

			{#if adPackResult}
				<div class="ad-grid">
					{#each adPackResult.ads as ad (ad.platform + ad.angle)}
						<article class="ad-card">
							<div class="ad-top">
								<span class="chip chip-lime" style="font-size:11px; padding:2px 9px;">{ad.platform}</span>
								<span class="ad-angle">{ad.angle}</span>
							</div>
							<h3>{ad.headline}</h3>
							<p>{ad.primaryText}</p>
							<div class="ad-hyp">
								<strong>Hypothesis:</strong> {ad.hypothesis} ({ad.expectedDirection} {ad.metric})
							</div>
							<button type="button" class="btn-pill btn-ghost" style="height:28px; font-size:11.5px; align-self:flex-start;" onclick={() => copyText(`${ad.headline}\n${ad.primaryText}\nCTA: ${ad.cta}`, `${ad.platform} Ad`)}>
								Copy Ad ({ad.cta})
							</button>
						</article>
					{/each}
				</div>
			{/if}
		</section>
	</div>
{:else if activeTab === 'compliance'}
	<section class="panel-card">
		<h2>AI Ad Compliance Pre-Flight (TikTok Shop · Meta · YouTube · FTC · NY · EU AI Act)</h2>
		<p>Deterministic rulebook adapted from <code>vargHQ/skills/ai-ad-compliance-check</code> paired with System-1 claim safety check.</p>

		<div class="two-col" style="margin-top:14px;">
			<div>
				<label class="field">
					<span>Ad Script, Caption or Video Narration</span>
					<textarea class="pomelli-textarea" rows="6" bind:value={compScript} placeholder="Paste spoken script, overlay copy, or caption..."></textarea>
				</label>
				<label class="field">
					<span>Product Category</span>
					<input class="pomelli-input" bind:value={compCategory} placeholder="Food & Beverage / Skincare / Supplements / Apparel" />
				</label>
			</div>
			<div style="display:flex; flex-direction:column; gap:12px;">
				<div>
					<div class="field-lbl">Target Platforms</div>
					<div class="plat-chips">
						{#each ['TikTok Shop', 'Meta', 'YouTube'] as plat (plat)}
							<button type="button" class={['plat-chip', compPlatforms.includes(plat) && 'active']} onclick={() => togglePlatform(plat)}>
								{plat}
							</button>
						{/each}
					</div>
				</div>
				<label class="gm3-switch">
					<input type="checkbox" role="switch" bind:checked={compAiVisuals} />
					<span class="gm3-switch-track"><span class="gm3-switch-thumb"></span></span>
					<span>Uses AI-generated visuals / studio composites</span>
				</label>
				<label class="gm3-switch">
					<input type="checkbox" role="switch" bind:checked={compAiVoice} />
					<span class="gm3-switch-track"><span class="gm3-switch-thumb"></span></span>
					<span>Uses synthetic voice or AI avatar presenter</span>
				</label>
				<button type="button" class="btn-pill btn-primary" style="align-self:flex-start; margin-top:6px;" onclick={runCompliance} disabled={runningComp}>
					{#if runningComp}<span class="spinner"></span>{/if}
					<span class="material-symbols-outlined" style="font-size:17px;">shield</span>
					Run Pre-Flight Compliance Check
				</button>
			</div>
		</div>
	</section>

	{#if compResult}
		<section class="panel-card">
			<div class="comp-header">
				<span class={['comp-badge', compResult.status]}>
					{compResult.status}
				</span>
				<strong>Score: {compResult.score}/100</strong>
				<span style="font-size:12px; color:var(--pomelli-muted);">{compResult.platforms.join(' · ')}</span>
			</div>

			{#if compResult.findings.length === 0}
				<div class="chip chip-success" style="margin-bottom:14px;">No policy violations detected in copy. Review required platform AI disclosures below.</div>
			{:else}
				<div class="checks-list" style="margin-bottom:14px;">
					{#each compResult.findings as f (f.ruleId)}
						<div class="check-row">
							<span class={['status-pill', f.severity]}>{f.severity}</span>
							<div style="flex:1;">
								<strong>{f.title}</strong> <span class="ck-val">· {f.platform} ({f.source})</span>
								<p>{f.finding} <strong>Fix:</strong> {f.rewriteSuggestion}</p>
							</div>
						</div>
					{/each}
				</div>
			{/if}

			{#if compResult.requiredDisclosures.length}
				<h3 class="sub-head">Required Platform AI Disclosures</h3>
				<div class="disc-grid">
					{#each compResult.requiredDisclosures as d (d.platform)}
						<div class="disc-card">
							<strong>{d.platform}</strong>
							<div class="chip chip-lime" style="font-size:11px; margin:6px 0;">{d.label}</div>
							<p>{d.reason}</p>
						</div>
					{/each}
				</div>
			{/if}
			<p class="disclaimer">{compResult.disclaimer}</p>
		</section>
	{/if}
{:else}
	<section class="panel-card">
		<div class="panel-head-row">
			<div>
				<h2>Integrated Growth, SEO &amp; Video Skill Packs</h2>
				<p>4 curated open-source repositories integrated natively into Pomelli Open workflows.</p>
			</div>
			<input class="pomelli-input" style="max-width:260px;" placeholder="Filter skills (e.g. SEO, TikTok, Remotion)" bind:value={packQuery} />
		</div>
		<div class="packs-grid">
			{#each filteredPacks as pack (pack.id)}
				<article class="pack-card">
					<div class="pack-top">
						<div>
							<span class="chip chip-lime" style="font-size:11px; padding:2px 9px;">{pack.category}</span>
							<h3>{pack.repo}</h3>
						</div>
						<a href={pack.url} target="_blank" rel="noreferrer" class="chip star-chip">★ {pack.stars}</a>
					</div>
					<p>{pack.description}</p>
					<ul>
						{#each pack.highlights as h (h)}
							<li>{h}</li>
						{/each}
					</ul>
					<div class="pack-links">
						{#each pack.integratedIn as link (link.label)}
							<button type="button" class="btn-pill btn-olive" style="height:32px; font-size:12px;" onclick={() => goto(link.route)}>
								{link.label}
							</button>
						{/each}
					</div>
				</article>
			{/each}
		</div>
	</section>
{/if}

{#if reports.length}
	<section class="panel-card" style="margin-top:20px;">
		<h3 class="sub-head">Saved Growth Reports ({reports.length})</h3>
		<div class="history-list">
			{#each reports as r (r.id)}
				<div class="hist-row">
					<button type="button" class="hist-main" onclick={() => openSavedReport(r)}>
						<span class="chip" style="font-size:10.5px; padding:2px 8px;">{r.kind}</span>
						<strong>{r.title}</strong>
						<span class="hist-score">{r.score}/100</span>
						<span class="hist-date">{r.createdAt.slice(0, 10)}</span>
					</button>
					<button type="button" class="btn-icon" aria-label="Delete report" onclick={() => deleteReport(r.id)}>
						<span class="material-symbols-outlined" style="font-size:17px;">delete</span>
					</button>
				</div>
			{/each}
		</div>
	</section>
{:else if loadingReports}
	<div style="margin-top:16px; color:var(--pomelli-muted); font-size:13px;">Loading saved reports...</div>
{/if}

<style>
	.page-head { text-align: center; padding: 14px 0 20px; }
	.page-sub { color: var(--pomelli-on-surface-variant); margin: 6px auto 0; max-width: 680px; }
	.tabs-bar { display: flex; justify-content: center; gap: 8px; flex-wrap: wrap; margin-bottom: 22px; }
	.tab-pill {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		padding: 9px 18px;
		border-radius: 999px;
		border: 1px solid rgba(255, 255, 255, 0.1);
		background: #1b1c1d;
		color: var(--pomelli-on-surface-variant);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
	}
	.tab-pill.active {
		background: var(--pomelli-primary);
		color: #181c04;
		border-color: var(--pomelli-primary);
		font-weight: 600;
	}
	.panel-card {
		background: #1d1f21;
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 20px;
		padding: 22px;
		margin-bottom: 16px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.panel-card h2 { margin: 0; font-size: 19px; color: #f3f3ee; }
	.panel-card p { margin: 4px 0 0; font-size: 13px; color: var(--pomelli-on-surface-variant); }
	.panel-head-row { display: flex; justify-content: space-between; align-items: flex-start; gap: 14px; flex-wrap: wrap; }
	.seg-inline { display: inline-flex; background: #141516; border-radius: 999px; padding: 3px; border: 1px solid rgba(255, 255, 255, 0.08); }
	.seg-btn { border: none; background: transparent; color: var(--pomelli-on-surface-variant); padding: 6px 14px; border-radius: 999px; font-size: 12.5px; cursor: pointer; }
	.seg-btn.active { background: #2d302c; color: var(--pomelli-primary); font-weight: 600; }
	.controls-row { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
	.score-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 12px; margin-bottom: 16px; }
	.score-card { background: #1a1b1c; border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 18px; padding: 18px; }
	.score-card.primary { border-color: rgba(197, 209, 140, 0.45); background: #21251b; }
	.score-num { font-family: var(--font-display); font-style: italic; font-size: 36px; line-height: 1; color: var(--pomelli-primary); }
	.score-num span { font-size: 16px; color: var(--pomelli-muted); }
	.score-lbl { font-size: 12.5px; color: var(--pomelli-on-surface-variant); margin-top: 6px; }
	.bar { height: 5px; border-radius: 999px; background: rgba(255, 255, 255, 0.08); margin-top: 10px; overflow: hidden; }
	.bar span { display: block; height: 100%; background: var(--pomelli-primary); border-radius: 999px; }
	.sub-head { margin: 0; font-size: 14.5px; color: #f3f3ee; }
	.checks-list { display: flex; flex-direction: column; gap: 8px; }
	.check-row { display: flex; align-items: flex-start; gap: 12px; padding: 12px 14px; border-radius: 12px; background: #151617; border: 1px solid rgba(255, 255, 255, 0.06); }
	.ck-dot { width: 10px; height: 10px; border-radius: 50%; margin-top: 5px; flex-shrink: 0; }
	.ck-dot.pass { background: #52c48c; }
	.ck-dot.warning { background: #e6b85c; }
	.ck-dot.critical { background: #eb5757; }
	.ck-top { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
	.ck-val { font-size: 12px; color: var(--pomelli-primary); font-family: var(--font-mono); }
	.two-col { display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 16px; }
	.code-head { display: flex; justify-content: space-between; align-items: center; }
	.code-head h3 { margin: 0; font-size: 15px; }
	.code-box { margin: 0; background: #121314; border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 12px; padding: 14px; font-family: var(--font-mono); font-size: 11.5px; line-height: 1.5; max-height: 290px; overflow: auto; white-space: pre-wrap; color: #dce3c6; }
	.field { display: flex; flex-direction: column; gap: 6px; font-size: 12.5px; color: var(--pomelli-on-surface-variant); }
	.field-lbl { font-size: 12.5px; color: var(--pomelli-on-surface-variant); margin-bottom: 6px; }
	.mini-scores { display: flex; gap: 6px; flex-wrap: wrap; }
	.rewrite-box { background: #161816; border: 1px solid rgba(82, 196, 140, 0.3); border-radius: 14px; padding: 14px; }
	.rw-head { font-family: var(--font-display); font-style: italic; font-size: 22px; color: #f5f5f0; }
	.ab-list { display: flex; flex-direction: column; gap: 8px; }
	.ab-card { background: #151617; border-radius: 12px; padding: 12px; font-size: 12.5px; border: 1px solid rgba(255, 255, 255, 0.06); }
	.ab-meta { font-size: 11px; color: var(--pomelli-primary); margin: 2px 0 6px; }
	.ad-grid { display: grid; grid-template-columns: 1fr; gap: 10px; }
	.ad-card { background: #151617; border-radius: 14px; padding: 14px; border: 1px solid rgba(255, 255, 255, 0.08); display: flex; flex-direction: column; gap: 8px; }
	.ad-top { display: flex; justify-content: space-between; align-items: center; }
	.ad-angle { font-size: 11.5px; color: var(--pomelli-muted); }
	.ad-card h3 { margin: 0; font-size: 15px; color: #f3f3ee; }
	.ad-hyp { font-size: 12px; color: var(--pomelli-on-surface-variant); }
	.plat-chips { display: flex; gap: 8px; flex-wrap: wrap; }
	.plat-chip { padding: 7px 14px; border-radius: 999px; background: #141516; border: 1px solid rgba(255, 255, 255, 0.14); color: var(--pomelli-on-surface-variant); font-size: 12.5px; cursor: pointer; }
	.plat-chip.active { background: var(--pomelli-secondary-container); color: var(--pomelli-primary); border-color: rgba(197, 209, 140, 0.45); font-weight: 600; }
	.comp-header { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; }
	.comp-badge { padding: 5px 14px; border-radius: 999px; font-weight: 700; font-size: 12.5px; letter-spacing: 0.06em; }
	.comp-badge.PASS { background: rgba(82, 196, 140, 0.2); color: #7ee3b1; }
	.comp-badge.FIX { background: rgba(230, 184, 92, 0.22); color: #f3cf7c; }
	.comp-badge.BLOCK { background: rgba(235, 87, 87, 0.22); color: #ff9c9c; }
	.status-pill { padding: 2px 8px; border-radius: 999px; font-size: 10.5px; font-weight: 700; flex-shrink: 0; margin-top: 2px; }
	.status-pill.BLOCK { background: rgba(235, 87, 87, 0.22); color: #ff9c9c; }
	.status-pill.FIX { background: rgba(230, 184, 92, 0.22); color: #f3cf7c; }
	.disc-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 10px; }
	.disc-card { background: #151617; border-radius: 12px; padding: 12px; border: 1px solid rgba(255, 255, 255, 0.08); }
	.disclaimer { font-size: 11.5px; color: var(--pomelli-muted); margin-top: 4px; }
	.packs-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; }
	@media (max-width: 820px) { .packs-grid { grid-template-columns: 1fr; } }
	.star-chip { font-size: 11.5px; white-space: nowrap; flex-shrink: 0; }
	.pack-card { background: #161718; border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 16px; padding: 18px; display: flex; flex-direction: column; gap: 10px; }
	.pack-top { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; }
	.pack-card h3 { margin: 8px 0 0; font-size: 15.5px; color: #f3f3ee; }
	.pack-card ul { margin: 0; padding-left: 18px; font-size: 12.5px; color: var(--pomelli-on-surface-variant); display: flex; flex-direction: column; gap: 4px; }
	.pack-links { display: flex; gap: 8px; flex-wrap: wrap; margin-top: auto; padding-top: 6px; }
	.history-list { display: flex; flex-direction: column; gap: 6px; }
	.hist-row { display: flex; align-items: center; gap: 6px; background: #151617; border-radius: 12px; padding: 6px 10px; border: 1px solid rgba(255, 255, 255, 0.06); }
	.hist-main { flex: 1; display: flex; align-items: center; gap: 10px; background: none; border: none; color: inherit; cursor: pointer; text-align: left; min-width: 0; flex-wrap: wrap; }
	.hist-score { font-family: var(--font-mono); font-size: 12px; color: var(--pomelli-primary); margin-left: auto; }
	.hist-date { font-size: 11.5px; color: var(--pomelli-muted); }
</style>
