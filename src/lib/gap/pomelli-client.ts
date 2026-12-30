import { GapClient } from './sdk/client';
import type {
	A2aAgentCard,
	DecideInput,
	DecisionBatch,
	McpToolDefinition
} from './sdk/types';
import type {
	AgentMessageRecord,
	AssetItem,
	BrandBookRecord,
	BusinessProfile,
	CampaignCreative,
	CampaignRecord,
	CampaignSuggestion,
	CapabilityRoute,
	CatalogItem,
	GrowthReportRecord,
	PhotoshootRecord,
	PromoVideoRecord,
	ProviderConfigView,
	SystemOneBatchResult,
	WebsiteVersionRecord
} from '$lib/shared/types';

export interface GapRuntimeStatus {
	gapVersion: string;
	branchId: string;
	safetyProfile: string;
	snapshotGeneration: number;
	udsSocket: string;
	httpEndpoint: string;
	s1Router: string;
	usingS1: boolean;
	auditEntries: number;
	operationsCount: number;
	protocols: string[];
}

export interface GapReceiptSummary {
	id: string;
	operation: string;
	auditHash: string;
	undoToken?: string | null;
	issuer?: string;
	timestamp: string;
}

export interface AgUiEventFrame {
	type: string;
	payload: Record<string, unknown>;
}

const rawClient = new GapClient({
	baseUrl: ''
});

let receiptSeq = 0;

let receiptListener: ((r: GapReceiptSummary) => void) | null = null;
export function onGapReceipt(fn: (r: GapReceiptSummary) => void) {
	receiptListener = fn;
}

function parseJson<T>(raw: string | null | undefined, fallback: T): T {
	if (!raw) return fallback;
	try {
		return JSON.parse(raw) as T;
	} catch {
		return fallback;
	}
}

async function gql<T = Record<string, unknown>>(
	query: string,
	variables: Record<string, unknown> = {},
	operationLabel = 'query'
): Promise<T> {
	const resp = await fetch('/graphql', {
		method: 'POST',
		headers: {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		},
		body: JSON.stringify({
			query,
			variables,
			extensions: {
				gap: {
					features: ['executionReceipt']
				}
			}
		})
	});
	const res = (await resp.json()) as {
		data?: T | null;
		errors?: Array<{ message?: string }>;
		extensions?: Record<string, unknown>;
	};
	if (res.errors?.length) {
		throw new Error(res.errors[0].message || `GAP GraphQL error in ${operationLabel}`);
	}
	const ext = res.extensions as Record<string, unknown> | undefined;
	const gapExt = ext?.gap as Record<string, unknown> | undefined;
	const receipt = (gapExt?.receipt ?? ext?.executionReceipt) as Record<string, unknown> | undefined;
	if (receipt && receiptListener) {
		const proof = receipt.proof as Record<string, unknown> | string | undefined;
		const proofVal =
			typeof proof === 'string'
				? proof
				: typeof proof?.proofValue === 'string'
					? proof.proofValue
					: String(receipt.digest ?? 'vc-eddsa-jcs-2022');
		const uniqueId = `${String(receipt.receiptId ?? receipt.id ?? 'rcpt')}_${++receiptSeq}`;
		const digest = String(receipt.planHash ?? proofVal ?? receipt.digest ?? 'vc-eddsa-jcs-2022');
		const issuer =
			typeof receipt.issuer === 'string'
				? receipt.issuer
				: typeof receipt.receiptStatus === 'string'
					? `pomelli-gap (${receipt.receiptStatus})`
					: 'pomelli-gap';
		receiptListener({
			id: uniqueId,
			operation: operationLabel,
			auditHash: digest.slice(0, 24),
			issuer,
			timestamp: new Date().toISOString()
		});
	}
	return (res.data ?? {}) as T;
}

interface MutPayload {
	ok: boolean;
	dataJson: string;
	undoToken?: string | null;
	auditHash: string;
}

function recordMutReceipt(op: string, m: MutPayload) {
	if (!receiptListener) return;
	receiptListener({
		id: `mut_${Date.now().toString(36)}_${++receiptSeq}`,
		operation: op,
		auditHash: m.auditHash || '',
		undoToken: m.undoToken ?? null,
		issuer: 'pomelli-gap:ed25519',
		timestamp: new Date().toISOString()
	});
}

