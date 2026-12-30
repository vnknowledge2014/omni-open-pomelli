export type CapabilityLane = 'chat' | 'vision' | 'system1' | 'image' | 'video';

export type ProviderCategory = 'llm' | 'system1' | 'media' | 'gateway';

export type ProviderProtocol =
	| 'ollama'
	| 'openai'
	| 'anthropic'
	| 'google'
	| 'ollama-systemone'
	| 'gemini-decision'
	| 'jev'
	| 'wasm-studio'
	| 'comfyui';

export type AspectRatioKey = '9:16' | '1:1' | '4:5' | '16:9' | '4:1';

export interface AspectRatioSpec {
	key: AspectRatioKey;
	label: string;
	shortLabel: string;
	width: number;
	height: number;
}

export const ASPECT_RATIOS: AspectRatioSpec[] = [
	{ key: '9:16', label: 'Story (9:16)', shortLabel: '9:16', width: 1080, height: 1920 },
	{ key: '1:1', label: 'Square (1:1)', shortLabel: '1:1', width: 1080, height: 1080 },
	{ key: '4:5', label: 'Feed (4:5)', shortLabel: '4:5', width: 1080, height: 1350 },
	{ key: '16:9', label: 'Website Hero (16:9)', shortLabel: '16:9', width: 1920, height: 1080 },
	{ key: '4:1', label: 'LinkedIn Banner (4:1)', shortLabel: '4:1', width: 1584, height: 396 }
];

export const CAMPAIGN_ASPECT_RATIOS: AspectRatioSpec[] = ASPECT_RATIOS.filter((r) =>
	['9:16', '1:1', '4:5'].includes(r.key)
);

export function getAspectRatioSpec(key: string): AspectRatioSpec {
	return ASPECT_RATIOS.find((r) => r.key === key) ?? ASPECT_RATIOS[0];
}

export const BRAND_FONT_OPTIONS = [
	'Playfair Display',
	'Cormorant Garamond',
	'DM Serif Display',
	'Lora',
	'Inter',
	'DM Sans',
	'Plus Jakarta Sans',
	'Google Sans Flex',
	'Space Mono',
	'Oswald',
	'Lato'
];

export interface BrandColor {
	hex: string;
	name: string;
	role?: 'primary' | 'secondary' | 'accent' | 'neutral';
}

export interface BrandFont {
	family: string;
	role: 'heading' | 'body';
	weight?: string;
}

export interface ModelPreferences {
	enabled: boolean;
	ageRange: string;
	genderPresentation: string;
	ethnicityTraits: string;
	stylingVibe: string;
	wardrobeColors: string;
	notes: string;
}

export interface BusinessDetails {
	address: string;
	phone: string;
	openHours: string;
	socials: {
		facebook: string;
		instagram: string;
		x: string;
		youtube: string;
		linkedin: string;
		tiktok: string;
	};
	ctaLinks: Array<{ label: string; url: string }>;
	industry: string;
	subcategory: string;
}

export interface BusinessProfile {
	id: string;
	name: string;
	url: string;
	logoUrl: string;
	tagline: string;
	overview: string;
	colors: BrandColor[];
	fonts: BrandFont[];
	brandValues: string[];
	brandAesthetic: string[];
	toneOfVoice: string[];
	modelPreferences: ModelPreferences;
	businessDetails: BusinessDetails;
	websiteScreenshotSvg: string;
	isActive: boolean;
	createdAt: string;
	updatedAt: string;
}

export interface CatalogItem {
	id: string;
	businessId: string;
	title: string;
	description: string;
	price: string;
	productUrl: string;
	category: string;
	isService: boolean;
	images: string[];
	createdAt: string;
}

export interface AssetItem {
	id: string;
	businessId: string;
	kind: 'image' | 'logo' | 'video' | 'cover' | 'photoshoot';
	title: string;
	mimeType: string;
	urlOrData: string;
	width: number;
	height: number;
	source: 'crawl' | 'upload' | 'url' | 'wasm-studio' | 'ai-media' | 'video-export';
	metadata: Record<string, unknown>;
	createdAt: string;
}

export type SystemOneQuestion =
	| {
			type: 'noul';
			instructions: string;
			trueDescription?: string;
			falseDescription?: string;
	  }
	| {
			type: 'choice';
			instructions: string;
			criteria: Record<string, string>;
	  }
	| {
			type: 'score';
			instructions: string;
			criteria: string[];
	  };

