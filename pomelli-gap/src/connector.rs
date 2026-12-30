use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};

use futures_util::stream;
use gap_core::error::{NgcErrorCode, NgcErrorInfo};
use gap_ngc_sdk::connector::{BoxStream, CallScope, Connector, NgcResult};
use gap_ngc_sdk::error::{json_map_to_prost_struct, prost_struct_to_json_map_strict};
use gap_proto::NGC_WIRE_VERSION;
use gap_proto::ngc::v1::{
    Capabilities as ProtoCapabilities, Complete, ConnectorDescription, DescribeRequest,
    DescribeResponse, Example, HealthRequest, HealthResponse, Limits, MetaSummary, MutateRequest,
    MutateResponse, MutationOutcome, OpKind, OperationDescriptor, Protocol as ProtoProtocol,
    QueryRequest, QueryResponse, RowSetChunk, ServingStatus, SideEffectHint, query_response,
};
use gap_sec::crypto::{blake3_hash, hex_encode};
use serde_json::{Map, Value, json};

use crate::a2a_agent::PomelliA2aAgent;
use crate::crawler::scrape_product_url;
use crate::db::PomelliDb;
use crate::growth::{analyze_html_seo_deterministic, run_ad_compliance, run_cro_copy, run_seo_audit};
use crate::policy::{PomelliAuditChain, PomelliSafetyProfile};
use crate::providers::{list_provider_models, test_provider};
use crate::s1_bridge::evaluate_system1_batch;
use crate::studio::{
    build_rea_parity, create_business_with_dna, generate_campaign, generate_photoshoot,
    generate_video, generate_website_version, list_campaigns_with_suggestions, read_rea_ledger,
    suggest_photoshoot_templates, upsert_brand_book_full,
};

pub const POMELLI_SCHEMA_SDL: &str = r#"
type GapRuntimeStatus {
  gapVersion: String!
  branchId: String!
  safetyProfile: String!
  snapshotGeneration: Int!
  udsSocket: String!
  httpEndpoint: String!
  s1Router: String!
  usingS1: Boolean!
  auditEntries: Int!
  operationsCount: Int!
  protocols: [String!]!
}

type BootstrapPayload {
  businessesJson: String!
  activeBusinessJson: String!
  providersJson: String!
  routesJson: String!
  bannerDismissed: Boolean!
  gapStatus: GapRuntimeStatus!
}

type BusinessSummary {
  id: String!
  name: String!
  url: String!
  tagline: String!
  isActive: Boolean!
  updatedAt: String!
  dataJson: String!
}

type CatalogSummary {
  id: String!
  businessId: String!
  title: String!
  price: String!
  category: String!
  isService: Boolean!
  dataJson: String!
}

type AssetSummary {
  id: String!
  businessId: String!
  kind: String!
  title: String!
  mimeType: String!
  source: String!
  width: Int!
  height: Int!
  dataJson: String!
}

type CampaignListPayload {
  suggestionsJson: String!
  campaignsJson: String!
  count: Int!
}

type JsonListPayload {
  itemsJson: String!
  count: Int!
}

type JsonItemPayload {
  found: Boolean!
  itemJson: String!
  businessJson: String!
}

type WebsiteQueryPayload {
  versionsJson: String!
  websiteJson: String!
  businessJson: String!
  seoScore: Int
}

type ProvidersPayload {
  providersJson: String!
  routesJson: String!
}

type ProviderModelsPayload {
  ok: Boolean!
  models: [String!]!
  source: String!
  error: String
}

type ReaLedgerPayload {
  ledger: String!
  summaryJson: String!
}

type AuditEntryInfo {
  seq: Int!
  action: String!
  resource: String!
  decision: String!
  hash: String!
  timestamp: String!
}

type JsonMutationResult {
  ok: Boolean!
  dataJson: String!
  undoToken: String
  auditHash: String!
}

type DeleteResult {
  ok: Boolean!
  message: String!
  auditHash: String!
}

type Query {
  """Load initial Pomelli workspace state (businesses, providers, routes, banner, GAP status)."""
  bootstrap: BootstrapPayload! @cost(weight: 1)
  """Inspect live native GraphProtocol (GAP v2.2.0) runtime metadata."""
  gapStatus: GapRuntimeStatus! @cost(weight: 1)
  """List all business profiles ordered with active profile first."""
  businesses: [BusinessSummary!]! @cost(weight: 1)
  """Fetch one business profile by id."""
  business(id: String!): BusinessSummary @cost(weight: 1)
  """Export a full JSON bundle of a business profile and all studio records."""
  exportBusiness(id: String!): String! @cost(weight: 2)
  """List catalog products and services for a business."""
  catalog(businessId: String!): [CatalogSummary!]! @cost(weight: 1)
  """List assets for a business."""
  assets(businessId: String!): [AssetSummary!]! @cost(weight: 1)
  """List campaigns and editorial campaign suggestions for a business."""
  campaigns(businessId: String!): CampaignListPayload! @cost(weight: 1)
  """List generated photoshoots for a business."""
  photoshoots(businessId: String!): JsonListPayload! @cost(weight: 1)
  """List generated promo videos for a business."""
  videos(businessId: String!): JsonListPayload! @cost(weight: 1)
  """Fetch a brand book by businessId or public slug."""
  brandBook(businessId: String, slug: String): JsonItemPayload! @cost(weight: 1)
  """Fetch website versions for a business or one public version by slug."""
  websites(businessId: String, slug: String, version: Int): WebsiteQueryPayload! @cost(weight: 1)
  """List Growth/SEO/CRO/Compliance reports for a business."""
  growthReports(businessId: String!, kind: String): JsonListPayload! @cost(weight: 1)
  """List all configured providers (API keys masked) and capability routes."""
  providers: ProvidersPayload! @cost(weight: 1)
  """Discover available models for a configured provider."""
  providerModels(id: String!): ProviderModelsPayload! @cost(weight: 1)
  """List Pomelli Agent conversation history for a business."""
  agentMessages(businessId: String!): JsonListPayload! @cost(weight: 1)
  """Read the REA finding ledger and summary."""
  reaLedger: ReaLedgerPayload! @cost(weight: 1)
  """Read the 1:1 visual parity audit matrix and screenshot availability."""
  reaParity: JsonItemPayload! @cost(weight: 1)
  """Read recent BLAKE3-chained tamper-evident audit records."""
  auditTrail(limit: Int): [AuditEntryInfo!]! @cost(weight: 1)
  """Transcribe recorded microphone audio locally via GAP Whisper STT (offline-safe for Omni Browser)."""
  transcribeAudio(audioBase64: String!, mimeType: String, lang: String): JsonItemPayload! @cost(weight: 3)
}

