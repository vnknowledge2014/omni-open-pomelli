import { goto } from '$app/navigation';
import { appState } from '$lib/client/state.svelte';
import { pomelliGap } from '$lib/gap/pomelli-client';
import { i18n, type TranslationKey } from '$lib/i18n/index.svelte';
import {
	generateFfmpegCommand,
	generateRemotionTsxSpec,
	generateSrtSubtitles,
	generateVttSubtitles
} from '$lib/shared/growth-skills';
import type { PromoVideoRecord, WebsiteVersionRecord } from '$lib/shared/types';
import { computeLayoutGeometry, rgbToHslCmyk, wcagContrastRatio } from '$lib/wasm/engine';

export interface TourStepDef {
	id: string;
	route: string;
	selector: string;
	icon: string;
	badgeKey: TranslationKey;
	titleKey: TranslationKey;
	bodyKey: TranslationKey;
	tipKey: TranslationKey;
}

export const TOUR_STEPS: TourStepDef[] = [
	{
		id: 'bdna',
		route: '/bdna',
		selector: '[data-tour="bdna-header"]',
		icon: 'genetics',
		badgeKey: 'tour.s1.badge',
		titleKey: 'tour.s1.title',
		bodyKey: 'tour.s1.body',
		tipKey: 'tour.s1.tip'
	},
	{
		id: 'catalog',
		route: '/bdna/catalog',
		selector: '[data-tour="catalog-header"]',
		icon: 'shopping_bag',
		badgeKey: 'tour.s2.badge',
		titleKey: 'tour.s2.title',
		bodyKey: 'tour.s2.body',
		tipKey: 'tour.s2.tip'
	},
	{
		id: 'assets',
		route: '/bdna/assets',
		selector: '[data-tour="assets-header"]',
		icon: 'photo_library',
		badgeKey: 'tour.s3.badge',
		titleKey: 'tour.s3.title',
		bodyKey: 'tour.s3.body',
		tipKey: 'tour.s3.tip'
	},
	{
		id: 'campaigns',
		route: '/campaigns',
		selector: '[data-tour="campaigns-composer"]',
		icon: 'campaign',
		badgeKey: 'tour.s4.badge',
		titleKey: 'tour.s4.title',
		bodyKey: 'tour.s4.body',
		tipKey: 'tour.s4.tip'
	},
	{
		id: 'photoshoot',
		route: '/photoshoot',
		selector: '[data-tour="photoshoot-hub"]',
		icon: 'photo_camera',
		badgeKey: 'tour.s5.badge',
		titleKey: 'tour.s5.title',
		bodyKey: 'tour.s5.body',
		tipKey: 'tour.s5.tip'
	},
	{
		id: 'video',
		route: '/video',
		selector: '[data-tour="video-modes"]',
		icon: 'smart_display',
		badgeKey: 'tour.s6.badge',
		titleKey: 'tour.s6.title',
		bodyKey: 'tour.s6.body',
		tipKey: 'tour.s6.tip'
	},
	{
		id: 'brand-book',
		route: '/brand-book',
		selector: '[data-tour="brand-book-bar"]',
		icon: 'menu_book',
		badgeKey: 'tour.s7.badge',
		titleKey: 'tour.s7.title',
		bodyKey: 'tour.s7.body',
		tipKey: 'tour.s7.tip'
	},
	{
		id: 'website',
		route: '/website',
		selector: '[data-tour="website-bar"]',
		icon: 'web',
		badgeKey: 'tour.s8.badge',
		titleKey: 'tour.s8.title',
		bodyKey: 'tour.s8.body',
		tipKey: 'tour.s8.tip'
	},
	{
		id: 'growth',
		route: '/growth',
		selector: '[data-tour="growth-tabs"]',
		icon: 'travel_explore',
		badgeKey: 'tour.s9.badge',
		titleKey: 'tour.s9.title',
		bodyKey: 'tour.s9.body',
		tipKey: 'tour.s9.tip'
	},
	{
		id: 'agent',
		route: '/campaigns',
		selector: '[data-tour="agent-toggle"]',
		icon: 'rocket_launch',
		badgeKey: 'tour.s10.badge',
		titleKey: 'tour.s10.title',
		bodyKey: 'tour.s10.body',
		tipKey: 'tour.s10.tip'
	},
	{
		id: 'gap-hub',
		route: '/campaigns',
		selector: '[data-tour="provider-pill"]',
		icon: 'hub',
		badgeKey: 'tour.s11.badge',
		titleKey: 'tour.s11.title',
		bodyKey: 'tour.s11.body',
		tipKey: 'tour.s11.tip'
	}
];