export interface SystemOneVerdict {
	id: string;
	type: 'noul' | 'choice' | 'score';
	answer: string | number;
	confidence: number;
	probabilities?: Record<string, number>;
	legend?: Record<string, string>;
	escalated: boolean;
	reason?: string;
}

export interface SystemOneBatchResult {
	backend: string;
	model: string;
	latencyMs: number;
	verdicts: Record<string, SystemOneVerdict>;
	escalated: boolean;
	warning?: string;
}

export interface CampaignSuggestion {
	title: string;
	description: string;
	prompt: string;
	angle: string;
	accentColor: string;
	headline: string;
	aspectRatio: AspectRatioKey;
	imageUrl?: string;
}

export interface CampaignCreative {
	id: string;
	campaignId: string;
	title: string;
	headline: string;
	subtext: string;
	cta: string;
	layoutStyle: 'editorial_top' | 'split_bottom' | 'fullbleed_overlay' | 'card_frame';
	aspectRatio: AspectRatioKey;
	bgColor: string;
	accentColor: string;
	textColor: string;
	fontHeading: string;
	fontBody: string;
	imageUrl: string;
	overrides: Record<string, unknown>;
	system1Score: SystemOneBatchResult | null;
	createdAt: string;
}

export interface CampaignRecord {
	id: string;
	businessId: string;
	title: string;
	prompt: string;
	brief: {
		objective: string;
		audience: string;
		keyMessage: string;
		channels: string[];
		visualDirection: string;
		hashtags: string[];
	};
	aspectRatio: AspectRatioKey;
	productId: string | null;
	referenceAssetIds: string[];
	system1Verdict: SystemOneBatchResult | null;
	status: string;
	creatives: CampaignCreative[];
	createdAt: string;
}

export interface PhotoshootResultItem {
	id: string;
	templateId: string;
	templateName: string;
	category: string;
	presetId: number;
	intensity: number;
	backdropColor: string;
	accentColor: string;
	artDirection: string;
	lightingNote: string;
	imageUrl: string;
	source: 'wasm-studio' | 'ai-media';
}

export interface PhotoshootRecord {
	id: string;
	businessId: string;
	mode: 'guided' | 'flexible';
	productAssetId: string | null;
	prompt: string;
	aspectRatio: AspectRatioKey;
	templates: string[];
	results: PhotoshootResultItem[];
	system1Verdict: SystemOneBatchResult | null;
	createdAt: string;
}

export type PromoVideoType = 'animation' | 'narrative' | 'demo' | 'supercut';

export interface VideoScene {
	index: number;
	durationSec: number;
	headline: string;
	caption: string;
	imageUrl: string;
	cameraMotion: 'zoom_in' | 'zoom_out' | 'pan_left' | 'pan_right' | 'ken_burns';
	bgColor: string;
	accentColor: string;
	transition: 'fade' | 'slide' | 'cut';
}

export interface VideoStoryboard {
	title: string;
	totalDurationSec: number;
	musicMood: string;
	bpm: number;
	scenes: VideoScene[];
}

export interface PromoVideoRecord {
	id: string;
	businessId: string;
	videoType: PromoVideoType;
	preset: string;
	prompt: string;
	durationLabel: string;
	musicEnabled: boolean;
	captionsEnabled: boolean;
	inputAssets: string[];
	storyboard: VideoStoryboard;
	videoDataUrl: string;
	system1Verdict: SystemOneBatchResult | null;
	createdAt: string;
}

export interface BrandBookRecord {
	id: string;
	businessId: string;
	slug: string;
	coverImage: string;
	selectedImages: string[];
	sections: {
		overviewTitle: string;
		logoRules: {
			clearSpacePx: number;
			minWidthInch: string;
			minWidthPx: number;
			note: string;
		};
		typographyNote: string;
		colorNotes: string;
		voiceSummary: string;
	};
	published: boolean;
	updatedAt: string;
}

export interface WebsiteVersionRecord {
	id: string;
	businessId: string;
	slug: string;
	versionNumber: number;
	prompt: string;
	htmlContent: string;
	published: boolean;
	createdAt: string;
}

export interface AgentMessageRecord {
	id: string;
	businessId: string;
	role: 'user' | 'assistant';
	content: string;
	attachments: string[];
	system1Route: SystemOneBatchResult | null;
	toolActions: Array<{ label: string; route: string; type: string }>;
	createdAt: string;
}

export interface ProviderConfigView {
	id: string;
	name: string;
	category: ProviderCategory;
	protocol: ProviderProtocol;
	baseUrl: string;
	apiKeyMasked: string;
	hasApiKey: boolean;
	defaultModel: string;
	models: string[];
	capabilities: CapabilityLane[];
	extraHeaders: Record<string, string>;
	enabled: boolean;
	updatedAt: string;
}