type Mutation {
  """Create a Business Profile from URL crawl (SSRF-safe, spotlighted) or manual input."""
  createBusiness(url: String, name: String, crawl: Boolean, payloadJson: String): JsonMutationResult! @cost(weight: 3) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Update Business Profile DNA fields."""
  updateBusiness(id: String!, patchJson: String!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Switch the active Business Profile."""
  activateBusiness(id: String!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Delete a Business Profile (restorable via undoLastAction)."""
  deleteBusiness(id: String!): DeleteResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """IRREVERSIBLE purge of a Business Profile requiring explicit approval."""
  purgeBusiness(id: String!, approved: Boolean): DeleteResult! @cost(weight: 2) @sideEffect(level: IRREVERSIBLE)
  """Create a product or service catalog item."""
  createCatalogItem(businessId: String!, payloadJson: String!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Scrape and import a product item from a public URL."""
  importCatalogFromUrl(businessId: String!, url: String!): JsonMutationResult! @cost(weight: 2) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Update a catalog item."""
  updateCatalogItem(id: String!, patchJson: String!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Delete a catalog item."""
  deleteCatalogItem(id: String!): DeleteResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Save an uploaded, URL, or studio asset."""
  createAsset(businessId: String!, payloadJson: String!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Delete an asset."""
  deleteAsset(id: String!): DeleteResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Generate a campaign brief and 4 editorial creatives using active framework & System-1 check."""
  generateCampaign(businessId: String!, payloadJson: String!): JsonMutationResult! @cost(weight: 4) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Delete a campaign."""
  deleteCampaign(id: String!): DeleteResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Update a campaign creative layout or copy."""
  updateCreative(id: String!, patchJson: String!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Generate a photoshoot session (guided 1..6 templates or flexible)."""
  generatePhotoshoot(businessId: String!, payloadJson: String!): JsonMutationResult! @cost(weight: 3) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Auto-pick 6 photoshoot templates via System-1."""
  suggestPhotoshootTemplates(businessId: String!, payloadJson: String!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Generate a 4-mode promo video storyboard."""
  generateVideo(businessId: String!, payloadJson: String!): JsonMutationResult! @cost(weight: 3) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Persist exported WebM video data URL on a promo video record."""
  updateVideoData(id: String!, videoDataUrl: String!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Create or update a Brand Book (5 sections, cover, publish toggle)."""
  upsertBrandBook(businessId: String!, payloadJson: String!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Generate a new Website version auto-enriched with SEO Meta/OG/JSON-LD."""
  generateWebsite(businessId: String!, payloadJson: String!): JsonMutationResult! @cost(weight: 4) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Publish or unpublish a Website version."""
  setWebsitePublished(id: String!, published: Boolean!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Delete a Website version."""
  deleteWebsite(id: String!): DeleteResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Run deterministic SEO/GEO/Unslop/JSON-LD/llms.txt audit."""
  runSeoAudit(businessId: String!, payloadJson: String!): JsonMutationResult! @cost(weight: 2) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Run CRO copy audit or generate multi-platform Ad Testing Pack."""
  runCroCopy(businessId: String!, payloadJson: String!): JsonMutationResult! @cost(weight: 2) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Run deterministic AI Ad Compliance Pre-Flight check."""
  runAdCompliance(businessId: String!, payloadJson: String!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Delete a Growth/SEO/CRO/Compliance report."""
  deleteGrowthReport(id: String!): DeleteResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Create or update a provider configuration (preserves masked secrets)."""
  upsertProvider(payloadJson: String!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Delete a provider configuration."""
  deleteProvider(id: String!): DeleteResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Test connectivity and latency for a provider."""
  testProvider(id: String!): JsonMutationResult! @cost(weight: 2) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Save capability routing table (chat, vision, system1, image, video)."""
  saveCapabilityRoutes(routesJson: String!): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Evaluate a batched System-1 decision query (noul/choice/score)."""
  evaluateSystem1(stateJson: String!, questionsJson: String!, confidenceThreshold: Float): JsonMutationResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Send a message to Pomelli Agent (System-1 routing + Brand-aware LLM reply)."""
  sendAgentMessage(businessId: String!, content: String!, attachmentsJson: String, pageContext: String): JsonMutationResult! @cost(weight: 2) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Persist an app setting key/value JSON."""
  setAppSetting(key: String!, valueJson: String!): DeleteResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
  """Rollback a previous reversible mutation (GAP Saga @compensate)."""
  undoLastAction(compensationToken: String): DeleteResult! @cost(weight: 1) @sideEffect(level: REVERSIBLE) @compensate(with: "undoLastAction")
}
"#;

const MAX_REPLAY_CACHE: usize = 256;

#[derive(Debug, Clone)]
pub struct RuntimeMetaSnapshot {
    pub safety_profile: PomelliSafetyProfile,
    pub snapshot_generation: u64,
    pub uds_socket: String,
    pub http_endpoint: String,
    pub s1_router: String,
    pub using_s1: bool,
}

impl Default for RuntimeMetaSnapshot {
    fn default() -> Self {
        Self {
            safety_profile: PomelliSafetyProfile::Standard,
            snapshot_generation: 1,
            uds_socket: String::new(),
            http_endpoint: "http://127.0.0.1:4173".to_owned(),
            s1_router: "baseline".to_owned(),
            using_s1: false,
        }
    }
}

type ReplayCache = Arc<Mutex<(VecDeque<String>, HashMap<String, Map<String, Value>>)>>;

#[derive(Clone)]
pub struct PomelliConnector {
    db: PomelliDb,
    audit: PomelliAuditChain,
    a2a: PomelliA2aAgent,
    project_root: PathBuf,
    meta: Arc<RwLock<RuntimeMetaSnapshot>>,
    spec_hash: String,
    replay_cache: ReplayCache,
}

impl std::fmt::Debug for PomelliConnector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PomelliConnector")
            .field("spec_hash", &self.spec_hash)
            .finish_non_exhaustive()
    }
}

impl PomelliConnector {
    #[must_use]
    pub fn new(
        db: PomelliDb,
        audit: PomelliAuditChain,
        a2a: PomelliA2aAgent,
        project_root: PathBuf,
        meta: Arc<RwLock<RuntimeMetaSnapshot>>,
    ) -> Self {
        let spec_hash = hex_encode(&blake3_hash(POMELLI_SCHEMA_SDL.as_bytes()));
        Self {
            db,
            audit,
            a2a,
            project_root,
            meta,
            spec_hash,
            replay_cache: Arc::new(Mutex::new((VecDeque::new(), HashMap::new()))),
        }
    }

    fn status_map(&self) -> Map<String, Value> {
        let m = self
            .meta
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let val = json!({
            "gapVersion": "2.2.0",
            "branchId": "pomelli",
            "safetyProfile": m.safety_profile.as_str(),
            "snapshotGeneration": m.snapshot_generation,
            "udsSocket": m.uds_socket,
            "httpEndpoint": m.http_endpoint,
            "s1Router": m.s1_router,
            "usingS1": m.using_s1,
            "auditEntries": self.audit.len(),
            "operationsCount": build_operation_descriptors().len(),
            "protocols": ["GAP-QL", "MCP", "A2A v1.0", "AG-UI v1.0", "NGC-UDS", "W3C-VC-v2"],
        });
        val.as_object().cloned().unwrap_or_default()
    }

    fn remember_replay(&self, key: String, result: &Map<String, Value>) {
        let mut cache = self
            .replay_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if cache.1.contains_key(&key) {
            return;
        }
        if cache.0.len() >= MAX_REPLAY_CACHE
            && let Some(old) = cache.0.pop_front()
        {
            cache.1.remove(&old);
        }
        cache.0.push_back(key.clone());
        cache.1.insert(key, result.clone());
    }

    async fn exec_query(&self, raw_op: &str, args: &Map<String, Value>) -> NgcResult<Vec<Map<String, Value>>> {
        let op = raw_op.strip_prefix("pomelli.").unwrap_or(raw_op);
        match op {
            "gapStatus" => Ok(vec![self.status_map()]),
            "bootstrap" => {
                let businesses = self.db.list_businesses().map_err(err_internal)?;
                let active = self.db.get_active_business().map_err(err_internal)?;
                let providers = self.db.list_providers_view().map_err(err_internal)?;
                let routes = self.db.list_routes_view().map_err(err_internal)?;
                let banner = self
                    .db
                    .get_setting("banner_dismissed", json!(false))
                    .map_err(err_internal)?
                    .as_bool()
                    .unwrap_or(false);
                let mut m = Map::new();
                m.insert("businessesJson".to_owned(), Value::String(json_s(&businesses)));
                m.insert("activeBusinessJson".to_owned(), Value::String(json_s(&active)));
                m.insert("providersJson".to_owned(), Value::String(json_s(&providers)));
                m.insert("routesJson".to_owned(), Value::String(json_s(&routes)));
                m.insert("bannerDismissed".to_owned(), Value::Bool(banner));
                m.insert("gapStatus".to_owned(), Value::Object(self.status_map()));
                Ok(vec![m])
            }
            "businesses" => {
                let list = self.db.list_businesses().map_err(err_internal)?;
                Ok(list.into_iter().map(business_summary_map).collect())
            }
            "business" => {
                let id = req_str(args, "id")?;
                match self.db.get_business(&id).map_err(err_internal)? {
                    Some(b) => Ok(vec![business_summary_map(b)]),
                    None => Ok(Vec::new()),
                }
            }
            "exportBusiness" => {
                let id = req_str(args, "id")?;
                let bundle = self
                    .db
                    .export_business_bundle(&id)
                    .map_err(err_internal)?
                    .ok_or_else(|| NgcErrorInfo::new(NgcErrorCode::NotFound, "business not found"))?;
                let mut m = Map::new();
                m.insert("value".to_owned(), Value::String(json_s(&bundle)));
                Ok(vec![m])
            }
            "catalog" => {
                let bid = req_str(args, "businessId")?;
                let items = self.db.list_catalog(&bid).map_err(err_internal)?;
                Ok(items
                    .into_iter()
                    .map(|v| {
                        let mut m = Map::new();
                        m.insert("id".to_owned(), v.get("id").cloned().unwrap_or(json!("")));
                        m.insert("businessId".to_owned(), v.get("businessId").cloned().unwrap_or(json!("")));
                        m.insert("title".to_owned(), v.get("title").cloned().unwrap_or(json!("")));
                        m.insert("price".to_owned(), v.get("price").cloned().unwrap_or(json!("")));
                        m.insert("category".to_owned(), v.get("category").cloned().unwrap_or(json!("Product")));
                        m.insert("isService".to_owned(), v.get("isService").cloned().unwrap_or(json!(false)));
                        m.insert("dataJson".to_owned(), Value::String(json_s(&v)));
                        m
                    })
                    .collect())
            }
            "assets" => {
                let bid = req_str(args, "businessId")?;
                let items = self.db.list_assets(&bid).map_err(err_internal)?;
                Ok(items
                    .into_iter()
                    .map(|v| {
                        let mut m = Map::new();
                        m.insert("id".to_owned(), v.get("id").cloned().unwrap_or(json!("")));
                        m.insert("businessId".to_owned(), v.get("businessId").cloned().unwrap_or(json!("")));
                        m.insert("kind".to_owned(), v.get("kind").cloned().unwrap_or(json!("image")));
                        m.insert("title".to_owned(), v.get("title").cloned().unwrap_or(json!("")));
                        m.insert("mimeType".to_owned(), v.get("mimeType").cloned().unwrap_or(json!("image/png")));
                        m.insert("source".to_owned(), v.get("source").cloned().unwrap_or(json!("upload")));
                        m.insert("width".to_owned(), v.get("width").cloned().unwrap_or(json!(1080)));
                        m.insert("height".to_owned(), v.get("height").cloned().unwrap_or(json!(1080)));
                        m.insert("dataJson".to_owned(), Value::String(json_s(&v)));
                        m
                    })
                    .collect())
            }
            "campaigns" => {
                let bid = req_str(args, "businessId")?;
                let out = list_campaigns_with_suggestions(&self.db, &bid).map_err(err_internal)?;
                let cmps = out.get("campaigns").cloned().unwrap_or_else(|| json!([]));
                let sugs = out.get("suggestions").cloned().unwrap_or_else(|| json!([]));
                let count = cmps.as_array().map_or(0, Vec::len) as i64;
                let mut m = Map::new();
                m.insert("suggestionsJson".to_owned(), Value::String(json_s(&sugs)));
                m.insert("campaignsJson".to_owned(), Value::String(json_s(&cmps)));
                m.insert("count".to_owned(), json!(count));
                Ok(vec![m])
            }
            "photoshoots" => {
                let bid = req_str(args, "businessId")?;
                let list = self.db.list_photoshoots(&bid).map_err(err_internal)?;
                Ok(vec![json_list_map(&list)])
            }
            "videos" => {
                let bid = req_str(args, "businessId")?;
                let list = self.db.list_promo_videos(&bid).map_err(err_internal)?;
                Ok(vec![json_list_map(&list)])
            }
            "brandBook" => {
                let slug = opt_str(args, "slug");
                let bid = opt_str(args, "businessId");
                let (book, biz) = if let Some(s) = slug.filter(|x| !x.is_empty()) {
                    let b = self.db.get_brand_book_by_slug(&s).map_err(err_internal)?;
                    let owner = match b.as_ref().and_then(|x| x.get("businessId").and_then(Value::as_str)) {
                        Some(id) => self.db.get_business(id).map_err(err_internal)?,
                        None => None,
                    };
                    (b, owner)
                } else {
                    let owner = match bid.filter(|x| !x.is_empty()) {
                        Some(id) => self.db.get_business(&id).map_err(err_internal)?,
                        None => self.db.get_active_business().map_err(err_internal)?,
                    };
                    let b = match owner.as_ref().and_then(|x| x.get("id").and_then(Value::as_str)) {
                        Some(id) => self.db.get_brand_book(id).map_err(err_internal)?,
                        None => None,
                    };
                    (b, owner)
                };
                let mut m = Map::new();
                m.insert("found".to_owned(), Value::Bool(book.is_some()));
                m.insert("itemJson".to_owned(), Value::String(json_s(&book)));
                m.insert("businessJson".to_owned(), Value::String(json_s(&biz)));
                Ok(vec![m])
            }
            "websites" => {
                let slug = opt_str(args, "slug");
                let bid = opt_str(args, "businessId");
                let ver = args.get("version").and_then(Value::as_i64);
                let mut m = Map::new();
                if let Some(s) = slug.filter(|x| !x.is_empty()) {
                    let site = self.db.get_website_by_slug(&s, ver).map_err(err_internal)?;
                    let owner = match site.as_ref().and_then(|x| x.get("businessId").and_then(Value::as_str)) {
                        Some(id) => self.db.get_business(id).map_err(err_internal)?,
                        None => None,
                    };
                    m.insert("versionsJson".to_owned(), Value::String("[]".to_owned()));
                    m.insert("websiteJson".to_owned(), Value::String(json_s(&site)));
                    m.insert("businessJson".to_owned(), Value::String(json_s(&owner)));
                    m.insert("seoScore".to_owned(), Value::Null);
                } else {
                    let owner = match bid.filter(|x| !x.is_empty()) {
                        Some(id) => self.db.get_business(&id).map_err(err_internal)?,
                        None => self.db.get_active_business().map_err(err_internal)?,
                    };
                    let (versions, seo_score) = if let Some(ref b) = owner {
                        let id = b.get("id").and_then(Value::as_str).unwrap_or("");
                        let vers = self.db.list_websites(id).map_err(err_internal)?;
                        let cat = self.db.list_catalog(id).map_err(err_internal)?;
                        let score = vers.first().and_then(|v| {
                            let html = v.get("htmlContent").and_then(Value::as_str).unwrap_or("");
                            let url = b.get("url").and_then(Value::as_str).unwrap_or("https://pomelli.local");
                            analyze_html_seo_deterministic(html, url, b, &cat)
                                .get("overallScore")
                                .and_then(Value::as_i64)
                        });
                        (vers, score)
                    } else {
                        (Vec::new(), None)
                    };
                    m.insert("versionsJson".to_owned(), Value::String(json_s(&versions)));
                    m.insert("websiteJson".to_owned(), Value::String("null".to_owned()));
                    m.insert("businessJson".to_owned(), Value::String(json_s(&owner)));
                    m.insert("seoScore".to_owned(), seo_score.map_or(Value::Null, |s| json!(s)));
                }
                Ok(vec![m])
            }
            "growthReports" => {
                let bid = req_str(args, "businessId")?;
                let kind = opt_str(args, "kind");
                let list = self
                    .db
                    .list_growth_reports(&bid, kind.as_deref())
                    .map_err(err_internal)?;
                Ok(vec![json_list_map(&list)])
            }
            "providers" => {
                let providers = self.db.list_providers_view().map_err(err_internal)?;
                let routes = self.db.list_routes_view().map_err(err_internal)?;
                let mut m = Map::new();
                m.insert("providersJson".to_owned(), Value::String(json_s(&providers)));
                m.insert("routesJson".to_owned(), Value::String(json_s(&routes)));
                Ok(vec![m])
            }
            "providerModels" => {
                let id = req_str(args, "id")?;
                let res = list_provider_models(&self.db, &id).await;
                Ok(vec![res.as_object().cloned().unwrap_or_default()])
            }
            "agentMessages" => {
                let bid = req_str(args, "businessId")?;
                let list = self.db.list_agent_messages(&bid).map_err(err_internal)?;
                Ok(vec![json_list_map(&list)])
            }
            "reaLedger" => {
                let val = read_rea_ledger(&self.project_root);
                let mut m = Map::new();
                m.insert("ledger".to_owned(), val.get("ledger").cloned().unwrap_or(json!("")));
                m.insert("summaryJson".to_owned(), Value::String(json_s(val.get("summary").unwrap_or(&Value::Null))));
                Ok(vec![m])
            }
            "reaParity" => {
                let val = build_rea_parity(&self.project_root);
                let mut m = Map::new();
                m.insert("found".to_owned(), Value::Bool(true));
                m.insert("itemJson".to_owned(), Value::String(json_s(&val)));
                m.insert("businessJson".to_owned(), Value::String("null".to_owned()));
                Ok(vec![m])
            }
            "auditTrail" => {
                let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(30) as usize;
                let entries = self.audit.recent(limit);
                Ok(entries
                    .into_iter()
                    .map(|e| {
                        let mut m = Map::new();
                        m.insert("seq".to_owned(), json!(e.seq));
                        m.insert("action".to_owned(), json!(e.action));
                        m.insert("resource".to_owned(), json!(e.resource));
                        m.insert("decision".to_owned(), json!(e.decision));
                        m.insert("hash".to_owned(), json!(e.hash));
                        m.insert("timestamp".to_owned(), json!(e.timestamp));
                        m
                    })
                    .collect())
            }
            "transcribeAudio" => {
                let b64 = req_str(args, "audioBase64")?;
                let mime = opt_str(args, "mimeType");
                let lang = opt_str(args, "lang");
                let result = crate::speech::transcribe_audio_base64(
                    &b64,
                    mime.as_deref(),
                    lang.as_deref(),
                )
                .await;
                let ok = result.get("ok").and_then(Value::as_bool).unwrap_or(false);
                let mut m = Map::new();
                m.insert("found".to_owned(), Value::Bool(ok));
                m.insert("itemJson".to_owned(), Value::String(json_s(&result)));
                m.insert("businessJson".to_owned(), Value::String("null".to_owned()));
                Ok(vec![m])
            }
            other => Err(NgcErrorInfo::new(
                NgcErrorCode::NotFound,
                format!("unknown query operation `{other}`"),
            )),
        }
    }

    async fn exec_mutate(&self, raw_op: &str, args: &Map<String, Value>) -> NgcResult<Map<String, Value>> {
        let op = raw_op.strip_prefix("pomelli.").unwrap_or(raw_op);
        let profile = self
            .meta
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .safety_profile;

        // Deterministic safety profile enforcement (`INV-04`).
        if profile == PomelliSafetyProfile::Strict
            && op != "undoLastAction"
            && !args.get("approved").and_then(Value::as_bool).unwrap_or(false)
        {
            let e = self.audit.record(op, "pomelli", "DENY:strict");
            return Err(NgcErrorInfo::new(
                NgcErrorCode::PermissionDenied,
                format!("Strict safety profile blocks `{op}` without approval (audit={})", &e.hash[..12]),
            ));
        }

        match op {
            "createBusiness" => {
                let payload = parse_json_arg(args, "payloadJson")?;
                let res = create_business_with_dna(
                    &self.db,
                    opt_str(args, "url").as_deref(),
                    opt_str(args, "name").as_deref(),
                    args.get("crawl").and_then(Value::as_bool).unwrap_or(true),
                    &payload,
                )
                .await
                .map_err(err_internal)?;
                let undo = res.get("undoToken").and_then(Value::as_str).map(str::to_owned);
                let audit = self.audit.record("createBusiness", "businesses", "ALLOW");
                Ok(mut_result(&res, undo, &audit.hash))
            }
            "updateBusiness" => {
                let id = req_str(args, "id")?;
                let patch = parse_json_arg(args, "patchJson")?;
                let updated = self
                    .db
                    .update_business(&id, &patch)
                    .map_err(err_internal)?
                    .ok_or_else(|| NgcErrorInfo::new(NgcErrorCode::NotFound, "business not found"))?;
                let audit = self.audit.record("updateBusiness", &id, "ALLOW");
                Ok(mut_result(&json!({ "business": updated }), None, &audit.hash))
            }
            "activateBusiness" => {
                let id = req_str(args, "id")?;
                let biz = self
                    .db
                    .activate_business(&id)
                    .map_err(err_internal)?
                    .ok_or_else(|| NgcErrorInfo::new(NgcErrorCode::NotFound, "business not found"))?;
                let audit = self.audit.record("activateBusiness", &id, "ALLOW");
                Ok(mut_result(&json!({ "business": biz }), None, &audit.hash))
            }
            "deleteBusiness" => {
                let id = req_str(args, "id")?;
                let (ok, token) = self.db.delete_business(&id).map_err(err_internal)?;
                let audit = self.audit.record("deleteBusiness", &id, if ok { "ALLOW" } else { "NOOP" });
                Ok(del_result(ok, &format!("undoToken={token}"), &audit.hash))
            }
            "purgeBusiness" => {
                let approved = args.get("approved").and_then(Value::as_bool).unwrap_or(false);
                if !approved && profile != PomelliSafetyProfile::Permissive {
                    let audit = self.audit.record("purgeBusiness", "businesses", "DENY:approval_required");
                    return Err(NgcErrorInfo::new(
                        NgcErrorCode::PermissionDenied,
                        format!("IRREVERSIBLE purgeBusiness requires explicit approval=true (audit={})", &audit.hash[..12]),
                    ));
                }
                let id = req_str(args, "id")?;
                let (ok, _) = self.db.delete_business(&id).map_err(err_internal)?;
                let audit = self.audit.record("purgeBusiness", &id, if ok { "ALLOW:approved" } else { "NOOP" });
                Ok(del_result(ok, if ok { "purged" } else { "not found" }, &audit.hash))
            }
            "createCatalogItem" => {
                let bid = req_str(args, "businessId")?;
                let payload = parse_json_arg(args, "payloadJson")?;
                let (item, token) = self.db.create_catalog_item(&bid, &payload).map_err(err_internal)?;
                let audit = self.audit.record("createCatalogItem", &bid, "ALLOW");
                Ok(mut_result(&json!({ "item": item }), Some(token), &audit.hash))
            }
            "importCatalogFromUrl" => {
                let bid = req_str(args, "businessId")?;
                let url = req_str(args, "url")?;
                let scraped = scrape_product_url(&url).await.map_err(err_internal)?;
                let (item, token) = self.db.create_catalog_item(&bid, &scraped).map_err(err_internal)?;
                let audit = self.audit.record("importCatalogFromUrl", &bid, "ALLOW");
                Ok(mut_result(&json!({ "item": item }), Some(token), &audit.hash))
            }
            "updateCatalogItem" => {
                let id = req_str(args, "id")?;
                let patch = parse_json_arg(args, "patchJson")?;
                let item = self
                    .db
                    .update_catalog_item(&id, &patch)
                    .map_err(err_internal)?
                    .ok_or_else(|| NgcErrorInfo::new(NgcErrorCode::NotFound, "catalog item not found"))?;
                let audit = self.audit.record("updateCatalogItem", &id, "ALLOW");
                Ok(mut_result(&json!({ "item": item }), None, &audit.hash))
            }
            "deleteCatalogItem" => {
                let id = req_str(args, "id")?;
                let ok = self.db.delete_catalog_item(&id).map_err(err_internal)?;
                let audit = self.audit.record("deleteCatalogItem", &id, "ALLOW");
                Ok(del_result(ok, if ok { "deleted" } else { "not found" }, &audit.hash))
            }
            "createAsset" => {
                let bid = req_str(args, "businessId")?;
                let payload = parse_json_arg(args, "payloadJson")?;
                let (asset, token) = self.db.create_asset(&bid, &payload).map_err(err_internal)?;
                let audit = self.audit.record("createAsset", &bid, "ALLOW");
                Ok(mut_result(&json!({ "asset": asset }), Some(token), &audit.hash))
            }
            "deleteAsset" => {
                let id = req_str(args, "id")?;
                let ok = self.db.delete_asset(&id).map_err(err_internal)?;
                let audit = self.audit.record("deleteAsset", &id, "ALLOW");
                Ok(del_result(ok, if ok { "deleted" } else { "not found" }, &audit.hash))
            }
            "generateCampaign" => {
                let bid = req_str(args, "businessId")?;
                let payload = parse_json_arg(args, "payloadJson")?;
                let res = generate_campaign(&self.db, &bid, &payload).await.map_err(err_internal)?;
                let undo = res.get("undoToken").and_then(Value::as_str).map(str::to_owned);
                let audit = self.audit.record("generateCampaign", &bid, "ALLOW");
                Ok(mut_result(&res, undo, &audit.hash))
            }
            "deleteCampaign" => {
                let id = req_str(args, "id")?;
                let ok = self.db.delete_campaign(&id).map_err(err_internal)?;
                let audit = self.audit.record("deleteCampaign", &id, "ALLOW");
                Ok(del_result(ok, if ok { "deleted" } else { "not found" }, &audit.hash))
            }
            "updateCreative" => {
                let id = req_str(args, "id")?;
                let patch = parse_json_arg(args, "patchJson")?;
                let cr = self
                    .db
                    .update_creative(&id, &patch)
                    .map_err(err_internal)?
                    .ok_or_else(|| NgcErrorInfo::new(NgcErrorCode::NotFound, "creative not found"))?;
                let audit = self.audit.record("updateCreative", &id, "ALLOW");
                Ok(mut_result(&json!({ "creative": cr }), None, &audit.hash))
            }
            "generatePhotoshoot" => {
                let bid = req_str(args, "businessId")?;
                let payload = parse_json_arg(args, "payloadJson")?;
                let res = generate_photoshoot(&self.db, &bid, &payload).await.map_err(err_internal)?;
                let undo = res.get("undoToken").and_then(Value::as_str).map(str::to_owned);
                let audit = self.audit.record("generatePhotoshoot", &bid, "ALLOW");
                Ok(mut_result(&res, undo, &audit.hash))
            }
            "suggestPhotoshootTemplates" => {
                let bid = req_str(args, "businessId")?;
                let payload = parse_json_arg(args, "payloadJson")?;
                let res = suggest_photoshoot_templates(&self.db, &bid, &payload)
                    .await
                    .map_err(err_internal)?;
                let audit = self.audit.record("suggestPhotoshootTemplates", &bid, "ALLOW");
                Ok(mut_result(&res, None, &audit.hash))
            }
            "generateVideo" => {
                let bid = req_str(args, "businessId")?;
                let payload = parse_json_arg(args, "payloadJson")?;
                let res = generate_video(&self.db, &bid, &payload).await.map_err(err_internal)?;
                let undo = res.get("undoToken").and_then(Value::as_str).map(str::to_owned);
                let audit = self.audit.record("generateVideo", &bid, "ALLOW");
                Ok(mut_result(&res, undo, &audit.hash))
            }
            "updateVideoData" => {
                let id = req_str(args, "id")?;
                let data_url = req_str(args, "videoDataUrl")?;
                let video = self
                    .db
                    .update_promo_video_data(&id, &data_url)
                    .map_err(err_internal)?
                    .ok_or_else(|| NgcErrorInfo::new(NgcErrorCode::NotFound, "video not found"))?;
                let audit = self.audit.record("updateVideoData", &id, "ALLOW");
                Ok(mut_result(&json!({ "video": video }), None, &audit.hash))
            }
            "upsertBrandBook" => {
                let bid = req_str(args, "businessId")?;
                let payload = parse_json_arg(args, "payloadJson")?;
                let res = upsert_brand_book_full(&self.db, &bid, &payload).map_err(err_internal)?;
                let audit = self.audit.record("upsertBrandBook", &bid, "ALLOW");
                Ok(mut_result(&res, None, &audit.hash))
            }
            "generateWebsite" => {
                let bid = req_str(args, "businessId")?;
                let payload = parse_json_arg(args, "payloadJson")?;
                let res = generate_website_version(&self.db, &bid, &payload)
                    .await
                    .map_err(err_internal)?;
                let undo = res.get("undoToken").and_then(Value::as_str).map(str::to_owned);
                let audit = self.audit.record("generateWebsite", &bid, "ALLOW");
                Ok(mut_result(&res, undo, &audit.hash))
            }
            "setWebsitePublished" => {
                let id = req_str(args, "id")?;
                let published = args.get("published").and_then(Value::as_bool).unwrap_or(false);
                let ver = self
                    .db
                    .set_website_published(&id, published)
                    .map_err(err_internal)?
                    .ok_or_else(|| NgcErrorInfo::new(NgcErrorCode::NotFound, "website not found"))?;
                let audit = self.audit.record("setWebsitePublished", &id, "ALLOW");
                Ok(mut_result(&json!({ "version": ver }), None, &audit.hash))
            }
            "deleteWebsite" => {
                let id = req_str(args, "id")?;
                let ok = self.db.delete_website(&id).map_err(err_internal)?;
                let audit = self.audit.record("deleteWebsite", &id, "ALLOW");
                Ok(del_result(ok, if ok { "deleted" } else { "not found" }, &audit.hash))
            }
            "runSeoAudit" => {
                let bid = req_str(args, "businessId")?;
                let payload = parse_json_arg(args, "payloadJson")?;
                let res = run_seo_audit(&self.db, &bid, &payload).await.map_err(err_internal)?;
                let audit = self.audit.record("runSeoAudit", &bid, "ALLOW");
                Ok(mut_result(&res, None, &audit.hash))
            }
            "runCroCopy" => {
                let bid = req_str(args, "businessId")?;
                let payload = parse_json_arg(args, "payloadJson")?;
                let res = run_cro_copy(&self.db, &bid, &payload).await.map_err(err_internal)?;
                let audit = self.audit.record("runCroCopy", &bid, "ALLOW");
                Ok(mut_result(&res, None, &audit.hash))
            }
            "runAdCompliance" => {
                let bid = req_str(args, "businessId")?;
                let payload = parse_json_arg(args, "payloadJson")?;
                let res = run_ad_compliance(&self.db, &bid, &payload).await.map_err(err_internal)?;
                let audit = self.audit.record("runAdCompliance", &bid, "ALLOW");
                Ok(mut_result(&res, None, &audit.hash))
            }
            "deleteGrowthReport" => {
                let id = req_str(args, "id")?;
                let ok = self.db.delete_growth_report(&id).map_err(err_internal)?;
                let audit = self.audit.record("deleteGrowthReport", &id, "ALLOW");
                Ok(del_result(ok, if ok { "deleted" } else { "not found" }, &audit.hash))
            }
            "upsertProvider" => {
                let payload = parse_json_arg(args, "payloadJson")?;
                let prov = self.db.upsert_provider(&payload).map_err(err_internal)?;
                let audit = self.audit.record("upsertProvider", prov.get("id").and_then(Value::as_str).unwrap_or("provider"), "ALLOW");
                Ok(mut_result(&json!({ "provider": prov }), None, &audit.hash))
            }
            "deleteProvider" => {
                let id = req_str(args, "id")?;
                let ok = self.db.delete_provider(&id).map_err(err_internal)?;
                let audit = self.audit.record("deleteProvider", &id, "ALLOW");
                Ok(del_result(ok, if ok { "deleted" } else { "not found" }, &audit.hash))
            }
            "testProvider" => {
                let id = req_str(args, "id")?;
                let res = test_provider(&self.db, &id).await;
                let audit = self.audit.record("testProvider", &id, "ALLOW");
                Ok(mut_result(&res, None, &audit.hash))
            }
            "saveCapabilityRoutes" => {
                let routes_val = parse_json_arg(args, "routesJson")?;
                let arr = routes_val
                    .as_array()
                    .or_else(|| routes_val.get("routes").and_then(Value::as_array))
                    .cloned()
                    .unwrap_or_default();
                let saved = self.db.save_routes(&arr).map_err(err_internal)?;
                let audit = self.audit.record("saveCapabilityRoutes", "routes", "ALLOW");
                Ok(mut_result(&json!({ "routes": saved }), None, &audit.hash))
            }
            "evaluateSystem1" => {
                let state = parse_json_arg(args, "stateJson")?;
                let questions = parse_json_arg(args, "questionsJson")?;
                let threshold = args.get("confidenceThreshold").and_then(Value::as_f64);
                let res = evaluate_system1_batch(&self.db, &state, &questions, threshold).await;
                let audit = self.audit.record("evaluateSystem1", "system1", "ALLOW");
                Ok(mut_result(&res, None, &audit.hash))
            }
            "sendAgentMessage" => {
                let bid = req_str(args, "businessId")?;
                let content = req_str(args, "content")?;
                let attachments = args
                    .get("attachmentsJson")
                    .and_then(Value::as_str)
                    .and_then(|s| serde_json::from_str::<Value>(s).ok())
                    .unwrap_or_else(|| json!([]));
                let page_ctx = opt_str(args, "pageContext");
                let res = self
                    .a2a
                    .run_turn(Some(&bid), &content, attachments, page_ctx.as_deref())
                    .await
                    .map_err(err_internal)?;
                let audit = self.audit.record("sendAgentMessage", &bid, "ALLOW");
                Ok(mut_result(&res, None, &audit.hash))
            }
            "setAppSetting" => {
                let key = req_str(args, "key")?;
                let val = parse_json_arg(args, "valueJson")?;
                self.db.set_setting(&key, &val).map_err(err_internal)?;
                let audit = self.audit.record("setAppSetting", &key, "ALLOW");
                Ok(del_result(true, "saved", &audit.hash))
            }
            "undoLastAction" => {
                let tok = opt_str(args, "compensationToken");
                let (ok, msg) = self.db.undo_last_action(tok.as_deref()).map_err(err_internal)?;
                let audit = self.audit.record("undoLastAction", "saga", if ok { "ALLOW" } else { "NOOP" });
                Ok(del_result(ok, &msg, &audit.hash))
            }
            other => Err(NgcErrorInfo::new(
                NgcErrorCode::NotFound,
                format!("unknown mutation operation `{other}`"),
            )),
        }
    }
}

impl Connector for PomelliConnector {
    async fn describe(
        &self,
        request: DescribeRequest,
        _scope: CallScope,
    ) -> NgcResult<DescribeResponse> {
        if !request.known_spec_hash.is_empty() && request.known_spec_hash == self.spec_hash {
            return Ok(DescribeResponse {
                not_modified: true,
                description: None,
            });
        }
        let desc = ConnectorDescription {
            connector_id: "pomelli".to_owned(),
            connector_version: env!("CARGO_PKG_VERSION").to_owned(),
            ngc_version: NGC_WIRE_VERSION.to_owned(),
            protocol: ProtoProtocol::Mcp as i32,
            spec_hash: self.spec_hash.clone(),
            capabilities: Some(ProtoCapabilities {
                foreach_batch: true,
                idempotency: true,
                dry_run: true,
                ..ProtoCapabilities::default()
            }),
            limits: Some(Limits {
                max_batch_size: 32,
                max_in_flight: 64,
                max_page_size: 200,
                default_timeout_ms: 90_000,
                max_response_bytes: 16 * 1024 * 1024,
            }),
            schema_sdl: POMELLI_SCHEMA_SDL.to_owned(),
            operations: build_operation_descriptors(),
            meta: Some(MetaSummary {
                node_categories: vec![
                    "BusinessProfile".to_owned(),
                    "Campaign".to_owned(),
                    "Photoshoot".to_owned(),
                    "PromoVideo".to_owned(),
                    "GrowthReport".to_owned(),
                ],
                edge_predicates: vec![
                    "HAS_CATALOG_ITEM".to_owned(),
                    "HAS_ASSET".to_owned(),
                    "HAS_CAMPAIGN".to_owned(),
                    "HAS_GROWTH_REPORT".to_owned(),
                ],
                synopsis_hint: "Pomelli Open native GAP v2.2.0 subgraph: Business DNA, 43-template Photoshoot, 4-layout Campaigns, 4-mode Promo Video, Brand Book, SEO-enriched Websites, SEO/GEO/CRO/21-rule Ad Compliance, 15-provider LLM/Media Hub, System-1 routing, and AG-UI/A2A agent.".to_owned(),
            }),
            auth: None,
        };
        Ok(DescribeResponse {
            not_modified: false,
            description: Some(desc),
        })
    }

    async fn query(
        &self,
        request: QueryRequest,
        scope: CallScope,
    ) -> NgcResult<BoxStream<QueryResponse>> {
        if scope.cancel.is_cancelled() {
            return Err(NgcErrorInfo::new(NgcErrorCode::Cancelled, "query cancelled"));
        }
        let base_args = match request.arguments.as_ref() {
            Some(st) => prost_struct_to_json_map_strict(st)?,
            None => Map::new(),
        };
        let mut chunks = Vec::new();
        let mut total_rows = 0_u64;

        if request.foreach.is_empty() {
            let rows = self.exec_query(&request.operation, &base_args).await?;
            total_rows = rows.len() as u64;
            let proto_rows = rows.iter().map(json_map_to_prost_struct).collect();
            chunks.push(Ok(QueryResponse {
                chunk: Some(query_response::Chunk::Rows(RowSetChunk {
                    foreach_index: 0,
                    rows: proto_rows,
                    last_for_index: true,
                    error: None,
                })),
            }));
        } else {
            for vs in &request.foreach {
                let mut merged = base_args.clone();
                if let Some(ref vals) = vs.values {
                    for (k, v) in prost_struct_to_json_map_strict(vals)? {
                        merged.insert(k, v);
                    }
                }
                match self.exec_query(&request.operation, &merged).await {
                    Ok(rows) => {
                        total_rows += rows.len() as u64;
                        let proto_rows = rows.iter().map(json_map_to_prost_struct).collect();
                        chunks.push(Ok(QueryResponse {
                            chunk: Some(query_response::Chunk::Rows(RowSetChunk {
                                foreach_index: vs.index,
                                rows: proto_rows,
                                last_for_index: true,
                                error: None,
                            })),
                        }));
                    }
                    Err(err) => {
                        chunks.push(Ok(QueryResponse {
                            chunk: Some(query_response::Chunk::Rows(RowSetChunk {
                                foreach_index: vs.index,
                                rows: Vec::new(),
                                last_for_index: true,
                                error: Some(gap_ngc_sdk::error::ngc_error_to_proto(&err)),
                            })),
                        }));
                    }
                }
            }
        }

        chunks.push(Ok(QueryResponse {
            chunk: Some(query_response::Chunk::Complete(Complete {
                next_cursor: String::new(),
                truncated: false,
                rows_total: total_rows,
                upstream_calls: 1,
                latency_us: 100,
            })),
        }));
        Ok(Box::pin(stream::iter(chunks)))
    }

    async fn mutate(
        &self,
        request: MutateRequest,
        scope: CallScope,
    ) -> NgcResult<MutateResponse> {
        if scope.cancel.is_cancelled() {
            return Err(NgcErrorInfo::new(NgcErrorCode::Cancelled, "mutation cancelled"));
        }
        let idem_key = request
            .ctx
            .as_ref()
            .map(|c| c.idempotency_key.trim().to_owned())
            .filter(|k| !k.is_empty());

        if !request.dry_run
            && let Some(ref key) = idem_key
            && let Some(cached) = self
                .replay_cache
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .1
                .get(key)
                .cloned()
        {
            return Ok(MutateResponse {
                result: Some(json_map_to_prost_struct(&cached)),
                outcome: MutationOutcome::OutcomeApplied as i32,
                was_replayed: true,
                compensation_token: String::new(),
                error: None,
                dry_run_report: None,
            });
        }

        let args = match request.arguments.as_ref() {
            Some(st) => prost_struct_to_json_map_strict(st)?,
            None => Map::new(),
        };

        if request.dry_run {
            let op_name = request.operation.strip_prefix("pomelli.").unwrap_or(&request.operation);
            let mut dry = Map::new();
            dry.insert("ok".to_owned(), json!(true));
            dry.insert("dataJson".to_owned(), Value::String(json_s(&json!({ "dryRun": true, "operation": op_name }))));
            dry.insert("auditHash".to_owned(), Value::String("dry-run".to_owned()));
            return Ok(MutateResponse {
                result: Some(json_map_to_prost_struct(&dry)),
                outcome: MutationOutcome::OutcomeDryRun as i32,
                was_replayed: false,
                compensation_token: String::new(),
                error: None,
                dry_run_report: None,
            });
        }

        let res = self.exec_mutate(&request.operation, &args).await?;
        let comp_tok = res
            .get("undoToken")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if let Some(key) = idem_key {
            self.remember_replay(key, &res);
        }
        Ok(MutateResponse {
            result: Some(json_map_to_prost_struct(&res)),
            outcome: MutationOutcome::OutcomeApplied as i32,
            was_replayed: false,
            compensation_token: comp_tok,
            error: None,
            dry_run_report: None,
        })
    }

    async fn health(
        &self,
        _request: HealthRequest,
        _scope: CallScope,
    ) -> NgcResult<HealthResponse> {
        Ok(HealthResponse {
            status: ServingStatus::Serving as i32,
            version: NGC_WIRE_VERSION.to_owned(),
            details: None,
        })
    }
}

fn err_internal(msg: String) -> NgcErrorInfo {
    NgcErrorInfo::new(NgcErrorCode::Internal, msg)
}

fn req_str(args: &Map<String, Value>, key: &str) -> NgcResult<String> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| NgcErrorInfo::new(NgcErrorCode::InvalidArgument, format!("missing `{key}`")))
}

fn opt_str(args: &Map<String, Value>, key: &str) -> Option<String> {
    args.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn parse_json_arg(args: &Map<String, Value>, key: &str) -> NgcResult<Value> {
    let raw = args.get(key).and_then(Value::as_str).unwrap_or("{}");
    if raw.trim().is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str::<Value>(raw)
        .map_err(|e| NgcErrorInfo::new(NgcErrorCode::InvalidArgument, format!("invalid JSON in `{key}`: {e}")))
}

fn json_s<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "null".to_owned())
}