export const pomelliGap = {
	raw: rawClient,

	async bootstrap(): Promise<{
		businesses: BusinessProfile[];
		activeBusiness: BusinessProfile | null;
		providers: ProviderConfigView[];
		routes: CapabilityRoute[];
		bannerDismissed: boolean;
		gapStatus: GapRuntimeStatus;
	}> {
		const data = await gql<{
			bootstrap: {
				businessesJson: string;
				activeBusinessJson: string;
				providersJson: string;
				routesJson: string;
				bannerDismissed: boolean;
				gapStatus: GapRuntimeStatus;
			};
		}>(
			`query Bootstrap {
				bootstrap {
					businessesJson
					activeBusinessJson
					providersJson
					routesJson
					bannerDismissed
					gapStatus {
						gapVersion branchId safetyProfile snapshotGeneration
						udsSocket httpEndpoint s1Router usingS1 auditEntries
						operationsCount protocols
					}
				}
			}`,
			{},
			'bootstrap'
		);
		const b = data.bootstrap;
		const businesses = parseJson<BusinessProfile[]>(b.businessesJson, []);
		const activeBusiness =
			parseJson<BusinessProfile | null>(b.activeBusinessJson, null) ?? businesses[0] ?? null;
		return {
			businesses,
			activeBusiness,
			providers: parseJson<ProviderConfigView[]>(b.providersJson, []),
			routes: parseJson<CapabilityRoute[]>(b.routesJson, []),
			bannerDismissed: Boolean(b.bannerDismissed),
			gapStatus: b.gapStatus
		};
	},

	async gapStatus(): Promise<GapRuntimeStatus> {
		const data = await gql<{ gapStatus: GapRuntimeStatus }>(
			`query GapStatus {
				gapStatus {
					gapVersion branchId safetyProfile snapshotGeneration
					udsSocket httpEndpoint s1Router usingS1 auditEntries
					operationsCount protocols
				}
			}`,
			{},
			'gapStatus'
		);
		return data.gapStatus;
	},

	// Businesses
	async listBusinesses(): Promise<{ businesses: BusinessProfile[]; active: BusinessProfile | null }> {
		const data = await gql<{
			businesses: Array<{ dataJson: string; isActive: boolean }>;
		}>(`query ListBusinesses { businesses { id isActive dataJson } }`, {}, 'businesses');
		const businesses = data.businesses.map((b) => parseJson<BusinessProfile>(b.dataJson, {} as BusinessProfile));
		const active = businesses.find((b) => b.isActive) ?? businesses[0] ?? null;
		return { businesses, active };
	},

	async createBusiness(input: {
		url?: string;
		name?: string;
		industry?: string;
		description?: string;
		manual?: boolean;
	}): Promise<{
		business: BusinessProfile;
		system1Verdict?: SystemOneBatchResult;
		aiModelUsed?: string;
		crawlWarning?: string;
		aiWarning?: string;
	}> {
		const data = await gql<{ createBusiness: MutPayload }>(
			`mutation CreateBusiness($url: String, $name: String, $crawl: Boolean, $payloadJson: String) {
				createBusiness(url: $url, name: $name, crawl: $crawl, payloadJson: $payloadJson) {
					ok dataJson undoToken auditHash
				}
			}`,
			{
				url: input.url ?? null,
				name: input.name ?? null,
				crawl: !input.manual,
				payloadJson: JSON.stringify(input)
			},
			'createBusiness'
		);
		recordMutReceipt('createBusiness', data.createBusiness);
		return parseJson(data.createBusiness.dataJson, {} as never);
	},

	async updateBusiness(id: string, patch: Partial<BusinessProfile>): Promise<BusinessProfile> {
		const data = await gql<{ updateBusiness: MutPayload }>(
			`mutation UpdateBusiness($id: String!, $patchJson: String!) {
				updateBusiness(id: $id, patchJson: $patchJson) { ok dataJson undoToken auditHash }
			}`,
			{ id, patchJson: JSON.stringify(patch) },
			'updateBusiness'
		);
		recordMutReceipt('updateBusiness', data.updateBusiness);
		return parseJson<{ business: BusinessProfile }>(data.updateBusiness.dataJson, {} as never).business;
	},

	async activateBusiness(id: string): Promise<BusinessProfile> {
		const data = await gql<{ activateBusiness: MutPayload }>(
			`mutation ActivateBusiness($id: String!) {
				activateBusiness(id: $id) { ok dataJson undoToken auditHash }
			}`,
			{ id },
			'activateBusiness'
		);
		recordMutReceipt('activateBusiness', data.activateBusiness);
		return parseJson<{ business: BusinessProfile }>(data.activateBusiness.dataJson, {} as never).business;
	},

	async deleteBusiness(id: string): Promise<{ ok: boolean; message: string }> {
		const data = await gql<{ deleteBusiness: { ok: boolean; message: string; auditHash: string } }>(
			`mutation DeleteBusiness($id: String!) {
				deleteBusiness(id: $id) { ok message auditHash }
			}`,
			{ id },
			'deleteBusiness'
		);
		recordMutReceipt('deleteBusiness', {
			ok: data.deleteBusiness.ok,
			dataJson: '',
			auditHash: data.deleteBusiness.auditHash
		});
		return data.deleteBusiness;
	},

	async exportBusiness(id: string): Promise<string> {
		const data = await gql<{ exportBusiness: string }>(
			`query ExportBusiness($id: String!) { exportBusiness(id: $id) }`,
			{ id },
			'exportBusiness'
		);
		return data.exportBusiness;
	},

	// Catalog
	async listCatalog(businessId: string): Promise<CatalogItem[]> {
		const data = await gql<{ catalog: Array<{ dataJson: string }> }>(
			`query ListCatalog($businessId: String!) { catalog(businessId: $businessId) { id dataJson } }`,
			{ businessId },
			'catalog'
		);
		return data.catalog.map((r) => parseJson<CatalogItem>(r.dataJson, {} as CatalogItem));
	},

	async importCatalogFromUrl(businessId: string, url: string): Promise<CatalogItem> {
		const data = await gql<{ importCatalogFromUrl: MutPayload }>(
			`mutation ImportCatalog($businessId: String!, $url: String!) {
				importCatalogFromUrl(businessId: $businessId, url: $url) { ok dataJson undoToken auditHash }
			}`,
			{ businessId, url },
			'importCatalogFromUrl'
		);
		recordMutReceipt('importCatalogFromUrl', data.importCatalogFromUrl);
		return parseJson<{ item: CatalogItem }>(data.importCatalogFromUrl.dataJson, {} as never).item;
	},

	async createCatalogItem(businessId: string, payload: Record<string, unknown>): Promise<CatalogItem> {
		const data = await gql<{ createCatalogItem: MutPayload }>(
			`mutation CreateCatalogItem($businessId: String!, $payloadJson: String!) {
				createCatalogItem(businessId: $businessId, payloadJson: $payloadJson) { ok dataJson undoToken auditHash }
			}`,
			{ businessId, payloadJson: JSON.stringify(payload) },
			'createCatalogItem'
		);
		recordMutReceipt('createCatalogItem', data.createCatalogItem);
		return parseJson<{ item: CatalogItem }>(data.createCatalogItem.dataJson, {} as never).item;
	},

	async updateCatalogItem(id: string, patch: Record<string, unknown>): Promise<CatalogItem> {
		const data = await gql<{ updateCatalogItem: MutPayload }>(
			`mutation UpdateCatalogItem($id: String!, $patchJson: String!) {
				updateCatalogItem(id: $id, patchJson: $patchJson) { ok dataJson undoToken auditHash }
			}`,
			{ id, patchJson: JSON.stringify(patch) },
			'updateCatalogItem'
		);
		recordMutReceipt('updateCatalogItem', data.updateCatalogItem);
		return parseJson<{ item: CatalogItem }>(data.updateCatalogItem.dataJson, {} as never).item;
	},

	async deleteCatalogItem(id: string): Promise<boolean> {
		const data = await gql<{ deleteCatalogItem: { ok: boolean } }>(
			`mutation DeleteCatalogItem($id: String!) { deleteCatalogItem(id: $id) { ok } }`,
			{ id },
			'deleteCatalogItem'
		);
		return data.deleteCatalogItem.ok;
	},

	// Assets
	async listAssets(businessId: string): Promise<AssetItem[]> {
		const data = await gql<{ assets: Array<{ dataJson: string }> }>(
			`query ListAssets($businessId: String!) { assets(businessId: $businessId) { id dataJson } }`,
			{ businessId },
			'assets'
		);
		return data.assets.map((r) => parseJson<AssetItem>(r.dataJson, {} as AssetItem));
	},

	async createAsset(businessId: string, payload: Record<string, unknown>): Promise<AssetItem> {
		const data = await gql<{ createAsset: MutPayload }>(
			`mutation CreateAsset($businessId: String!, $payloadJson: String!) {
				createAsset(businessId: $businessId, payloadJson: $payloadJson) { ok dataJson undoToken auditHash }
			}`,
			{ businessId, payloadJson: JSON.stringify(payload) },
			'createAsset'
		);
		recordMutReceipt('createAsset', data.createAsset);
		return parseJson<{ asset: AssetItem }>(data.createAsset.dataJson, {} as never).asset;
	},

	async deleteAsset(id: string): Promise<boolean> {
		const data = await gql<{ deleteAsset: { ok: boolean } }>(
			`mutation DeleteAsset($id: String!) { deleteAsset(id: $id) { ok } }`,
			{ id },
			'deleteAsset'
		);
		return data.deleteAsset.ok;
	},

	// Campaigns
	async listCampaigns(businessId: string): Promise<{
		campaigns: CampaignRecord[];
		suggestions: CampaignSuggestion[];
	}> {
		const data = await gql<{
			campaigns: { suggestionsJson: string; campaignsJson: string; count: number };
		}>(
			`query ListCampaigns($businessId: String!) {
				campaigns(businessId: $businessId) { suggestionsJson campaignsJson count }
			}`,
			{ businessId },
			'campaigns'
		);
		return {
			campaigns: parseJson<CampaignRecord[]>(data.campaigns.campaignsJson, []),
			suggestions: parseJson<CampaignSuggestion[]>(data.campaigns.suggestionsJson, [])
		};
	},

	async generateCampaign(
		businessId: string,
		payload: Record<string, unknown>
	): Promise<{ campaign: CampaignRecord; modelUsed: string }> {
		const data = await gql<{ generateCampaign: MutPayload }>(
			`mutation GenerateCampaign($businessId: String!, $payloadJson: String!) {
				generateCampaign(businessId: $businessId, payloadJson: $payloadJson) { ok dataJson undoToken auditHash }
			}`,
			{ businessId, payloadJson: JSON.stringify(payload) },
			'generateCampaign'
		);
		recordMutReceipt('generateCampaign', data.generateCampaign);
		return parseJson(data.generateCampaign.dataJson, {} as never);
	},

	async updateCreative(id: string, patch: Record<string, unknown>): Promise<CampaignCreative> {
		const data = await gql<{ updateCreative: MutPayload }>(
			`mutation UpdateCreative($id: String!, $patchJson: String!) {
				updateCreative(id: $id, patchJson: $patchJson) { ok dataJson undoToken auditHash }
			}`,
			{ id, patchJson: JSON.stringify(patch) },
			'updateCreative'
		);
		recordMutReceipt('updateCreative', data.updateCreative);
		return parseJson<{ creative: CampaignCreative }>(data.updateCreative.dataJson, {} as never).creative;
	},

	// Photoshoots
	async listPhotoshoots(businessId: string): Promise<PhotoshootRecord[]> {
		const data = await gql<{ photoshoots: { itemsJson: string } }>(
			`query ListPhotoshoots($businessId: String!) { photoshoots(businessId: $businessId) { itemsJson } }`,
			{ businessId },
			'photoshoots'
		);
		return parseJson<PhotoshootRecord[]>(data.photoshoots.itemsJson, []);
	},

	async suggestPhotoshootTemplates(
		businessId: string,
		payload: Record<string, unknown>
	): Promise<{ pickedIds: string[]; system1Verdict?: SystemOneBatchResult }> {
		const data = await gql<{ suggestPhotoshootTemplates: MutPayload }>(
			`mutation SuggestTemplates($businessId: String!, $payloadJson: String!) {
				suggestPhotoshootTemplates(businessId: $businessId, payloadJson: $payloadJson) { ok dataJson undoToken auditHash }
			}`,
			{ businessId, payloadJson: JSON.stringify(payload) },
			'suggestPhotoshootTemplates'
		);
		recordMutReceipt('suggestPhotoshootTemplates', data.suggestPhotoshootTemplates);
		return parseJson(data.suggestPhotoshootTemplates.dataJson, {} as never);
	},

	async generatePhotoshoot(
		businessId: string,
		payload: Record<string, unknown>
	): Promise<{ photoshoot: PhotoshootRecord; providerUsed: string }> {
		const data = await gql<{ generatePhotoshoot: MutPayload }>(
			`mutation GeneratePhotoshoot($businessId: String!, $payloadJson: String!) {
				generatePhotoshoot(businessId: $businessId, payloadJson: $payloadJson) { ok dataJson undoToken auditHash }
			}`,
			{ businessId, payloadJson: JSON.stringify(payload) },
			'generatePhotoshoot'
		);
		recordMutReceipt('generatePhotoshoot', data.generatePhotoshoot);
		return parseJson(data.generatePhotoshoot.dataJson, {} as never);
	},

	// Videos
	async listVideos(businessId: string): Promise<PromoVideoRecord[]> {
		const data = await gql<{ videos: { itemsJson: string } }>(
			`query ListVideos($businessId: String!) { videos(businessId: $businessId) { itemsJson } }`,
			{ businessId },
			'videos'
		);
		return parseJson<PromoVideoRecord[]>(data.videos.itemsJson, []);
	},

	async generateVideo(
		businessId: string,
		payload: Record<string, unknown>
	): Promise<{ video: PromoVideoRecord }> {
		const data = await gql<{ generateVideo: MutPayload }>(
			`mutation GenerateVideo($businessId: String!, $payloadJson: String!) {
				generateVideo(businessId: $businessId, payloadJson: $payloadJson) { ok dataJson undoToken auditHash }
			}`,
			{ businessId, payloadJson: JSON.stringify(payload) },
			'generateVideo'
		);
		recordMutReceipt('generateVideo', data.generateVideo);
		return parseJson(data.generateVideo.dataJson, {} as never);
	},

	async updateVideoData(id: string, videoDataUrl: string): Promise<PromoVideoRecord> {
		const data = await gql<{ updateVideoData: MutPayload }>(
			`mutation UpdateVideoData($id: String!, $videoDataUrl: String!) {
				updateVideoData(id: $id, videoDataUrl: $videoDataUrl) { ok dataJson undoToken auditHash }
			}`,
			{ id, videoDataUrl },
			'updateVideoData'
		);
		recordMutReceipt('updateVideoData', data.updateVideoData);
		return parseJson<{ video: PromoVideoRecord }>(data.updateVideoData.dataJson, {} as never).video;
	},

	// Brand Book
	async getBrandBook(params: { businessId?: string; slug?: string }): Promise<{
		brandBook: BrandBookRecord | null;
		business: BusinessProfile | null;
	}> {
		const data = await gql<{
			brandBook: { found: boolean; itemJson: string; businessJson: string };
		}>(
			`query GetBrandBook($businessId: String, $slug: String) {
				brandBook(businessId: $businessId, slug: $slug) { found itemJson businessJson }
			}`,
			{ businessId: params.businessId ?? null, slug: params.slug ?? null },
			'brandBook'
		);
		return {
			brandBook: data.brandBook.found ? parseJson<BrandBookRecord>(data.brandBook.itemJson, null as never) : null,
			business: parseJson<BusinessProfile | null>(data.brandBook.businessJson, null)
		};
	},

	async upsertBrandBook(businessId: string, payload: Record<string, unknown>): Promise<BrandBookRecord> {
		const data = await gql<{ upsertBrandBook: MutPayload }>(
			`mutation UpsertBrandBook($businessId: String!, $payloadJson: String!) {
				upsertBrandBook(businessId: $businessId, payloadJson: $payloadJson) { ok dataJson undoToken auditHash }
			}`,
			{ businessId, payloadJson: JSON.stringify(payload) },
			'upsertBrandBook'
		);
		recordMutReceipt('upsertBrandBook', data.upsertBrandBook);
		return parseJson<{ brandBook: BrandBookRecord }>(data.upsertBrandBook.dataJson, {} as never).brandBook;
	},

	// Websites
	async listWebsites(params: { businessId?: string; slug?: string; version?: number }): Promise<{
		versions: WebsiteVersionRecord[];
		website: WebsiteVersionRecord | null;
		business: BusinessProfile | null;
		seoScore: number | null;
	}> {
		const data = await gql<{
			websites: { versionsJson: string; websiteJson: string; businessJson: string; seoScore: number | null };
		}>(
			`query ListWebsites($businessId: String, $slug: String, $version: Int) {
				websites(businessId: $businessId, slug: $slug, version: $version) {
					versionsJson websiteJson businessJson seoScore
				}
			}`,
			{
				businessId: params.businessId ?? null,
				slug: params.slug ?? null,
				version: params.version ?? null
			},
			'websites'
		);
		return {
			versions: parseJson<WebsiteVersionRecord[]>(data.websites.versionsJson, []),
			website: parseJson<WebsiteVersionRecord | null>(data.websites.websiteJson, null),
			business: parseJson<BusinessProfile | null>(data.websites.businessJson, null),
			seoScore: data.websites.seoScore ?? null
		};
	},

	async generateWebsite(
		businessId: string,
		prompt: string
	): Promise<{ version: WebsiteVersionRecord; seoScore: number; modelUsed: string }> {
		const data = await gql<{ generateWebsite: MutPayload }>(
			`mutation GenerateWebsite($businessId: String!, $payloadJson: String!) {
				generateWebsite(businessId: $businessId, payloadJson: $payloadJson) { ok dataJson undoToken auditHash }
			}`,
			{ businessId, payloadJson: JSON.stringify({ prompt }) },
			'generateWebsite'
		);
		recordMutReceipt('generateWebsite', data.generateWebsite);
		return parseJson(data.generateWebsite.dataJson, {} as never);
	},

	async setWebsitePublished(id: string, published: boolean): Promise<WebsiteVersionRecord> {
		const data = await gql<{ setWebsitePublished: MutPayload }>(
			`mutation SetWebsitePublished($id: String!, $published: Boolean!) {
				setWebsitePublished(id: $id, published: $published) { ok dataJson undoToken auditHash }
			}`,
			{ id, published },
			'setWebsitePublished'
		);
		recordMutReceipt('setWebsitePublished', data.setWebsitePublished);
		return parseJson<{ version: WebsiteVersionRecord }>(data.setWebsitePublished.dataJson, {} as never).version;
	},

	async deleteWebsite(id: string): Promise<boolean> {
		const data = await gql<{ deleteWebsite: { ok: boolean } }>(
			`mutation DeleteWebsite($id: String!) { deleteWebsite(id: $id) { ok } }`,
			{ id },
			'deleteWebsite'
		);
		return data.deleteWebsite.ok;
	},

	// Growth / SEO / CRO / Compliance
	async listGrowthReports(businessId: string, kind?: string): Promise<GrowthReportRecord[]> {
		const data = await gql<{ growthReports: { itemsJson: string } }>(
			`query ListGrowthReports($businessId: String!, $kind: String) {
				growthReports(businessId: $businessId, kind: $kind) { itemsJson }
			}`,
			{ businessId, kind: kind ?? null },
			'growthReports'
		);
		return parseJson<GrowthReportRecord[]>(data.growthReports.itemsJson, []);
	},

	async runSeoAudit(businessId: string, payload: Record<string, unknown>) {
		const data = await gql<{ runSeoAudit: MutPayload }>(
			`mutation RunSeoAudit($businessId: String!, $payloadJson: String!) {
				runSeoAudit(businessId: $businessId, payloadJson: $payloadJson) { ok dataJson undoToken auditHash }
			}`,
			{ businessId, payloadJson: JSON.stringify(payload) },
			'runSeoAudit'
		);
		recordMutReceipt('runSeoAudit', data.runSeoAudit);
		return parseJson<Record<string, unknown>>(data.runSeoAudit.dataJson, {});
	},

	async runCroCopy(businessId: string, payload: Record<string, unknown>) {
		const data = await gql<{ runCroCopy: MutPayload }>(
			`mutation RunCroCopy($businessId: String!, $payloadJson: String!) {
				runCroCopy(businessId: $businessId, payloadJson: $payloadJson) { ok dataJson undoToken auditHash }
			}`,
			{ businessId, payloadJson: JSON.stringify(payload) },
			'runCroCopy'
		);
		recordMutReceipt('runCroCopy', data.runCroCopy);
		return parseJson<Record<string, unknown>>(data.runCroCopy.dataJson, {});
	},

	async runAdCompliance(businessId: string, payload: Record<string, unknown>) {
		const data = await gql<{ runAdCompliance: MutPayload }>(
			`mutation RunAdCompliance($businessId: String!, $payloadJson: String!) {
				runAdCompliance(businessId: $businessId, payloadJson: $payloadJson) { ok dataJson undoToken auditHash }
			}`,
			{ businessId, payloadJson: JSON.stringify(payload) },
			'runAdCompliance'
		);
		recordMutReceipt('runAdCompliance', data.runAdCompliance);
		return parseJson<Record<string, unknown>>(data.runAdCompliance.dataJson, {});
	},

	async deleteGrowthReport(id: string): Promise<boolean> {
		const data = await gql<{ deleteGrowthReport: { ok: boolean } }>(
			`mutation DeleteGrowthReport($id: String!) { deleteGrowthReport(id: $id) { ok } }`,
			{ id },
			'deleteGrowthReport'
		);
		return data.deleteGrowthReport.ok;
	},

	// Providers & System-1
	async listProviders(): Promise<{ providers: ProviderConfigView[]; routes: CapabilityRoute[] }> {
		const data = await gql<{ providers: { providersJson: string; routesJson: string } }>(
			`query ListProviders { providers { providersJson routesJson } }`,
			{},
			'providers'
		);
		return {
			providers: parseJson<ProviderConfigView[]>(data.providers.providersJson, []),
			routes: parseJson<CapabilityRoute[]>(data.providers.routesJson, [])
		};
	},

	async upsertProvider(payload: Record<string, unknown>): Promise<ProviderConfigView> {
		const data = await gql<{ upsertProvider: MutPayload }>(
			`mutation UpsertProvider($payloadJson: String!) {
				upsertProvider(payloadJson: $payloadJson) { ok dataJson undoToken auditHash }
			}`,
			{ payloadJson: JSON.stringify(payload) },
			'upsertProvider'
		);
		recordMutReceipt('upsertProvider', data.upsertProvider);
		return parseJson<{ provider: ProviderConfigView }>(data.upsertProvider.dataJson, {} as never).provider;
	},

	async testProvider(id: string): Promise<{ ok: boolean; latencyMs: number; sample?: string; error?: string }> {
		const data = await gql<{ testProvider: MutPayload }>(
			`mutation TestProvider($id: String!) {
				testProvider(id: $id) { ok dataJson undoToken auditHash }
			}`,
			{ id },
			'testProvider'
		);
		recordMutReceipt('testProvider', data.testProvider);
		return parseJson(data.testProvider.dataJson, { ok: false, latencyMs: 0 });
	},

	async listProviderModels(id: string): Promise<{ ok: boolean; models: string[]; source: string; error?: string | null }> {
		const data = await gql<{
			providerModels: { ok: boolean; models: string[]; source: string; error?: string | null };
		}>(
			`query ProviderModels($id: String!) {
				providerModels(id: $id) { ok models source error }
			}`,
			{ id },
			'providerModels'
		);
		return data.providerModels;
	},

	async saveRoutes(routes: CapabilityRoute[]): Promise<CapabilityRoute[]> {
		const data = await gql<{ saveCapabilityRoutes: MutPayload }>(
			`mutation SaveRoutes($routesJson: String!) {
				saveCapabilityRoutes(routesJson: $routesJson) { ok dataJson undoToken auditHash }
			}`,
			{ routesJson: JSON.stringify(routes) },
			'saveCapabilityRoutes'
		);
		recordMutReceipt('saveCapabilityRoutes', data.saveCapabilityRoutes);
		return parseJson<{ routes: CapabilityRoute[] }>(data.saveCapabilityRoutes.dataJson, { routes }).routes;
	},

	async evaluateSystem1(payload: {
		state: unknown;
		questions: Record<string, unknown>;
		confidenceThreshold?: number;
	}): Promise<SystemOneBatchResult> {
		const data = await gql<{ evaluateSystem1: MutPayload }>(
			`mutation EvalS1($stateJson: String!, $questionsJson: String!, $confidenceThreshold: Float) {
				evaluateSystem1(stateJson: $stateJson, questionsJson: $questionsJson, confidenceThreshold: $confidenceThreshold) {
					ok dataJson undoToken auditHash
				}
			}`,
			{
				stateJson: JSON.stringify(payload.state),
				questionsJson: JSON.stringify(payload.questions),
				confidenceThreshold: payload.confidenceThreshold ?? null
			},
			'evaluateSystem1'
		);
		recordMutReceipt('evaluateSystem1', data.evaluateSystem1);
		return parseJson<SystemOneBatchResult>(data.evaluateSystem1.dataJson, {} as SystemOneBatchResult);
	},

	async decideNative(input: DecideInput): Promise<DecisionBatch> {
		return rawClient.decide(input);
	},

	// Agent & AG-UI v1.0 SSE
	async listAgentMessages(businessId: string): Promise<AgentMessageRecord[]> {
		const data = await gql<{ agentMessages: { itemsJson: string } }>(
			`query AgentMessages($businessId: String!) { agentMessages(businessId: $businessId) { itemsJson } }`,
			{ businessId },
			'agentMessages'
		);
		return parseJson<AgentMessageRecord[]>(data.agentMessages.itemsJson, []);
	},

	async sendAgentMessage(
		businessId: string,
		content: string,
		pageContext?: string
	): Promise<{
		userMessage: AgentMessageRecord;
		assistantMessage: AgentMessageRecord;
		system1Route?: SystemOneBatchResult;
		modelUsed?: string;
	}> {
		const data = await gql<{ sendAgentMessage: MutPayload }>(
			`mutation SendAgent($businessId: String!, $content: String!, $pageContext: String) {
				sendAgentMessage(businessId: $businessId, content: $content, pageContext: $pageContext) {
					ok dataJson undoToken auditHash
				}
			}`,
			{ businessId, content, pageContext: pageContext ?? null },
			'sendAgentMessage'
		);
		recordMutReceipt('sendAgentMessage', data.sendAgentMessage);
		return parseJson(data.sendAgentMessage.dataJson, {} as never);
	},

	async streamAgUiAgent(
		businessId: string,
		content: string,
		pageContext: string | undefined,
		onEvent: (frame: AgUiEventFrame) => void
	): Promise<{
		userMessage: AgentMessageRecord;
		assistantMessage: AgentMessageRecord;
	} | null> {
		const query = `mutation SendAgent($businessId: String!, $content: String!, $pageContext: String) {
			sendAgentMessage(businessId: $businessId, content: $content, pageContext: $pageContext) {
				ok dataJson undoToken auditHash
			}
		}`;
		const res = await fetch('/ag-ui', {
			method: 'POST',
			headers: {
				'Content-Type': 'application/json',
				Accept: 'text/event-stream'
			},
			body: JSON.stringify({
				threadId: `pomelli-${businessId}`,
				runId: `run-${Date.now()}`,
				messages: [{ id: `u-${Date.now()}`, role: 'user', content }],
				forwardedProps: {
					gapql: {
						query,
						variables: { businessId, content, pageContext: pageContext ?? null },
						extensions: { gap: { features: ['executionReceipt'] } }
					}
				}
			})
		});
		if (!res.ok || !res.body) return null;
		const reader = res.body.getReader();
		const decoder = new TextDecoder();
		let buf = '';
		let parsedResult: { userMessage: AgentMessageRecord; assistantMessage: AgentMessageRecord } | null = null;
		while (true) {
			const { value, done } = await reader.read();
			if (done) break;
			buf += decoder.decode(value, { stream: true });
			const chunks = buf.split('\n\n');
			buf = chunks.pop() ?? '';
			for (const chunk of chunks) {
				const dataLine = chunk
					.split('\n')
					.find((l) => l.startsWith('data:'));
				if (!dataLine) continue;
				const rawJson = dataLine.slice(5).trim();
				if (!rawJson) continue;
				try {
					const payload = JSON.parse(rawJson) as Record<string, unknown>;
					const evtType = String(payload.type ?? 'EVENT');
					onEvent({ type: evtType, payload });
					// Extract GraphQL result from TOOL_CALL_RESULT or STATE_SNAPSHOT
					const candidate =
						typeof payload.content === 'string'
							? parseJson<Record<string, unknown>>(payload.content, {})
							: (payload.snapshot as Record<string, unknown> | undefined) ?? payload;
					const mutNode =
						((candidate.data as Record<string, unknown> | undefined)?.sendAgentMessage as MutPayload | undefined) ??
						(candidate.sendAgentMessage as MutPayload | undefined);
					if (mutNode?.dataJson) {
						recordMutReceipt('sendAgentMessage (AG-UI)', mutNode);
						parsedResult = parseJson(mutNode.dataJson, null);
					}
				} catch {
					// ignore non-JSON keepalive
				}
			}
		}
		return parsedResult;
	},

	// REA Parity, Ledger, Audit, MCP, A2A
	async getReaLedger(): Promise<{ ledger: string; summary: Record<string, unknown> | null }> {
		const data = await gql<{ reaLedger: { ledger: string; summaryJson: string } }>(
			`query ReaLedger { reaLedger { ledger summaryJson } }`,
			{},
			'reaLedger'
		);
		return {
			ledger: data.reaLedger.ledger,
			summary: parseJson(data.reaLedger.summaryJson, null)
		};
	},

	async getReaParity<T = Record<string, unknown>>(): Promise<T> {
		const data = await gql<{ reaParity: { itemJson: string } }>(
			`query ReaParity { reaParity { itemJson } }`,
			{},
			'reaParity'
		);
		return parseJson<T>(data.reaParity.itemJson, {} as T);
	},

	async getAuditTrail(limit = 20) {
		const data = await gql<{
			auditTrail: Array<{ seq: number; action: string; resource: string; decision: string; hash: string; timestamp: string }>;
		}>(
			`query AuditTrail($limit: Int) { auditTrail(limit: $limit) { seq action resource decision hash timestamp } }`,
			{ limit },
			'auditTrail'
		);
		return data.auditTrail;
	},

	async undoLastAction(token?: string): Promise<{ ok: boolean; message: string }> {
		const data = await gql<{ undoLastAction: { ok: boolean; message: string } }>(
			`mutation Undo($token: String) { undoLastAction(compensationToken: $token) { ok message } }`,
			{ token: token ?? null },
			'undoLastAction'
		);
		return data.undoLastAction;
	},

	async getAgentCard(): Promise<A2aAgentCard> {
		return rawClient.agentCard();
	},

	async listMcpTools(): Promise<McpToolDefinition[]> {
		return rawClient.listMcpTools();
	},

	async setAppSetting(key: string, value: unknown): Promise<void> {
		await gql(
			`mutation SetSetting($key: String!, $valueJson: String!) { setAppSetting(key: $key, valueJson: $valueJson) { ok } }`,
			{ key, valueJson: JSON.stringify(value) },
			'setAppSetting'
		);
	},

	async transcribeAudio(
		audioBase64: string,
		mimeType?: string,
		lang?: string
	): Promise<{ ok: boolean; text: string; engine?: string; latencyMs?: number; error?: string }> {
		const data = await gql<{ transcribeAudio: { found: boolean; itemJson: string } }>(
			`query TranscribeAudio($audioBase64: String!, $mimeType: String, $lang: String) {
				transcribeAudio(audioBase64: $audioBase64, mimeType: $mimeType, lang: $lang) { found itemJson }
			}`,
			{
				audioBase64,
				mimeType: mimeType ?? null,
				lang: lang ?? null
			},
			'transcribeAudio'
		);
		return parseJson(data.transcribeAudio.itemJson, {
			ok: data.transcribeAudio.found,
			text: ''
		});
	}
};