export interface CapabilityRoute {
	capability: CapabilityLane;
	providerId: string;
	model: string;
	temperature: number;
	confidenceThreshold: number;
}

/* ── Growth, SEO/GEO, CRO, Compliance & Video Extension Types ────────── */

export type CampaignFrameworkId =
	| 'pomelli-standard'
	| 'pas-conversion'
	| 'ad-creative-testing'
	| 'unslop-editorial';

export type VideoHookId =
	| 'pattern-interrupt'
	| 'visual-proof-2s'
	| 'problem-agitate-solve'
	| 'contrarian-truth'
	| 'founder-pov'
	| 'unboxing-reveal';

export type CaptionStyleId =
	| 'clean-editorial'
	| 'kinetic-pop'
	| 'high-contrast-pill'
	| 'minimal-lower-third';

export type MotionStyleId =
	| 'editorial-ken-burns'
	| 'kinetic-type-manifesto'
	| 'split-screen-showcase'
	| 'spec-card-motion'
	| 'filmic-letterbox';

export type GrowthReportKind = 'seo-geo' | 'cro-copy' | 'ad-compliance' | 'ad-pack';

export interface SeoCheckItem {
	id: string;
	category: 'Technical' | 'On-Page' | 'GEO / AI Search' | 'Schema' | 'Voice / Unslop';
	title: string;
	status: 'pass' | 'warning' | 'critical';
	value: string;
	recommendation: string;
}

export interface SeoDomMetrics {
	title: string;
	titleLength: number;
	metaDescription: string;
	metaDescriptionLength: number;
	h1Count: number;
	h2Count: number;
	h3Count: number;
	canonical: string;
	viewport: boolean;
	robots: string;
	ogTagCount: number;
	twitterTagCount: number;
	imageCount: number;
	imagesWithAlt: number;
	altCoveragePct: number;
	internalLinks: number;
	externalLinks: number;
	wordCount: number;
	jsonLdTypes: string[];
	aiSlopHits: Array<{ label: string; snippet: string }>;
}

export interface SeoGeoAuditResult {
	targetUrl: string;
	technicalSeoScore: number;
	geoCitabilityScore: number;
	unslopVoiceScore: number;
	overallScore: number;
	metrics: SeoDomMetrics;
	checks: SeoCheckItem[];
	jsonLd: Record<string, unknown>;
	llmsTxt: string;
	suggestedTitle: string;
	suggestedMetaDescription: string;
	aiSummary: string;
	faqPairs: Array<{ question: string; answer: string }>;
}

export interface AdHypothesis {
	angle: string;
	platform: 'Meta' | 'Google Search' | 'LinkedIn' | 'TikTok';
	headline: string;
	primaryText: string;
	cta: string;
	hypothesis: string;
	metric: string;
	expectedDirection: string;
}

export interface CroCopyAuditResult {
	headlineScore: number;
	clarityScore: number;
	unslopScore: number;
	overallScore: number;
	aiSlopHits: Array<{ label: string; snippet: string }>;
	rewrittenHero: {
		headline: string;
		subheadline: string;
		cta: string;
		rationale: string;
	};
	croIssues: Array<{ severity: 'high' | 'medium' | 'low'; issue: string; fix: string }>;
	abTests: Array<{ name: string; variantA: string; variantB: string; metric: string; liftTarget: string }>;
}

export interface AdPackResult {
	offer: string;
	modelUsed: string;
	ads: AdHypothesis[];
}

export interface AdComplianceRuleResult {
	ruleId: string;
	platform: string;
	source: string;
	severity: 'PASS' | 'FIX' | 'BLOCK';
	title: string;
	finding: string;
	rewriteSuggestion: string;
}

export interface AdComplianceResult {
	status: 'PASS' | 'FIX' | 'BLOCK';
	score: number;
	platforms: string[];
	category: string;
	findings: AdComplianceRuleResult[];
	requiredDisclosures: Array<{ platform: string; label: string; reason: string }>;
	disclaimer: string;
}

export interface GrowthReportRecord {
	id: string;
	businessId: string;
	kind: GrowthReportKind;
	title: string;
	targetUrl: string;
	score: number;
	payload: SeoGeoAuditResult | CroCopyAuditResult | AdComplianceResult | AdPackResult;
	system1Verdict: SystemOneBatchResult | null;
	createdAt: string;
}