fn business_summary_map(v: Value) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("id".to_owned(), v.get("id").cloned().unwrap_or(json!("")));
    m.insert("name".to_owned(), v.get("name").cloned().unwrap_or(json!("")));
    m.insert("url".to_owned(), v.get("url").cloned().unwrap_or(json!("")));
    m.insert("tagline".to_owned(), v.get("tagline").cloned().unwrap_or(json!("")));
    m.insert("isActive".to_owned(), v.get("isActive").cloned().unwrap_or(json!(false)));
    m.insert("updatedAt".to_owned(), v.get("updatedAt").cloned().unwrap_or(json!("")));
    m.insert("dataJson".to_owned(), Value::String(json_s(&v)));
    m
}

fn json_list_map(list: &[Value]) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("itemsJson".to_owned(), Value::String(json_s(&list)));
    m.insert("count".to_owned(), json!(list.len() as i64));
    m
}

fn del_result(ok: bool, msg: &str, hash: &str) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("ok".to_owned(), Value::Bool(ok));
    m.insert("message".to_owned(), Value::String(msg.to_owned()));
    m.insert("auditHash".to_owned(), Value::String(hash.to_owned()));
    m
}

fn mut_result(data: &Value, undo: Option<String>, hash: &str) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("ok".to_owned(), Value::Bool(true));
    m.insert("dataJson".to_owned(), Value::String(json_s(data)));
    m.insert("undoToken".to_owned(), undo.map_or(Value::Null, Value::String));
    m.insert("auditHash".to_owned(), Value::String(hash.to_owned()));
    m
}