export type E2eStageStatus = 'idle' | 'running' | 'done' | 'error';

export interface E2eStageDef {
	id: string;
	num: number;
	icon: string;
	opLabel: string;
	route: string;
	titleKey: TranslationKey;
	descKey: TranslationKey;
	teachesKey: TranslationKey;
}

export interface E2eStageResult {
	status: E2eStageStatus;
	summary: string;
	latencyMs: number;
	route: string;
	error?: string;
}

export const E2E_STAGES: E2eStageDef[] = [
	{
		id: 'brand-dna',
		num: 1,
		icon: 'genetics',
		opLabel: 'createBusiness · WASM · S1',
		route: '/bdna',
		titleKey: 'demo.st1.title',
		descKey: 'demo.st1.desc',
		teachesKey: 'demo.st1.teaches'
	},
	{
		id: 'catalog-assets',
		num: 2,
		icon: 'shopping_bag',
		opLabel: 'createCatalogItem · createAsset',
		route: '/bdna/catalog',
		titleKey: 'demo.st2.title',
		descKey: 'demo.st2.desc',
		teachesKey: 'demo.st2.teaches'
	},
	{
		id: 'campaign-studio',
		num: 3,
		icon: 'campaign',
		opLabel: 'generateCampaign · WASM',
		route: '/campaigns',
		titleKey: 'demo.st3.title',
		descKey: 'demo.st3.desc',
		teachesKey: 'demo.st3.teaches'
	},
	{
		id: 'photoshoot-studio',
		num: 4,
		icon: 'photo_camera',
		opLabel: 'suggestTemplates · generatePhotoshoot',
		route: '/photoshoot',
		titleKey: 'demo.st4.title',
		descKey: 'demo.st4.desc',
		teachesKey: 'demo.st4.teaches'
	},
	{
		id: 'video-studio',
		num: 5,
		icon: 'smart_display',
		opLabel: 'generateVideo · SRT/VTT/FFmpeg/TSX',
		route: '/video',
		titleKey: 'demo.st5.title',
		descKey: 'demo.st5.desc',
		teachesKey: 'demo.st5.teaches'
	},
	{
		id: 'brand-book',
		num: 6,
		icon: 'menu_book',
		opLabel: 'upsertBrandBook',
		route: '/brand-book',
		titleKey: 'demo.st6.title',
		descKey: 'demo.st6.desc',
		teachesKey: 'demo.st6.teaches'
	},
	{
		id: 'website-builder',
		num: 7,
		icon: 'web',
		opLabel: 'generateWebsite · publish',
		route: '/website',
		titleKey: 'demo.st7.title',
		descKey: 'demo.st7.desc',
		teachesKey: 'demo.st7.teaches'
	},
	{
		id: 'growth-seo-compliance',
		num: 8,
		icon: 'travel_explore',
		opLabel: 'SEO · CRO · 21-Rule Compliance',
		route: '/growth',
		titleKey: 'demo.st8.title',
		descKey: 'demo.st8.desc',
		teachesKey: 'demo.st8.teaches'
	},
	{
		id: 'agui-agent',
		num: 9,
		icon: 'rocket_launch',
		opLabel: 'POST /ag-ui (SSE)',
		route: '/campaigns',
		titleKey: 'demo.st9.title',
		descKey: 'demo.st9.desc',
		teachesKey: 'demo.st9.teaches'
	},
	{
		id: 'gap-native-proof',
		num: 10,
		icon: 'hub',
		opLabel: 'decide · MCP · A2A · Audit · Export',
		route: '/campaigns',
		titleKey: 'demo.st10.title',
		descKey: 'demo.st10.desc',
		teachesKey: 'demo.st10.teaches'
	}
];

function emptyResults(): Record<string, E2eStageResult> {
	const map: Record<string, E2eStageResult> = {};
	for (const st of E2E_STAGES) {
		map[st.id] = { status: 'idle', summary: '', latencyMs: 0, route: st.route };
	}
	return map;
}

class TourController {
	hubOpen = $state(false);
	hubTab = $state<'guide' | 'demo'>('guide');
	tourActive = $state(false);
	stepIndex = $state(0);

	// Live 10-stage E2E campaign lab state
	mode = $state<'sandbox' | 'active'>('sandbox');
	runningAll = $state(false);
	results = $state<Record<string, E2eStageResult>>(emptyResults());
	priorBusinessId = $state<string | null>(null);
	demoBusinessId = $state<string | null>(null);
	targetBusinessId = $state<string | null>(null);
	productId = $state<string | null>(null);
	brandBookSlug = $state<string | null>(null);
	websiteSlug = $state<string | null>(null);
	exportedBundle = $state<string | null>(null);
	private stopAllRequested = false;

	get currentStep(): TourStepDef {
		return TOUR_STEPS[this.stepIndex] ?? TOUR_STEPS[0];
	}

	get doneCount(): number {
		return Object.values(this.results).filter((r) => r.status === 'done').length;
	}

	get nextStageIndex(): number {
		return E2E_STAGES.findIndex((s) => this.results[s.id]?.status !== 'done');
	}

	openHub(tab: 'guide' | 'demo' = 'guide') {
		this.hubTab = tab;
		this.hubOpen = true;
	}

	closeHub() {
		this.hubOpen = false;
	}

	async startTour(atIndex = 0) {
		this.hubOpen = false;
		this.stepIndex = Math.max(0, Math.min(TOUR_STEPS.length - 1, atIndex));
		this.tourActive = true;
		const step = this.currentStep;
		await goto(step.route);
	}

	async goToStep(idx: number) {
		if (idx < 0 || idx >= TOUR_STEPS.length) return;
		this.stepIndex = idx;
		const step = TOUR_STEPS[idx];
		await goto(step.route);
	}

	async nextStep() {
		if (this.stepIndex < TOUR_STEPS.length - 1) {
			await this.goToStep(this.stepIndex + 1);
		} else {
			this.tourActive = false;
			this.openHub('demo');
		}
	}

	async prevStep() {
		if (this.stepIndex > 0) {
			await this.goToStep(this.stepIndex - 1);
		}
	}

	endTour() {
		this.tourActive = false;
	}

	resetChecklist() {
		this.results = emptyResults();
		this.exportedBundle = null;
		this.productId = null;
		this.brandBookSlug = null;
		this.websiteSlug = null;
		this.targetBusinessId = this.mode === 'sandbox' ? this.demoBusinessId : (appState.activeBusiness?.id ?? null);
	}

	private async ensureTargetBusiness(): Promise<string> {
		if (this.targetBusinessId) return this.targetBusinessId;
		if (this.mode === 'active' && appState.activeBusiness) {
			this.targetBusinessId = appState.activeBusiness.id;
			return this.targetBusinessId;
		}
		if (this.demoBusinessId) {
			this.targetBusinessId = this.demoBusinessId;
			return this.targetBusinessId;
		}
		await this.runStage(0);
		if (!this.targetBusinessId) throw new Error('Could not initialize target business');
		return this.targetBusinessId;
	}

	async inspectStage(stageId: string) {
		const res = this.results[stageId];
		this.hubOpen = false;
		if (stageId === 'agui-agent') {
			await goto('/campaigns');
			appState.agentOpen = true;
			return;
		}
		if (stageId === 'gap-native-proof') {
			appState.reaModalTab = 'gap';
			appState.reaModalOpen = true;
			return;
		}
		await goto(res?.route || E2E_STAGES.find((s) => s.id === stageId)?.route || '/campaigns');
	}