#[allow(clippy::too_many_arguments)]
fn mk_op(
    name: &str,
    kind: OpKind,
    desc: &str,
    cost: u32,
    side_effect: SideEffectHint,
    compensate_with: &str,
    example_q: &str,
) -> OperationDescriptor {
    OperationDescriptor {
        name: name.to_owned(),
        kind: kind as i32,
        description: desc.to_owned(),
        side_effect_hint: side_effect as i32,
        idempotent_hint: true,
        supports_dry_run: kind == OpKind::Mutation,
        compensation_operation: compensate_with.to_owned(),
        cost_weight: cost,
        examples: vec![Example {
            intent: desc.to_owned(),
            gapql: example_q.to_owned(),
            negative: false,
        }],
        ..OperationDescriptor::default()
    }
}

fn build_operation_descriptors() -> Vec<OperationDescriptor> {
    vec![
        mk_op("bootstrap", OpKind::Query, "Load workspace bootstrap state", 1, SideEffectHint::SeNone, "", "{ bootstrap { bannerDismissed gapStatus { gapVersion snapshotGeneration } } }"),
        mk_op("gapStatus", OpKind::Query, "Inspect native GAP v2.2.0 runtime status", 1, SideEffectHint::SeNone, "", "{ gapStatus { gapVersion branchId safetyProfile snapshotGeneration udsSocket s1Router usingS1 } }"),
        mk_op("businesses", OpKind::Query, "List business profiles", 1, SideEffectHint::SeNone, "", "{ businesses { id name url isActive } }"),
        mk_op("business", OpKind::Query, "Fetch one business profile", 1, SideEffectHint::SeNone, "", "{ business(id: \"biz_1\") { id name dataJson } }"),
        mk_op("exportBusiness", OpKind::Query, "Export business JSON bundle", 2, SideEffectHint::SeNone, "", "{ exportBusiness(id: \"biz_1\") }"),
        mk_op("catalog", OpKind::Query, "List catalog items", 1, SideEffectHint::SeNone, "", "{ catalog(businessId: \"biz_1\") { id title price category } }"),
        mk_op("assets", OpKind::Query, "List assets", 1, SideEffectHint::SeNone, "", "{ assets(businessId: \"biz_1\") { id kind title source } }"),
        mk_op("campaigns", OpKind::Query, "List campaigns and suggestions", 1, SideEffectHint::SeNone, "", "{ campaigns(businessId: \"biz_1\") { count suggestionsJson } }"),
        mk_op("photoshoots", OpKind::Query, "List photoshoots", 1, SideEffectHint::SeNone, "", "{ photoshoots(businessId: \"biz_1\") { count } }"),
        mk_op("videos", OpKind::Query, "List promo videos", 1, SideEffectHint::SeNone, "", "{ videos(businessId: \"biz_1\") { count } }"),
        mk_op("brandBook", OpKind::Query, "Fetch brand book", 1, SideEffectHint::SeNone, "", "{ brandBook(businessId: \"biz_1\") { found itemJson } }"),
        mk_op("websites", OpKind::Query, "Fetch website versions", 1, SideEffectHint::SeNone, "", "{ websites(businessId: \"biz_1\") { seoScore versionsJson } }"),
        mk_op("growthReports", OpKind::Query, "List growth/SEO/CRO/compliance reports", 1, SideEffectHint::SeNone, "", "{ growthReports(businessId: \"biz_1\") { count } }"),
        mk_op("providers", OpKind::Query, "List AI providers and capability routes", 1, SideEffectHint::SeNone, "", "{ providers { providersJson routesJson } }"),
        mk_op("providerModels", OpKind::Query, "List models for provider", 1, SideEffectHint::SeNone, "", "{ providerModels(id: \"ollama\") { ok models source } }"),
        mk_op("agentMessages", OpKind::Query, "List Pomelli Agent messages", 1, SideEffectHint::SeNone, "", "{ agentMessages(businessId: \"biz_1\") { count } }"),
        mk_op("reaLedger", OpKind::Query, "Read REA finding ledger", 1, SideEffectHint::SeNone, "", "{ reaLedger { ledger } }"),
        mk_op("reaParity", OpKind::Query, "Read 1:1 visual parity matrix", 1, SideEffectHint::SeNone, "", "{ reaParity { found itemJson } }"),
        mk_op("auditTrail", OpKind::Query, "Read BLAKE3 audit records", 1, SideEffectHint::SeNone, "", "{ auditTrail(limit: 20) { seq action resource decision hash } }"),
        mk_op("transcribeAudio", OpKind::Query, "Transcribe microphone audio locally via Whisper STT", 3, SideEffectHint::SeNone, "", "{ transcribeAudio(audioBase64: \"\", mimeType: \"audio/webm\") { found itemJson } }"),
        mk_op("createBusiness", OpKind::Mutation, "Create business profile from URL or manual", 3, SideEffectHint::SeReversible, "undoLastAction", "mutation { createBusiness(name: \"Demo\") { ok auditHash } }"),
        mk_op("updateBusiness", OpKind::Mutation, "Update business profile", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { updateBusiness(id: \"biz_1\", patchJson: \"{}\") { ok } }"),
        mk_op("activateBusiness", OpKind::Mutation, "Activate business profile", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { activateBusiness(id: \"biz_1\") { ok } }"),
        mk_op("deleteBusiness", OpKind::Mutation, "Delete business profile (undoable)", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { deleteBusiness(id: \"biz_1\") { ok } }"),
        mk_op("purgeBusiness", OpKind::Mutation, "IRREVERSIBLE purge business profile", 2, SideEffectHint::SeIrreversible, "", "mutation { purgeBusiness(id: \"biz_1\", approved: true) { ok } }"),
        mk_op("createCatalogItem", OpKind::Mutation, "Create catalog item", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { createCatalogItem(businessId: \"biz_1\", payloadJson: \"{\\\"title\\\":\\\"Tea\\\"}\") { ok } }"),
        mk_op("importCatalogFromUrl", OpKind::Mutation, "Import catalog item from URL", 2, SideEffectHint::SeReversible, "undoLastAction", "mutation { importCatalogFromUrl(businessId: \"biz_1\", url: \"https://example.com\") { ok } }"),
        mk_op("updateCatalogItem", OpKind::Mutation, "Update catalog item", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { updateCatalogItem(id: \"cat_1\", patchJson: \"{}\") { ok } }"),
        mk_op("deleteCatalogItem", OpKind::Mutation, "Delete catalog item", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { deleteCatalogItem(id: \"cat_1\") { ok } }"),
        mk_op("createAsset", OpKind::Mutation, "Create asset", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { createAsset(businessId: \"biz_1\", payloadJson: \"{}\") { ok } }"),
        mk_op("deleteAsset", OpKind::Mutation, "Delete asset", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { deleteAsset(id: \"ast_1\") { ok } }"),
        mk_op("generateCampaign", OpKind::Mutation, "Generate campaign and 4 creatives", 4, SideEffectHint::SeReversible, "undoLastAction", "mutation { generateCampaign(businessId: \"biz_1\", payloadJson: \"{\\\"prompt\\\":\\\"Launch\\\"}\") { ok } }"),
        mk_op("deleteCampaign", OpKind::Mutation, "Delete campaign", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { deleteCampaign(id: \"cmp_1\") { ok } }"),
        mk_op("updateCreative", OpKind::Mutation, "Update creative", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { updateCreative(id: \"crt_1\", patchJson: \"{}\") { ok } }"),
        mk_op("generatePhotoshoot", OpKind::Mutation, "Generate photoshoot", 3, SideEffectHint::SeReversible, "undoLastAction", "mutation { generatePhotoshoot(businessId: \"biz_1\", payloadJson: \"{}\") { ok } }"),
        mk_op("suggestPhotoshootTemplates", OpKind::Mutation, "System-1 auto-pick 6 photoshoot templates", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { suggestPhotoshootTemplates(businessId: \"biz_1\", payloadJson: \"{}\") { ok } }"),
        mk_op("generateVideo", OpKind::Mutation, "Generate promo video storyboard", 3, SideEffectHint::SeReversible, "undoLastAction", "mutation { generateVideo(businessId: \"biz_1\", payloadJson: \"{}\") { ok } }"),
        mk_op("updateVideoData", OpKind::Mutation, "Update promo video WebM data URL", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { updateVideoData(id: \"vid_1\", videoDataUrl: \"\") { ok } }"),
        mk_op("upsertBrandBook", OpKind::Mutation, "Upsert brand book", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { upsertBrandBook(businessId: \"biz_1\", payloadJson: \"{}\") { ok } }"),
        mk_op("generateWebsite", OpKind::Mutation, "Generate SEO-enriched website version", 4, SideEffectHint::SeReversible, "undoLastAction", "mutation { generateWebsite(businessId: \"biz_1\", payloadJson: \"{}\") { ok } }"),
        mk_op("setWebsitePublished", OpKind::Mutation, "Toggle website publish state", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { setWebsitePublished(id: \"web_1\", published: true) { ok } }"),
        mk_op("deleteWebsite", OpKind::Mutation, "Delete website version", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { deleteWebsite(id: \"web_1\") { ok } }"),
        mk_op("runSeoAudit", OpKind::Mutation, "Run SEO/GEO/Unslop audit", 2, SideEffectHint::SeReversible, "undoLastAction", "mutation { runSeoAudit(businessId: \"biz_1\", payloadJson: \"{}\") { ok } }"),
        mk_op("runCroCopy", OpKind::Mutation, "Run CRO audit or Ad Pack", 2, SideEffectHint::SeReversible, "undoLastAction", "mutation { runCroCopy(businessId: \"biz_1\", payloadJson: \"{}\") { ok } }"),
        mk_op("runAdCompliance", OpKind::Mutation, "Run AI ad compliance pre-flight", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { runAdCompliance(businessId: \"biz_1\", payloadJson: \"{}\") { ok } }"),
        mk_op("deleteGrowthReport", OpKind::Mutation, "Delete growth report", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { deleteGrowthReport(id: \"grp_1\") { ok } }"),
        mk_op("upsertProvider", OpKind::Mutation, "Create or update AI provider", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { upsertProvider(payloadJson: \"{}\") { ok } }"),
        mk_op("deleteProvider", OpKind::Mutation, "Delete provider", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { deleteProvider(id: \"custom\") { ok } }"),
        mk_op("testProvider", OpKind::Mutation, "Test provider connectivity", 2, SideEffectHint::SeReversible, "undoLastAction", "mutation { testProvider(id: \"ollama\") { ok } }"),
        mk_op("saveCapabilityRoutes", OpKind::Mutation, "Save capability routing table", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { saveCapabilityRoutes(routesJson: \"[]\") { ok } }"),
        mk_op("evaluateSystem1", OpKind::Mutation, "Evaluate System-1 decision batch", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { evaluateSystem1(stateJson: \"{}\", questionsJson: \"{}\") { ok } }"),
        mk_op("sendAgentMessage", OpKind::Mutation, "Send message to Pomelli Agent", 2, SideEffectHint::SeReversible, "undoLastAction", "mutation { sendAgentMessage(businessId: \"biz_1\", content: \"Hello\") { ok } }"),
        mk_op("setAppSetting", OpKind::Mutation, "Set app setting", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { setAppSetting(key: \"banner_dismissed\", valueJson: \"true\") { ok } }"),
        mk_op("undoLastAction", OpKind::Mutation, "Rollback previous reversible action", 1, SideEffectHint::SeReversible, "undoLastAction", "mutation { undoLastAction { ok message } }"),
    ]
}