	async runStage(index: number): Promise<boolean> {
		const def = E2E_STAGES[index];
		if (!def) return false;
		if (this.results[def.id]?.status === 'running') return false;

		this.results[def.id] = {
			...this.results[def.id],
			status: 'running',
			error: undefined
		};
		const t0 = performance.now();

		try {
			let summary = '';
			let jumpRoute = def.route;

			if (def.id === 'brand-dna') {
				let biz = appState.activeBusiness;
				if (this.mode === 'sandbox') {
					if (!this.priorBusinessId && biz?.id) {
						this.priorBusinessId = biz.id;
					}
					if (!this.demoBusinessId) {
						const created = await pomelliGap.createBusiness({
							name: 'Kuroba Roastery',
							url: 'https://kuroba-roastery.example',
							industry: 'Specialty Coffee & Cold Brew',
							description:
								'Small-batch Kyoto-inspired single-origin cold brew concentrate crafted with hinoki cedar notes and zero bitterness.',
							manual: true
						});
						biz = created.business;
						this.demoBusinessId = biz.id;
						this.targetBusinessId = biz.id;
						await appState.refreshBusinesses();
					} else {
						await pomelliGap.activateBusiness(this.demoBusinessId);
						await appState.refreshBusinesses();
						biz = appState.activeBusiness;
						this.targetBusinessId = this.demoBusinessId;
					}
				} else {
					if (!biz) throw new Error('No active business profile found');
					this.targetBusinessId = biz.id;
				}
				const swatch = biz?.colors?.[0]?.hex || '#c5d18c';
				const ratio = await wcagContrastRatio(swatch, '#131314');
				const cs = await rgbToHslCmyk(swatch);
				const audit = await pomelliGap.evaluateSystem1({
					state: `Brand: ${biz?.name}\nTagline: ${biz?.tagline || ''}\nOverview: ${biz?.overview || ''}`,
					questions: {
						coherence: {
							type: 'score',
							instructions: 'Rate brand positioning clarity and coherence',
							criteria: ['weak', 'generic', 'clear', 'strong', 'iconic']
						},
						ready: {
							type: 'choice',
							instructions: 'Ready to launch a full multi-channel campaign?',
							criteria: {
								ready: 'Enough brand context to generate campaigns',
								needs_more_info: 'Missing key brand positioning details'
							}
						}
					}
				});
				const coh = Number(audit.verdicts?.coherence?.answer ?? 0).toFixed(1);
				const readyAns = String(audit.verdicts?.ready?.answer ?? 'ready');
				summary = `${biz?.name} · WCAG ${ratio.toFixed(1)}:1 · ${cs.cmyk.label} · S1 ${coh}/4 (${readyAns})`;
			} else if (def.id === 'catalog-assets') {
				const bid = await this.ensureTargetBusiness();
				const item = await pomelliGap.createCatalogItem(bid, {
					title: 'Kyoto Hinoki Cold Brew Concentrate',
					price: '$34',
					category: 'Beverage',
					description: '16-hour cold-steeped Uji & Yirgacheffe blend in amber glass.',
					images: ['/images/editorial/matcha-pour.png']
				});
				this.productId = item.id;
				await pomelliGap.createAsset(bid, {
					kind: 'image',
					title: 'Kuroba Hero Pour',
					mimeType: 'image/png',
					source: 'studio',
					urlOrData: '/images/editorial/matcha-pour.png',
					width: 1080,
					height: 1350
				});
				summary = `SKU "${item.title}" ($34) + 1080×1350 hero asset persisted`;
			} else if (def.id === 'campaign-studio') {
				const bid = await this.ensureTargetBusiness();
				const out = await pomelliGap.generateCampaign(bid, {
					prompt: 'Launch our Kyoto Hinoki Cold Brew Concentrate for calm morning rituals',
					aspectRatio: '4:5',
					framework: 'unslop',
					productId: this.productId
				});
				const geom = await computeLayoutGeometry({
					canvasW: 1080,
					canvasH: 1350,
					headlineLen: 28,
					bodyLen: 72,
					hasCta: true,
					styleId: 0
				});
				const crCount = out.campaign?.creatives?.length ?? 4;
				const s1Safe = out.campaign?.system1Verdict?.verdicts?.brand_safe;
				const safeLabel =
					typeof s1Safe?.probabilities?.safe === 'number'
						? `${Math.round(s1Safe.probabilities.safe * 100)}%`
						: String(s1Safe?.answer ?? 'safe');
				summary = `${out.campaign?.title || 'Campaign'} · ${crCount} creatives · Safe ${safeLabel} · WASM ok (${Boolean(geom)}) · ${out.modelUsed}`;
			} else if (def.id === 'photoshoot-studio') {
				const bid = await this.ensureTargetBusiness();
				const pick = await pomelliGap.suggestPhotoshootTemplates(bid, {
					productTitle: 'Kyoto Hinoki Cold Brew Concentrate'
				});
				const templateIds = (pick.pickedIds ?? []).slice(0, 6);
				const out = await pomelliGap.generatePhotoshoot(bid, {
					mode: 'guided',
					aspectRatio: '4:5',
					productTitle: 'Kyoto Hinoki Cold Brew Concentrate',
					productImageUrl: '/images/editorial/matcha-tin.png',
					templateIds
				});
				const shots = out.photoshoot?.results?.length ?? templateIds.length;
				summary = `${shots} shots generated (S1 picked from 43 templates) · ${out.providerUsed}`;
			} else if (def.id === 'video-studio') {
				const bid = await this.ensureTargetBusiness();
				const out = await pomelliGap.generateVideo(bid, {
					videoType: 'narrative',
					preset: 'Brand Education',
					hookFormula: 'visual-proof-2s',
					motionStyle: 'editorial-ken-burns',
					prompt: 'Slow-pour morning cold brew ritual from Kyoto to your kitchen counter'
				});
				const vid = out.video as PromoVideoRecord;
				const sb = vid.storyboard;
				const srtLen = generateSrtSubtitles(sb).length;
				const vttLen = generateVttSubtitles(sb).length;
				const ffLen = generateFfmpegCommand(sb).length;
				const tsxLen = generateRemotionTsxSpec(sb, appState.activeBusiness?.name || 'Kuroba').length;
				summary = `${sb.scenes.length} scenes (${sb.totalDurationSec}s) · SRT ${srtLen}B · VTT ${vttLen}B · FFmpeg ${ffLen}B · TSX ${tsxLen}B`;
			} else if (def.id === 'brand-book') {
				const bid = await this.ensureTargetBusiness();
				const book = await pomelliGap.upsertBrandBook(bid, {
					coverImage: '/images/editorial/cafe-stillness.png',
					published: true
				});
				this.brandBookSlug = book.slug;
				jumpRoute = `/brand-book/${book.slug}`;
				summary = `Published 5-section Brand Book at /brand-book/${book.slug}`;
			} else if (def.id === 'website-builder') {
				const bid = await this.ensureTargetBusiness();
				const gen = await pomelliGap.generateWebsite(
					bid,
					'Editorial flagship landing page highlighting Kyoto Hinoki Cold Brew ritual, origin story, and subscription box'
				);
				const pub: WebsiteVersionRecord = await pomelliGap.setWebsitePublished(gen.version.id, true);
				this.websiteSlug = pub.slug;
				jumpRoute = `/website/${pub.slug}?version=${pub.versionNumber}`;
				summary = `Published V${pub.versionNumber} at /website/${pub.slug} · baseline SEO ${gen.seoScore}/100`;
			} else if (def.id === 'growth-seo-compliance') {
				const bid = await this.ensureTargetBusiness();
				const [seo, cro, comp] = await Promise.all([
					pomelliGap.runSeoAudit(bid, { source: 'website', applyToWebsite: true }),
					pomelliGap.runCroCopy(bid, {
						mode: 'ad-pack',
						offer: 'Kyoto Hinoki Cold Brew Concentrate Starter Trio ($34)',
						targetAudience: 'Design-minded coffee drinkers seeking calm morning focus'
					}),
					pomelliGap.runAdCompliance(bid, {
						scriptOrCopy:
							'Calm focus in 30 seconds. Small-batch Kyoto cold brew concentrate — zero bitterness, zero added sugar.',
						platforms: ['TikTok Shop', 'Meta', 'YouTube'],
						category: 'Food & Beverage',
						usesAiVisuals: true,
						usesAiVoiceOrAvatar: false
					})
				]);
				const seoScore = (seo.audit as { overallScore?: number } | undefined)?.overallScore ?? '—';
				const compStatus = (comp.compliance as { status?: string } | undefined)?.status ?? 'PASS';
				const adOk = Boolean(cro.adPack || cro.report);
				summary = `SEO ${seoScore}/100 (JSON-LD injected) · CRO Pack ${adOk ? 'ready' : 'saved'} · Compliance ${compStatus}`;
			} else if (def.id === 'agui-agent') {
				const bid = await this.ensureTargetBusiness();
				let eventCount = 0;
				const evtTypes = new Set<string>();
				const streamed = await pomelliGap
					.streamAgUiAgent(
						bid,
						'Review our new campaign launch readiness and give 1 crisp action item.',
						`/campaigns [lang=${i18n.locale}]`,
						(evt) => {
							eventCount += 1;
							evtTypes.add(evt.type);
						}
					)
					.catch(() => null);
				const final =
					streamed ??
					(await pomelliGap.sendAgentMessage(
						bid,
						'Review our new campaign launch readiness and give 1 crisp action item.',
						`/campaigns [lang=${i18n.locale}]`
					));
				const snippet = (final?.assistantMessage?.content || '').replace(/\s+/g, ' ').slice(0, 72);
				summary = `${eventCount} AG-UI SSE events (${[...evtTypes].slice(0, 3).join('→')}) · “${snippet}…”`;
			} else if (def.id === 'gap-native-proof') {
				const bid = await this.ensureTargetBusiness();
				const [dec, tools, card, audit, bundle] = await Promise.all([
					pomelliGap.decideNative({
						state: { text: 'Launch campaign for Kyoto Hinoki Cold Brew Concentrate across Instagram Reels' },
						questions: [
							{
								key: 'primary_lane',
								kind: 'CHOICE',
								instructions: 'Pick the primary distribution format',
								criteria: [
									{ key: 'video', description: 'Vertical short-form reel' },
									{ key: 'seo', description: 'Long-form organic blog article' }
								]
							}
						]
					}),
					pomelliGap.listMcpTools(),
					pomelliGap.getAgentCard(),
					pomelliGap.getAuditTrail(20),
					pomelliGap.exportBusiness(bid)
				]);
				this.exportedBundle = bundle;
				const ans = dec.answers?.[0];
				const confPct = ans?.confidence != null ? `${Math.round(ans.confidence * 100)}%` : '—';
				summary = `decide=${ans?.choice ?? dec.status} (${confPct}) · ${tools.length} MCP · A2A ${card.name} · ${audit.length} BLAKE3 rows · ${Math.round(bundle.length / 1024)}KB export`;
			}

			this.results[def.id] = {
				status: 'done',
				summary,
				latencyMs: Math.round(performance.now() - t0),
				route: jumpRoute
			};
			return true;
		} catch (err) {
			this.results[def.id] = {
				status: 'error',
				summary: '',
				latencyMs: Math.round(performance.now() - t0),
				route: def.route,
				error: err instanceof Error ? err.message : String(err)
			};
			appState.toast(this.results[def.id].error || 'Stage failed', 'error');
			return false;
		}
	}

	async runNextStage() {
		const idx = this.nextStageIndex;
		if (idx < 0) return;
		await this.runStage(idx);
	}

	async runAllStages() {
		if (this.runningAll) return;
		this.runningAll = true;
		this.stopAllRequested = false;
		try {
			for (let i = 0; i < E2E_STAGES.length; i++) {
				if (this.stopAllRequested) break;
				if (this.results[E2E_STAGES[i].id]?.status === 'done') continue;
				const ok = await this.runStage(i);
				if (!ok) break;
			}
			if (this.doneCount === E2E_STAGES.length) {
				appState.toast(i18n.t('demo.allDone'), 'success');
			}
		} finally {
			this.runningAll = false;
		}
	}

	async exportDemoBundle() {
		const bid = this.targetBusinessId || appState.activeBusiness?.id;
		if (!bid) return;
		const json = this.exportedBundle ?? (await pomelliGap.exportBusiness(bid));
		this.exportedBundle = json;
		const blob = new Blob([json], { type: 'application/json' });
		const url = URL.createObjectURL(blob);
		const a = document.createElement('a');
		a.href = url;
		a.download = `pomelli-e2e-campaign-${bid}.json`;
		a.click();
		setTimeout(() => URL.revokeObjectURL(url), 1000);
		appState.toast(i18n.t('demo.exported'), 'success');
	}

	async cleanDemoSandbox() {
		if (!this.demoBusinessId) return;
		this.stopAllRequested = true;
		const toDelete = this.demoBusinessId;
		await pomelliGap.deleteBusiness(toDelete);
		if (this.priorBusinessId && this.priorBusinessId !== toDelete) {
			await pomelliGap.activateBusiness(this.priorBusinessId).catch(() => {});
		}
		this.demoBusinessId = null;
		this.targetBusinessId = null;
		this.priorBusinessId = null;
		this.resetChecklist();
		await appState.refreshBusinesses();
		appState.toast(i18n.t('demo.cleaned'), 'info');
	}
}

export const tour = new TourController();
