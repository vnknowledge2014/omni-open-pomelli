use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use uuid::Uuid;

/// Raw provider configuration row (holds `api_key`, never exposed over GraphQL directly).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderConfigRow {
    pub id: String,
    pub name: String,
    pub category: String,
    pub protocol: String,
    pub base_url: String,
    pub api_key: String,
    pub default_model: String,
    pub models: Vec<String>,
    pub capabilities: Vec<String>,
    pub extra_headers: Map<String, Value>,
    pub enabled: bool,
    pub updated_at: String,
}

impl ProviderConfigRow {
    #[must_use]
    pub fn to_view(&self) -> Value {
        let resolved = resolve_secret(&self.api_key);
        json!({
            "id": self.id,
            "name": self.name,
            "category": self.category,
            "protocol": self.protocol,
            "baseUrl": self.base_url,
            "apiKeyMasked": mask_api_key(&self.api_key),
            "hasApiKey": !resolved.is_empty() || !self.api_key.is_empty(),
            "defaultModel": self.default_model,
            "models": self.models,
            "capabilities": self.capabilities,
            "extraHeaders": self.extra_headers,
            "enabled": self.enabled,
            "updatedAt": self.updated_at,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityRouteRow {
    pub capability: String,
    pub provider_id: String,
    pub model: String,
    pub temperature: f64,
    pub confidence_threshold: f64,
}

#[derive(Debug, Clone)]
enum UndoRecord {
    DeleteRow {
        table: &'static str,
        id: String,
    },
    RestoreRow {
        table: &'static str,
        row: Value,
    },
}

#[derive(Clone)]
pub struct PomelliDb {
    conn: Arc<Mutex<Connection>>,
    undo_stack: Arc<Mutex<VecDeque<(String, UndoRecord)>>>,
}

impl std::fmt::Debug for PomelliDb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PomelliDb").finish_non_exhaustive()
    }
}

#[must_use]
pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

#[must_use]
pub fn new_id(prefix: &str) -> String {
    let raw = Uuid::new_v4().simple().to_string();
    format!("{prefix}_{}", &raw[..16])
}

#[must_use]
pub fn slugify(text: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-');
    let head: String = trimmed.chars().take(42).collect();
    let suffix = &Uuid::new_v4().simple().to_string()[..6];
    let base = if head.is_empty() { "brand" } else { head.as_str() };
    format!("{base}-{suffix}")
}

#[must_use]
pub fn mask_api_key(key: &str) -> String {
    if key.is_empty() {
        return String::new();
    }
    if key.starts_with("env://") {
        return key.to_owned();
    }
    if key.chars().count() <= 8 {
        return "***".to_owned();
    }
    let prefix: String = key.chars().take(4).collect();
    let chars: Vec<char> = key.chars().collect();
    let suffix: String = chars[chars.len() - 4..].iter().collect();
    format!("{prefix}***{suffix}")
}

#[must_use]
pub fn resolve_secret(key: &str) -> String {
    if key.is_empty() {
        return String::new();
    }
    if let Some(var) = key.strip_prefix("env://") {
        let name = var.trim();
        return std::env::var(name).unwrap_or_default();
    }
    key.to_owned()
}

fn parse_json_or(raw: &str, fallback: Value) -> Value {
    if raw.trim().is_empty() {
        return fallback;
    }
    serde_json::from_str(raw).unwrap_or(fallback)
}

fn parse_json_opt(raw: Option<String>) -> Value {
    raw.and_then(|s| {
        if s.trim().is_empty() {
            None
        } else {
            serde_json::from_str(&s).ok()
        }
    })
    .unwrap_or(Value::Null)
}

fn default_providers() -> Vec<ProviderConfigRow> {
    let ts = now_iso();
    let mk = |id: &str,
              name: &str,
              category: &str,
              protocol: &str,
              base_url: &str,
              api_key: &str,
              default_model: &str,
              models: &[&str],
              caps: &[&str],
              headers: Value,
              enabled: bool| ProviderConfigRow {
        id: id.to_owned(),
        name: name.to_owned(),
        category: category.to_owned(),
        protocol: protocol.to_owned(),
        base_url: base_url.to_owned(),
        api_key: api_key.to_owned(),
        default_model: default_model.to_owned(),
        models: models.iter().map(|s| (*s).to_owned()).collect(),
        capabilities: caps.iter().map(|s| (*s).to_owned()).collect(),
        extra_headers: headers.as_object().cloned().unwrap_or_default(),
        enabled,
        updated_at: ts.clone(),
    };
    vec![
        mk(
            "ollama",
            "Ollama (Local & :cloud)",
            "llm",
            "ollama",
            "http://127.0.0.1:11434",
            "",
            "gemma4:31b-cloud",
            &[
                "gemma4:31b-cloud",
                "gemma4:e4b",
                "gemma4-tuned:e4b",
                "kimi-k3.1-pro:cloud",
                "kimi-k3:cloud",
                "deepseek-v4-pro:cloud",
                "deepseek-v4.1-flash:cloud",
                "minimax-m3:cloud",
                "minimax-m3.1-flash:cloud",
                "glm-5.3:cloud",
                "glm-5.3-flash:cloud",
                "mistral-large-4:cloud",
                "nemotron-3-ultra:cloud",
            ],
            &["chat", "vision"],
            json!({}),
            true,
        ),
        mk(
            "ollama-systemone",
            "Ollama System-1 (Laya / D3 / Clef)",
            "system1",
            "ollama-systemone",
            "http://127.0.0.1:11434",
            "",
            "laya:322m-multilingual-bf16",
            &[
                "laya:322m-multilingual-bf16",
                "d3:2b-q8_0",
                "tev1:4b-q4_K_M",
                "kev:0.8b-q8_0",
                "clef:27b-cloud",
            ],
            &["system1"],
            json!({}),
            true,
        ),
        mk(
            "anthropic",
            "Anthropic (Claude)",
            "llm",
            "anthropic",
            "https://api.anthropic.com",
            "env://ANTHROPIC_API_KEY",
            "claude-sonnet-4-20250514",
            &[
                "claude-sonnet-4-20250514",
                "claude-opus-4-20250514",
                "claude-3-5-haiku-latest",
            ],
            &["chat", "vision"],
            json!({}),
            false,
        ),
        mk(
            "google",
            "Google (Gemini / Imagen / Veo)",
            "llm",
            "google",
            "https://generativelanguage.googleapis.com",
            "env://GEMINI_API_KEY",
            "gemini-2.5-pro",
            &[
                "gemini-2.5-pro",
                "gemini-2.5-flash",
                "imagen-3.0-generate-002",
                "veo-2.0-generate-001",
            ],
            &["chat", "vision", "image", "video"],
            json!({}),
            false,
        ),
        mk(
            "gemini-decision",
            "Google Gemini Decision (1 | 2)",
            "system1",
            "gemini-decision",
            "https://generativelanguage.googleapis.com",
            "env://GEMINI_API_KEY",
            "gemini-decision-2",
            &["gemini-decision-2", "gemini-decision-1"],
            &["system1"],
            json!({}),
            false,
        ),
        mk(
            "openai",
            "OpenAI (ChatGPT & GPT Image)",
            "llm",
            "openai",
            "https://api.openai.com/v1",
            "env://OPENAI_API_KEY",
            "gpt-4.1",
            &["gpt-4.1", "gpt-4.1-mini", "o4-mini", "gpt-image-1", "dall-e-3"],
            &["chat", "vision", "image"],
            json!({}),
            false,
        ),
        mk(
            "deepseek",
            "DeepSeek",
            "llm",
            "openai",
            "https://api.deepseek.com/v1",
            "env://DEEPSEEK_API_KEY",
            "deepseek-chat",
            &["deepseek-chat", "deepseek-reasoner"],
            &["chat"],
            json!({}),
            false,
        ),
        mk(
            "minimax",
            "MiniMax (LLM / Image / Hailuo Video)",
            "llm",
            "openai",
            "https://api.minimax.io/v1",
            "env://MINIMAX_API_KEY",
            "MiniMax-M1",
            &["MiniMax-M1", "MiniMax-Text-01", "image-01", "video-01"],
            &["chat", "vision", "image", "video"],
            json!({}),
            false,
        ),
        mk(
            "glm",
            "Zhipu GLM (BigModel / CogView / CogVideo)",
            "llm",
            "openai",
            "https://open.bigmodel.cn/api/paas/v4",
            "env://GLM_API_KEY",
            "glm-4.5",
            &["glm-4.5", "glm-4v-plus", "cogview-4", "cogvideox-2"],
            &["chat", "vision", "image", "video"],
            json!({}),
            false,
        ),
        mk(
            "9router",
            "9Router Gateway",
            "gateway",
            "openai",
            "http://127.0.0.1:20128/v1",
            "env://NINEROUTER_API_KEY",
            "auto",
            &["auto"],
            &["chat", "vision", "image"],
            json!({}),
            false,
        ),
        mk(
            "litellm",
            "LiteLLM Gateway",
            "gateway",
            "openai",
            "http://127.0.0.1:4000/v1",
            "env://LITELLM_API_KEY",
            "gpt-4.1",
            &["gpt-4.1", "claude-sonnet-4", "gemini-2.5-pro"],
            &["chat", "vision", "image", "system1"],
            json!({}),
            false,
        ),
        mk(
            "openrouter",
            "OpenRouter Gateway",
            "gateway",
            "openai",
            "https://openrouter.ai/api/v1",
            "env://OPENROUTER_API_KEY",
            "google/gemini-2.5-flash",
            &[
                "google/gemini-2.5-flash",
                "anthropic/claude-sonnet-4",
                "openai/gpt-4.1",
                "deepseek/deepseek-r1",
            ],
            &["chat", "vision", "image"],
            json!({
                "HTTP-Referer": "http://localhost:4173",
                "X-Title": "Pomelli Open"
            }),
            false,
        ),
        mk(
            "jev",
            "TypeSafe Jev / OpenJev (System-1)",
            "system1",
            "jev",
            "https://api.typesafe.ai",
            "env://TYPESAFE_API_KEY",
            "jev-1",
            &["jev-1", "openjev-local"],
            &["system1"],
            json!({}),
            false,
        ),
        mk(
            "wasm-studio",
            "Built-in Rust WASM & Motion Studio ($0)",
            "media",
            "wasm-studio",
            "local://wasm-studio",
            "",
            "pomelli-wasm-v1",
            &["pomelli-wasm-v1"],
            &["image", "video"],
            json!({}),
            true,
        ),
        mk(
            "comfyui",
            "Local ComfyUI / Flux",
            "media",
            "comfyui",
            "http://127.0.0.1:8188",
            "",
            "flux1-dev",
            &["flux1-dev", "flux1-schnell", "sdxl-turbo"],
            &["image"],
            json!({}),
            false,
        ),
    ]
}

fn default_routes() -> Vec<CapabilityRouteRow> {
    vec![
        CapabilityRouteRow {
            capability: "chat".to_owned(),
            provider_id: "ollama".to_owned(),
            model: "gemma4:31b-cloud".to_owned(),
            temperature: 0.65,
            confidence_threshold: 0.55,
        },
        CapabilityRouteRow {
            capability: "vision".to_owned(),
            provider_id: "ollama".to_owned(),
            model: "gemma4:31b-cloud".to_owned(),
            temperature: 0.4,
            confidence_threshold: 0.55,
        },
        CapabilityRouteRow {
            capability: "system1".to_owned(),
            provider_id: "ollama-systemone".to_owned(),
            model: "laya:322m-multilingual-bf16".to_owned(),
            temperature: 1.0,
            confidence_threshold: 0.55,
        },
        CapabilityRouteRow {
            capability: "image".to_owned(),
            provider_id: "wasm-studio".to_owned(),
            model: "pomelli-wasm-v1".to_owned(),
            temperature: 0.7,
            confidence_threshold: 0.55,
        },
        CapabilityRouteRow {
            capability: "video".to_owned(),
            provider_id: "wasm-studio".to_owned(),
            model: "pomelli-wasm-v1".to_owned(),
            temperature: 0.7,
            confidence_threshold: 0.55,
        },
    ]
}

const MIGRATIONS_SQL: &str = r#"
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS businesses (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    url TEXT NOT NULL DEFAULT '',
    logo_url TEXT NOT NULL DEFAULT '',
    tagline TEXT NOT NULL DEFAULT '',
    overview TEXT NOT NULL DEFAULT '',
    colors_json TEXT NOT NULL DEFAULT '[]',
    fonts_json TEXT NOT NULL DEFAULT '[]',
    brand_values_json TEXT NOT NULL DEFAULT '[]',
    brand_aesthetic_json TEXT NOT NULL DEFAULT '[]',
    tone_of_voice_json TEXT NOT NULL DEFAULT '[]',
    model_preferences_json TEXT NOT NULL DEFAULT '{}',
    business_details_json TEXT NOT NULL DEFAULT '{}',
    website_screenshot_svg TEXT NOT NULL DEFAULT '',
    is_active INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS catalog_items (
    id TEXT PRIMARY KEY,
    business_id TEXT NOT NULL,
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    price TEXT NOT NULL DEFAULT '',
    product_url TEXT NOT NULL DEFAULT '',
    category TEXT NOT NULL DEFAULT 'Product',
    is_service INTEGER NOT NULL DEFAULT 0,
    images_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL,
    FOREIGN KEY (business_id) REFERENCES businesses(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS assets (
    id TEXT PRIMARY KEY,
    business_id TEXT NOT NULL,
    kind TEXT NOT NULL DEFAULT 'image',
    title TEXT NOT NULL,
    mime_type TEXT NOT NULL DEFAULT 'image/png',
    url_or_data TEXT NOT NULL,
    width INTEGER NOT NULL DEFAULT 1080,
    height INTEGER NOT NULL DEFAULT 1080,
    source TEXT NOT NULL DEFAULT 'upload',
    metadata_json TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL,
    FOREIGN KEY (business_id) REFERENCES businesses(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS campaigns (
    id TEXT PRIMARY KEY,
    business_id TEXT NOT NULL,
    title TEXT NOT NULL,
    prompt TEXT NOT NULL,
    brief_json TEXT NOT NULL DEFAULT '{}',
    aspect_ratio TEXT NOT NULL DEFAULT '9:16',
    product_id TEXT,
    reference_asset_ids_json TEXT NOT NULL DEFAULT '[]',
    system1_verdict_json TEXT,
    status TEXT NOT NULL DEFAULT 'ready',
    created_at TEXT NOT NULL,
    FOREIGN KEY (business_id) REFERENCES businesses(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS campaign_creatives (
    id TEXT PRIMARY KEY,
    campaign_id TEXT NOT NULL,
    title TEXT NOT NULL,
    headline TEXT NOT NULL,
    subtext TEXT NOT NULL DEFAULT '',
    cta TEXT NOT NULL DEFAULT '',
    layout_style TEXT NOT NULL DEFAULT 'editorial_top',
    aspect_ratio TEXT NOT NULL DEFAULT '9:16',
    bg_color TEXT NOT NULL DEFAULT '#1e1f21',
    accent_color TEXT NOT NULL DEFAULT '#c5d18c',
    text_color TEXT NOT NULL DEFAULT '#e3e3e3',
    font_heading TEXT NOT NULL DEFAULT 'Playfair Display',
    font_body TEXT NOT NULL DEFAULT 'Google Sans Flex',
    image_url TEXT NOT NULL DEFAULT '',
    overrides_json TEXT NOT NULL DEFAULT '{}',
    system1_score_json TEXT,
    created_at TEXT NOT NULL,
    FOREIGN KEY (campaign_id) REFERENCES campaigns(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS photoshoots (
    id TEXT PRIMARY KEY,
    business_id TEXT NOT NULL,
    mode TEXT NOT NULL DEFAULT 'guided',
    product_asset_id TEXT,
    prompt TEXT NOT NULL DEFAULT '',
    aspect_ratio TEXT NOT NULL DEFAULT '9:16',
    templates_json TEXT NOT NULL DEFAULT '[]',
    results_json TEXT NOT NULL DEFAULT '[]',
    system1_verdict_json TEXT,
    created_at TEXT NOT NULL,
    FOREIGN KEY (business_id) REFERENCES businesses(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS promo_videos (
    id TEXT PRIMARY KEY,
    business_id TEXT NOT NULL,
    video_type TEXT NOT NULL,
    preset TEXT NOT NULL DEFAULT '',
    prompt TEXT NOT NULL DEFAULT '',
    duration_label TEXT NOT NULL DEFAULT '8s',
    music_enabled INTEGER NOT NULL DEFAULT 1,
    captions_enabled INTEGER NOT NULL DEFAULT 1,
    input_assets_json TEXT NOT NULL DEFAULT '[]',
    storyboard_json TEXT NOT NULL DEFAULT '{}',
    video_data_url TEXT NOT NULL DEFAULT '',
    system1_verdict_json TEXT,
    created_at TEXT NOT NULL,
    FOREIGN KEY (business_id) REFERENCES businesses(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS brand_books (
    id TEXT PRIMARY KEY,
    business_id TEXT NOT NULL UNIQUE,
    slug TEXT NOT NULL UNIQUE,
    cover_image TEXT NOT NULL DEFAULT '',
    selected_images_json TEXT NOT NULL DEFAULT '[]',
    sections_json TEXT NOT NULL DEFAULT '{}',
    published INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (business_id) REFERENCES businesses(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS websites (
    id TEXT PRIMARY KEY,
    business_id TEXT NOT NULL,
    slug TEXT NOT NULL,
    version_number INTEGER NOT NULL,
    prompt TEXT NOT NULL DEFAULT '',
    html_content TEXT NOT NULL,
    published INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    FOREIGN KEY (business_id) REFERENCES businesses(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS agent_messages (
    id TEXT PRIMARY KEY,
    business_id TEXT NOT NULL,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    attachments_json TEXT NOT NULL DEFAULT '[]',
    system1_route_json TEXT,
    tool_actions_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL,
    FOREIGN KEY (business_id) REFERENCES businesses(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS provider_configs (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    category TEXT NOT NULL,
    protocol TEXT NOT NULL,
    base_url TEXT NOT NULL,
    api_key TEXT NOT NULL DEFAULT '',
    default_model TEXT NOT NULL,
    models_json TEXT NOT NULL DEFAULT '[]',
    capabilities_json TEXT NOT NULL DEFAULT '[]',
    extra_headers_json TEXT NOT NULL DEFAULT '{}',
    enabled INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS capability_routes (
    capability TEXT PRIMARY KEY,
    provider_id TEXT NOT NULL,
    model TEXT NOT NULL,
    temperature REAL NOT NULL DEFAULT 0.6,
    confidence_threshold REAL NOT NULL DEFAULT 0.55
);

CREATE TABLE IF NOT EXISTS growth_reports (
    id TEXT PRIMARY KEY,
    business_id TEXT NOT NULL,
    kind TEXT NOT NULL,
    title TEXT NOT NULL,
    target_url TEXT NOT NULL DEFAULT '',
    score INTEGER NOT NULL DEFAULT 0,
    payload_json TEXT NOT NULL DEFAULT '{}',
    system1_verdict_json TEXT,
    created_at TEXT NOT NULL,
    FOREIGN KEY (business_id) REFERENCES businesses(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL
);
"#;

impl PomelliDb {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let p = path.as_ref();
        if let Some(parent) = p.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create DB dir failed: {e}"))?;
        }
        let conn = Connection::open(p).map_err(|e| format!("open sqlite failed: {e}"))?;
        Self::init(conn)
    }

    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory()
            .map_err(|e| format!("open in-memory sqlite failed: {e}"))?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, String> {
        conn.execute_batch(MIGRATIONS_SQL)
            .map_err(|e| format!("sqlite migrations failed: {e}"))?;
        for p in default_providers() {
            conn.execute(
                "INSERT OR IGNORE INTO provider_configs
                    (id, name, category, protocol, base_url, api_key, default_model, models_json, capabilities_json, extra_headers_json, enabled, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    p.id,
                    p.name,
                    p.category,
                    p.protocol,
                    p.base_url,
                    p.api_key,
                    p.default_model,
                    serde_json::to_string(&p.models).unwrap_or_else(|_| "[]".to_owned()),
                    serde_json::to_string(&p.capabilities).unwrap_or_else(|_| "[]".to_owned()),
                    serde_json::to_string(&p.extra_headers).unwrap_or_else(|_| "{}".to_owned()),
                    if p.enabled { 1_i64 } else { 0_i64 },
                    p.updated_at,
                ],
            )
            .map_err(|e| format!("seed provider failed: {e}"))?;
        }
        for r in default_routes() {
            conn.execute(
                "INSERT OR IGNORE INTO capability_routes
                    (capability, provider_id, model, temperature, confidence_threshold)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    r.capability,
                    r.provider_id,
                    r.model,
                    r.temperature,
                    r.confidence_threshold,
                ],
            )
            .map_err(|e| format!("seed route failed: {e}"))?;
        }
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            undo_stack: Arc::new(Mutex::new(VecDeque::new())),
        })
    }

    fn push_undo(&self, rec: UndoRecord) -> String {
        let token = new_id("undo");
        let mut st = self
            .undo_stack
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if st.len() >= 128 {
            st.pop_front();
        }
        st.push_back((token.clone(), rec));
        token
    }

    fn with_conn<T>(&self, f: impl FnOnce(&Connection) -> Result<T, String>) -> Result<T, String> {
        let guard = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        f(&guard)
    }

    // ── Providers & Capability Routes ────────────────────────────────────────

    pub fn list_providers_raw(&self) -> Result<Vec<ProviderConfigRow>, String> {
        self.with_conn(|c| {
            let mut stmt = c
                .prepare("SELECT id, name, category, protocol, base_url, api_key, default_model, models_json, capabilities_json, extra_headers_json, enabled, updated_at FROM provider_configs ORDER BY category ASC, name ASC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], map_provider_row)
                .map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r.map_err(|e| e.to_string())?);
            }
            Ok(out)
        })
    }

    pub fn list_providers_view(&self) -> Result<Vec<Value>, String> {
        Ok(self
            .list_providers_raw()?
            .iter()
            .map(ProviderConfigRow::to_view)
            .collect())
    }

    pub fn get_provider_raw(&self, id: &str) -> Result<Option<ProviderConfigRow>, String> {
        self.with_conn(|c| {
            c.query_row(
                "SELECT id, name, category, protocol, base_url, api_key, default_model, models_json, capabilities_json, extra_headers_json, enabled, updated_at FROM provider_configs WHERE id = ?1",
                params![id],
                map_provider_row,
            )
            .optional()
            .map_err(|e| e.to_string())
        })
    }

    pub fn upsert_provider(&self, input: &Value) -> Result<Value, String> {
        let id = str_field(input, "id")
            .ok_or_else(|| "provider id is required".to_owned())?;
        let name = str_field(input, "name").unwrap_or_else(|| id.clone());
        let category = str_field(input, "category").unwrap_or_else(|| "gateway".to_owned());
        let protocol = str_field(input, "protocol").unwrap_or_else(|| "openai".to_owned());
        let base_url = str_field(input, "baseUrl").unwrap_or_default();
        let default_model = str_field(input, "defaultModel").unwrap_or_default();
        let models = input
            .get("models")
            .cloned()
            .unwrap_or_else(|| json!([]));
        let capabilities = input
            .get("capabilities")
            .cloned()
            .unwrap_or_else(|| json!(["chat"]));
        let extra_headers = input
            .get("extraHeaders")
            .cloned()
            .unwrap_or_else(|| json!({}));
        let enabled = input.get("enabled").and_then(Value::as_bool).unwrap_or(true);
        let provided_key = input.get("apiKey").and_then(Value::as_str);

        self.with_conn(|c| {
            let existing_key: Option<String> = c
                .query_row(
                    "SELECT api_key FROM provider_configs WHERE id = ?1",
                    params![&id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            let next_key = match provided_key {
                Some(k) if !k.is_empty() && !k.contains("***") => k.to_owned(),
                _ => existing_key.unwrap_or_default(),
            };
            let ts = now_iso();
            c.execute(
                "INSERT INTO provider_configs
                    (id, name, category, protocol, base_url, api_key, default_model, models_json, capabilities_json, extra_headers_json, enabled, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
                 ON CONFLICT(id) DO UPDATE SET
                    name = excluded.name,
                    category = excluded.category,
                    protocol = excluded.protocol,
                    base_url = excluded.base_url,
                    api_key = excluded.api_key,
                    default_model = excluded.default_model,
                    models_json = excluded.models_json,
                    capabilities_json = excluded.capabilities_json,
                    extra_headers_json = excluded.extra_headers_json,
                    enabled = excluded.enabled,
                    updated_at = excluded.updated_at",
                params![
                    &id,
                    &name,
                    &category,
                    &protocol,
                    &base_url,
                    &next_key,
                    &default_model,
                    serde_json::to_string(&models).unwrap_or_else(|_| "[]".to_owned()),
                    serde_json::to_string(&capabilities).unwrap_or_else(|_| "[]".to_owned()),
                    serde_json::to_string(&extra_headers).unwrap_or_else(|_| "{}".to_owned()),
                    if enabled { 1_i64 } else { 0_i64 },
                    &ts,
                ],
            )
            .map_err(|e| e.to_string())?;
            let row = c
                .query_row(
                    "SELECT id, name, category, protocol, base_url, api_key, default_model, models_json, capabilities_json, extra_headers_json, enabled, updated_at FROM provider_configs WHERE id = ?1",
                    params![&id],
                    map_provider_row,
                )
                .map_err(|e| e.to_string())?;
            Ok(row.to_view())
        })
    }

    pub fn delete_provider(&self, id: &str) -> Result<bool, String> {
        self.with_conn(|c| {
            let changed = c
                .execute("DELETE FROM provider_configs WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?;
            Ok(changed > 0)
        })
    }

    pub fn list_routes(&self) -> Result<Vec<CapabilityRouteRow>, String> {
        self.with_conn(|c| {
            let mut stmt = c
                .prepare("SELECT capability, provider_id, model, temperature, confidence_threshold FROM capability_routes")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(CapabilityRouteRow {
                        capability: r.get(0)?,
                        provider_id: r.get(1)?,
                        model: r.get(2)?,
                        temperature: r.get(3)?,
                        confidence_threshold: r.get(4)?,
                    })
                })
                .map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r.map_err(|e| e.to_string())?);
            }
            Ok(out)
        })
    }

    pub fn list_routes_view(&self) -> Result<Vec<Value>, String> {
        Ok(self
            .list_routes()?
            .into_iter()
            .map(|r| {
                json!({
                    "capability": r.capability,
                    "providerId": r.provider_id,
                    "model": r.model,
                    "temperature": r.temperature,
                    "confidenceThreshold": r.confidence_threshold,
                })
            })
            .collect())
    }

    pub fn get_route(&self, capability: &str) -> Result<CapabilityRouteRow, String> {
        let routes = self.list_routes()?;
        if let Some(found) = routes.into_iter().find(|r| r.capability == capability) {
            return Ok(found);
        }
        let defaults = default_routes();
        let fallback = defaults
            .iter()
            .find(|r| r.capability == capability)
            .cloned()
            .unwrap_or_else(|| CapabilityRouteRow {
                capability: capability.to_owned(),
                provider_id: "ollama".to_owned(),
                model: "gemma4:31b-cloud".to_owned(),
                temperature: 0.65,
                confidence_threshold: 0.55,
            });
        Ok(fallback)
    }

    pub fn save_routes(&self, routes: &[Value]) -> Result<Vec<Value>, String> {
        self.with_conn(|c| {
            for r in routes {
                let cap = str_field(r, "capability")
                    .ok_or_else(|| "route capability required".to_owned())?;
                let prov = str_field(r, "providerId").unwrap_or_else(|| "ollama".to_owned());
                let model = str_field(r, "model").unwrap_or_default();
                let temp = r.get("temperature").and_then(Value::as_f64).unwrap_or(0.6);
                let conf = r
                    .get("confidenceThreshold")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.55);
                c.execute(
                    "INSERT INTO capability_routes (capability, provider_id, model, temperature, confidence_threshold)
                     VALUES (?1, ?2, ?3, ?4, ?5)
                     ON CONFLICT(capability) DO UPDATE SET
                        provider_id = excluded.provider_id,
                        model = excluded.model,
                        temperature = excluded.temperature,
                        confidence_threshold = excluded.confidence_threshold",
                    params![cap, prov, model, temp, conf],
                )
                .map_err(|e| e.to_string())?;
            }
            Ok(())
        })?;
        self.list_routes_view()
    }

    // ── Businesses ───────────────────────────────────────────────────────────

    pub fn list_businesses(&self) -> Result<Vec<Value>, String> {
        self.with_conn(|c| {
            let mut stmt = c
                .prepare("SELECT id, name, url, logo_url, tagline, overview, colors_json, fonts_json, brand_values_json, brand_aesthetic_json, tone_of_voice_json, model_preferences_json, business_details_json, website_screenshot_svg, is_active, created_at, updated_at FROM businesses ORDER BY is_active DESC, updated_at DESC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], map_business_row)
                .map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r.map_err(|e| e.to_string())?);
            }
            Ok(out)
        })
    }

    pub fn get_active_business(&self) -> Result<Option<Value>, String> {
        self.with_conn(|c| {
            let active = c
                .query_row(
                    "SELECT id, name, url, logo_url, tagline, overview, colors_json, fonts_json, brand_values_json, brand_aesthetic_json, tone_of_voice_json, model_preferences_json, business_details_json, website_screenshot_svg, is_active, created_at, updated_at FROM businesses WHERE is_active = 1 LIMIT 1",
                    [],
                    map_business_row,
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if active.is_some() {
                return Ok(active);
            }
            c.query_row(
                "SELECT id, name, url, logo_url, tagline, overview, colors_json, fonts_json, brand_values_json, brand_aesthetic_json, tone_of_voice_json, model_preferences_json, business_details_json, website_screenshot_svg, is_active, created_at, updated_at FROM businesses ORDER BY updated_at DESC LIMIT 1",
                [],
                map_business_row,
            )
            .optional()
            .map_err(|e| e.to_string())
        })
    }

    pub fn get_business(&self, id: &str) -> Result<Option<Value>, String> {
        self.with_conn(|c| {
            c.query_row(
                "SELECT id, name, url, logo_url, tagline, overview, colors_json, fonts_json, brand_values_json, brand_aesthetic_json, tone_of_voice_json, model_preferences_json, business_details_json, website_screenshot_svg, is_active, created_at, updated_at FROM businesses WHERE id = ?1",
                params![id],
                map_business_row,
            )
            .optional()
            .map_err(|e| e.to_string())
        })
    }

    pub fn create_business(&self, input: &Value) -> Result<(Value, String), String> {
        let id = new_id("biz");
        let ts = now_iso();
        let activate = input
            .get("activate")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let name = str_field(input, "name").unwrap_or_else(|| "My Brand".to_owned());
        let url = str_field(input, "url").unwrap_or_default();
        let logo_url = str_field(input, "logoUrl").unwrap_or_default();
        let tagline = str_field(input, "tagline").unwrap_or_default();
        let overview = str_field(input, "overview").unwrap_or_default();
        let colors = input.get("colors").cloned().unwrap_or_else(|| json!([]));
        let fonts = input.get("fonts").cloned().unwrap_or_else(|| json!([]));
        let brand_values = input
            .get("brandValues")
            .cloned()
            .unwrap_or_else(|| json!([]));
        let brand_aesthetic = input
            .get("brandAesthetic")
            .cloned()
            .unwrap_or_else(|| json!([]));
        let tone_of_voice = input
            .get("toneOfVoice")
            .cloned()
            .unwrap_or_else(|| json!([]));
        let model_preferences = input
            .get("modelPreferences")
            .cloned()
            .unwrap_or_else(default_model_prefs);
        let business_details = input
            .get("businessDetails")
            .cloned()
            .unwrap_or_else(default_business_details);
        let screenshot_svg = str_field(input, "websiteScreenshotSvg").unwrap_or_default();

        let created = self.with_conn(|c| {
            if activate {
                c.execute("UPDATE businesses SET is_active = 0", [])
                    .map_err(|e| e.to_string())?;
            }
            c.execute(
                "INSERT INTO businesses
                    (id, name, url, logo_url, tagline, overview, colors_json, fonts_json, brand_values_json, brand_aesthetic_json, tone_of_voice_json, model_preferences_json, business_details_json, website_screenshot_svg, is_active, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
                params![
                    &id,
                    &name,
                    &url,
                    &logo_url,
                    &tagline,
                    &overview,
                    json_str(&colors),
                    json_str(&fonts),
                    json_str(&brand_values),
                    json_str(&brand_aesthetic),
                    json_str(&tone_of_voice),
                    json_str(&model_preferences),
                    json_str(&business_details),
                    &screenshot_svg,
                    if activate { 1_i64 } else { 0_i64 },
                    &ts,
                    &ts,
                ],
            )
            .map_err(|e| e.to_string())?;
            c.query_row(
                "SELECT id, name, url, logo_url, tagline, overview, colors_json, fonts_json, brand_values_json, brand_aesthetic_json, tone_of_voice_json, model_preferences_json, business_details_json, website_screenshot_svg, is_active, created_at, updated_at FROM businesses WHERE id = ?1",
                params![&id],
                map_business_row,
            )
            .map_err(|e| e.to_string())
        })?;
        let token = self.push_undo(UndoRecord::DeleteRow {
            table: "businesses",
            id,
        });
        Ok((created, token))
    }

    pub fn update_business(&self, id: &str, patch: &Value) -> Result<Option<Value>, String> {
        let Some(existing) = self.get_business(id)? else {
            return Ok(None);
        };
        let mut next = existing.as_object().cloned().unwrap_or_default();
        if let Some(p) = patch.as_object() {
            for (k, v) in p {
                if k != "id" && k != "createdAt" && k != "updatedAt" {
                    next.insert(k.clone(), v.clone());
                }
            }
        }
        let ts = now_iso();
        next.insert("updatedAt".to_owned(), Value::String(ts.clone()));
        let next_val = Value::Object(next);

        self.with_conn(|c| {
            c.execute(
                "UPDATE businesses SET
                    name = ?1, url = ?2, logo_url = ?3, tagline = ?4, overview = ?5,
                    colors_json = ?6, fonts_json = ?7, brand_values_json = ?8,
                    brand_aesthetic_json = ?9, tone_of_voice_json = ?10,
                    model_preferences_json = ?11, business_details_json = ?12,
                    website_screenshot_svg = ?13, updated_at = ?14
                 WHERE id = ?15",
                params![
                    str_field(&next_val, "name").unwrap_or_default(),
                    str_field(&next_val, "url").unwrap_or_default(),
                    str_field(&next_val, "logoUrl").unwrap_or_default(),
                    str_field(&next_val, "tagline").unwrap_or_default(),
                    str_field(&next_val, "overview").unwrap_or_default(),
                    json_str(next_val.get("colors").unwrap_or(&json!([]))),
                    json_str(next_val.get("fonts").unwrap_or(&json!([]))),
                    json_str(next_val.get("brandValues").unwrap_or(&json!([]))),
                    json_str(next_val.get("brandAesthetic").unwrap_or(&json!([]))),
                    json_str(next_val.get("toneOfVoice").unwrap_or(&json!([]))),
                    json_str(next_val.get("modelPreferences").unwrap_or(&default_model_prefs())),
                    json_str(next_val.get("businessDetails").unwrap_or(&default_business_details())),
                    str_field(&next_val, "websiteScreenshotSvg").unwrap_or_default(),
                    &ts,
                    id,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(Some(next_val))
        })
    }

    pub fn activate_business(&self, id: &str) -> Result<Option<Value>, String> {
        let Some(_) = self.get_business(id)? else {
            return Ok(None);
        };
        let ts = now_iso();
        self.with_conn(|c| {
            c.execute("UPDATE businesses SET is_active = 0", [])
                .map_err(|e| e.to_string())?;
            c.execute(
                "UPDATE businesses SET is_active = 1, updated_at = ?1 WHERE id = ?2",
                params![&ts, id],
            )
            .map_err(|e| e.to_string())?;
            c.query_row(
                "SELECT id, name, url, logo_url, tagline, overview, colors_json, fonts_json, brand_values_json, brand_aesthetic_json, tone_of_voice_json, model_preferences_json, business_details_json, website_screenshot_svg, is_active, created_at, updated_at FROM businesses WHERE id = ?1",
                params![id],
                map_business_row,
            )
            .optional()
            .map_err(|e| e.to_string())
        })
    }

    pub fn delete_business(&self, id: &str) -> Result<(bool, String), String> {
        let prev = self.get_business(id)?;
        let deleted = self.with_conn(|c| {
            let n = c
                .execute("DELETE FROM businesses WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?;
            Ok(n > 0)
        })?;
        let token = if let Some(row) = prev {
            self.push_undo(UndoRecord::RestoreRow {
                table: "businesses",
                row,
            })
        } else {
            String::new()
        };
        Ok((deleted, token))
    }

    pub fn export_business_bundle(&self, id: &str) -> Result<Option<Value>, String> {
        let Some(business) = self.get_business(id)? else {
            return Ok(None);
        };
        Ok(Some(json!({
            "exportedAt": now_iso(),
            "source": "pomelli-gap",
            "business": business,
            "catalog": self.list_catalog(id)?,
            "assets": self.list_assets(id)?,
            "campaigns": self.list_campaigns(id)?,
            "photoshoots": self.list_photoshoots(id)?,
            "videos": self.list_promo_videos(id)?,
            "brandBook": self.get_brand_book(id)?,
            "websites": self.list_websites(id)?,
            "growthReports": self.list_growth_reports(id, None)?,
            "messages": self.list_agent_messages(id)?,
        })))
    }

    // ── Catalog ──────────────────────────────────────────────────────────────

    pub fn list_catalog(&self, business_id: &str) -> Result<Vec<Value>, String> {
        self.with_conn(|c| {
            let mut stmt = c
                .prepare("SELECT id, business_id, title, description, price, product_url, category, is_service, images_json, created_at FROM catalog_items WHERE business_id = ?1 ORDER BY created_at DESC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![business_id], map_catalog_row)
                .map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r.map_err(|e| e.to_string())?);
            }
            Ok(out)
        })
    }

    pub fn create_catalog_item(&self, business_id: &str, input: &Value) -> Result<(Value, String), String> {
        let id = new_id("cat");
        let ts = now_iso();
        let title = str_field(input, "title").unwrap_or_else(|| "Untitled Item".to_owned());
        let description = str_field(input, "description").unwrap_or_default();
        let price = str_field(input, "price").unwrap_or_default();
        let product_url = str_field(input, "productUrl").unwrap_or_default();
        let category = str_field(input, "category").unwrap_or_else(|| "Product".to_owned());
        let is_service = input.get("isService").and_then(Value::as_bool).unwrap_or(false);
        let images = input.get("images").cloned().unwrap_or_else(|| json!([]));

        self.with_conn(|c| {
            c.execute(
                "INSERT INTO catalog_items (id, business_id, title, description, price, product_url, category, is_service, images_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    &id,
                    business_id,
                    &title,
                    &description,
                    &price,
                    &product_url,
                    &category,
                    if is_service { 1_i64 } else { 0_i64 },
                    json_str(&images),
                    &ts,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(())
        })?;
        let token = self.push_undo(UndoRecord::DeleteRow {
            table: "catalog_items",
            id: id.clone(),
        });
        Ok((
            json!({
                "id": id,
                "businessId": business_id,
                "title": title,
                "description": description,
                "price": price,
                "productUrl": product_url,
                "category": category,
                "isService": is_service,
                "images": images,
                "createdAt": ts,
            }),
            token,
        ))
    }

    pub fn update_catalog_item(&self, id: &str, patch: &Value) -> Result<Option<Value>, String> {
        let existing = self.with_conn(|c| {
            c.query_row(
                "SELECT id, business_id, title, description, price, product_url, category, is_service, images_json, created_at FROM catalog_items WHERE id = ?1",
                params![id],
                map_catalog_row,
            )
            .optional()
            .map_err(|e| e.to_string())
        })?;
        let Some(curr) = existing else {
            return Ok(None);
        };
        let mut next = curr.as_object().cloned().unwrap_or_default();
        if let Some(p) = patch.as_object() {
            for (k, v) in p {
                if k != "id" && k != "businessId" && k != "createdAt" {
                    next.insert(k.clone(), v.clone());
                }
            }
        }
        let next_val = Value::Object(next);
        self.with_conn(|c| {
            c.execute(
                "UPDATE catalog_items SET title = ?1, description = ?2, price = ?3, product_url = ?4, category = ?5, is_service = ?6, images_json = ?7 WHERE id = ?8",
                params![
                    str_field(&next_val, "title").unwrap_or_default(),
                    str_field(&next_val, "description").unwrap_or_default(),
                    str_field(&next_val, "price").unwrap_or_default(),
                    str_field(&next_val, "productUrl").unwrap_or_default(),
                    str_field(&next_val, "category").unwrap_or_else(|| "Product".to_owned()),
                    if next_val.get("isService").and_then(Value::as_bool).unwrap_or(false) { 1_i64 } else { 0_i64 },
                    json_str(next_val.get("images").unwrap_or(&json!([]))),
                    id,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(Some(next_val))
        })
    }

    pub fn delete_catalog_item(&self, id: &str) -> Result<bool, String> {
        self.with_conn(|c| {
            Ok(c.execute("DELETE FROM catalog_items WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?
                > 0)
        })
    }

    // ── Assets ───────────────────────────────────────────────────────────────

    pub fn list_assets(&self, business_id: &str) -> Result<Vec<Value>, String> {
        self.with_conn(|c| {
            let mut stmt = c
                .prepare("SELECT id, business_id, kind, title, mime_type, url_or_data, width, height, source, metadata_json, created_at FROM assets WHERE business_id = ?1 ORDER BY created_at DESC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![business_id], map_asset_row)
                .map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r.map_err(|e| e.to_string())?);
            }
            Ok(out)
        })
    }

    pub fn create_asset(&self, business_id: &str, input: &Value) -> Result<(Value, String), String> {
        let id = new_id("ast");
        let ts = now_iso();
        let kind = str_field(input, "kind").unwrap_or_else(|| "image".to_owned());
        let title = str_field(input, "title").unwrap_or_else(|| "Asset".to_owned());
        let mime_type = str_field(input, "mimeType").unwrap_or_else(|| "image/png".to_owned());
        let url_or_data = str_field(input, "urlOrData").unwrap_or_default();
        let width = input.get("width").and_then(Value::as_i64).unwrap_or(1080);
        let height = input.get("height").and_then(Value::as_i64).unwrap_or(1080);
        let source = str_field(input, "source").unwrap_or_else(|| "upload".to_owned());
        let metadata = input.get("metadata").cloned().unwrap_or_else(|| json!({}));

        self.with_conn(|c| {
            c.execute(
                "INSERT INTO assets (id, business_id, kind, title, mime_type, url_or_data, width, height, source, metadata_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    &id,
                    business_id,
                    &kind,
                    &title,
                    &mime_type,
                    &url_or_data,
                    width,
                    height,
                    &source,
                    json_str(&metadata),
                    &ts,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(())
        })?;
        let token = self.push_undo(UndoRecord::DeleteRow {
            table: "assets",
            id: id.clone(),
        });
        Ok((
            json!({
                "id": id,
                "businessId": business_id,
                "kind": kind,
                "title": title,
                "mimeType": mime_type,
                "urlOrData": url_or_data,
                "width": width,
                "height": height,
                "source": source,
                "metadata": metadata,
                "createdAt": ts,
            }),
            token,
        ))
    }

    pub fn delete_asset(&self, id: &str) -> Result<bool, String> {
        self.with_conn(|c| {
            Ok(c.execute("DELETE FROM assets WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?
                > 0)
        })
    }

    // ── Campaigns & Creatives ────────────────────────────────────────────────

    fn get_campaign_inner(c: &Connection, id: &str) -> Result<Option<Value>, String> {
        let mut cmp_opt = c
            .query_row(
                "SELECT id, business_id, title, prompt, brief_json, aspect_ratio, product_id, reference_asset_ids_json, system1_verdict_json, status, created_at FROM campaigns WHERE id = ?1",
                params![id],
                |r| {
                    Ok(json!({
                        "id": r.get::<_, String>(0)?,
                        "businessId": r.get::<_, String>(1)?,
                        "title": r.get::<_, String>(2)?,
                        "prompt": r.get::<_, String>(3)?,
                        "brief": parse_json_or(&r.get::<_, String>(4)?, json!({})),
                        "aspectRatio": r.get::<_, String>(5)?,
                        "productId": r.get::<_, Option<String>>(6)?,
                        "referenceAssetIds": parse_json_or(&r.get::<_, String>(7)?, json!([])),
                        "system1Verdict": parse_json_opt(r.get::<_, Option<String>>(8)?),
                        "status": r.get::<_, String>(9)?,
                        "createdAt": r.get::<_, String>(10)?,
                    }))
                },
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let Some(ref mut cmp) = cmp_opt else {
            return Ok(None);
        };
        let mut stmt = c
            .prepare("SELECT id, campaign_id, title, headline, subtext, cta, layout_style, aspect_ratio, bg_color, accent_color, text_color, font_heading, font_body, image_url, overrides_json, system1_score_json, created_at FROM campaign_creatives WHERE campaign_id = ?1 ORDER BY created_at ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![id], map_creative_row)
            .map_err(|e| e.to_string())?;
        let mut creatives = Vec::new();
        for r in rows {
            creatives.push(r.map_err(|e| e.to_string())?);
        }
        if let Some(obj) = cmp.as_object_mut() {
            obj.insert("creatives".to_owned(), Value::Array(creatives));
        }
        Ok(cmp_opt)
    }

    pub fn list_campaigns(&self, business_id: &str) -> Result<Vec<Value>, String> {
        self.with_conn(|c| {
            let mut stmt = c
                .prepare("SELECT id FROM campaigns WHERE business_id = ?1 ORDER BY created_at DESC")
                .map_err(|e| e.to_string())?;
            let ids: Vec<String> = stmt
                .query_map(params![business_id], |r| r.get(0))
                .map_err(|e| e.to_string())?
                .filter_map(Result::ok)
                .collect();
            let mut out = Vec::new();
            for id in ids {
                if let Some(cmp) = Self::get_campaign_inner(c, &id)? {
                    out.push(cmp);
                }
            }
            Ok(out)
        })
    }

    pub fn create_campaign(&self, business_id: &str, input: &Value) -> Result<(Value, String), String> {
        let id = new_id("cmp");
        let ts = now_iso();
        let title = str_field(input, "title").unwrap_or_else(|| "Campaign".to_owned());
        let prompt = str_field(input, "prompt").unwrap_or_default();
        let brief = input.get("brief").cloned().unwrap_or_else(|| json!({}));
        let aspect_ratio = str_field(input, "aspectRatio").unwrap_or_else(|| "9:16".to_owned());
        let product_id = input.get("productId").and_then(Value::as_str).map(str::to_owned);
        let ref_ids = input
            .get("referenceAssetIds")
            .cloned()
            .unwrap_or_else(|| json!([]));
        let sys1 = input
            .get("system1Verdict")
            .filter(|v| !v.is_null())
            .map(json_str);
        let status = str_field(input, "status").unwrap_or_else(|| "ready".to_owned());
        let creatives = input
            .get("creatives")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let created = self.with_conn(|c| {
            c.execute(
                "INSERT INTO campaigns (id, business_id, title, prompt, brief_json, aspect_ratio, product_id, reference_asset_ids_json, system1_verdict_json, status, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    &id,
                    business_id,
                    &title,
                    &prompt,
                    json_str(&brief),
                    &aspect_ratio,
                    product_id,
                    json_str(&ref_ids),
                    sys1,
                    &status,
                    &ts,
                ],
            )
            .map_err(|e| e.to_string())?;
            for cr in &creatives {
                let cr_id = new_id("crt");
                let cr_sys1 = cr
                    .get("system1Score")
                    .filter(|v| !v.is_null())
                    .map(json_str);
                c.execute(
                    "INSERT INTO campaign_creatives
                        (id, campaign_id, title, headline, subtext, cta, layout_style, aspect_ratio, bg_color, accent_color, text_color, font_heading, font_body, image_url, overrides_json, system1_score_json, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
                    params![
                        cr_id,
                        &id,
                        str_field(cr, "title").unwrap_or_default(),
                        str_field(cr, "headline").unwrap_or_default(),
                        str_field(cr, "subtext").unwrap_or_default(),
                        str_field(cr, "cta").unwrap_or_default(),
                        str_field(cr, "layoutStyle").unwrap_or_else(|| "editorial_top".to_owned()),
                        str_field(cr, "aspectRatio").unwrap_or_else(|| aspect_ratio.clone()),
                        str_field(cr, "bgColor").unwrap_or_else(|| "#1e1f21".to_owned()),
                        str_field(cr, "accentColor").unwrap_or_else(|| "#c5d18c".to_owned()),
                        str_field(cr, "textColor").unwrap_or_else(|| "#e3e3e3".to_owned()),
                        str_field(cr, "fontHeading").unwrap_or_else(|| "Playfair Display".to_owned()),
                        str_field(cr, "fontBody").unwrap_or_else(|| "Google Sans Flex".to_owned()),
                        str_field(cr, "imageUrl").unwrap_or_default(),
                        json_str(cr.get("overrides").unwrap_or(&json!({}))),
                        cr_sys1,
                        &ts,
                    ],
                )
                .map_err(|e| e.to_string())?;
            }
            Self::get_campaign_inner(c, &id)?
                .ok_or_else(|| "created campaign missing".to_owned())
        })?;
        let token = self.push_undo(UndoRecord::DeleteRow {
            table: "campaigns",
            id,
        });
        Ok((created, token))
    }

    pub fn delete_campaign(&self, id: &str) -> Result<bool, String> {
        self.with_conn(|c| {
            Ok(c.execute("DELETE FROM campaigns WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?
                > 0)
        })
    }

    pub fn update_creative(&self, id: &str, patch: &Value) -> Result<Option<Value>, String> {
        let existing = self.with_conn(|c| {
            c.query_row(
                "SELECT id, campaign_id, title, headline, subtext, cta, layout_style, aspect_ratio, bg_color, accent_color, text_color, font_heading, font_body, image_url, overrides_json, system1_score_json, created_at FROM campaign_creatives WHERE id = ?1",
                params![id],
                map_creative_row,
            )
            .optional()
            .map_err(|e| e.to_string())
        })?;
        let Some(curr) = existing else {
            return Ok(None);
        };
        let mut next = curr.as_object().cloned().unwrap_or_default();
        if let Some(p) = patch.as_object() {
            for (k, v) in p {
                if k != "id" && k != "campaignId" && k != "createdAt" {
                    next.insert(k.clone(), v.clone());
                }
            }
        }
        let next_val = Value::Object(next);
        let sys1 = next_val
            .get("system1Score")
            .filter(|v| !v.is_null())
            .map(json_str);
        self.with_conn(|c| {
            c.execute(
                "UPDATE campaign_creatives SET
                    title = ?1, headline = ?2, subtext = ?3, cta = ?4, layout_style = ?5, aspect_ratio = ?6,
                    bg_color = ?7, accent_color = ?8, text_color = ?9, font_heading = ?10, font_body = ?11,
                    image_url = ?12, overrides_json = ?13, system1_score_json = ?14
                 WHERE id = ?15",
                params![
                    str_field(&next_val, "title").unwrap_or_default(),
                    str_field(&next_val, "headline").unwrap_or_default(),
                    str_field(&next_val, "subtext").unwrap_or_default(),
                    str_field(&next_val, "cta").unwrap_or_default(),
                    str_field(&next_val, "layoutStyle").unwrap_or_else(|| "editorial_top".to_owned()),
                    str_field(&next_val, "aspectRatio").unwrap_or_else(|| "9:16".to_owned()),
                    str_field(&next_val, "bgColor").unwrap_or_else(|| "#1e1f21".to_owned()),
                    str_field(&next_val, "accentColor").unwrap_or_else(|| "#c5d18c".to_owned()),
                    str_field(&next_val, "textColor").unwrap_or_else(|| "#e3e3e3".to_owned()),
                    str_field(&next_val, "fontHeading").unwrap_or_else(|| "Playfair Display".to_owned()),
                    str_field(&next_val, "fontBody").unwrap_or_else(|| "Google Sans Flex".to_owned()),
                    str_field(&next_val, "imageUrl").unwrap_or_default(),
                    json_str(next_val.get("overrides").unwrap_or(&json!({}))),
                    sys1,
                    id,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(Some(next_val))
        })
    }

    // ── Photoshoots ──────────────────────────────────────────────────────────

    pub fn list_photoshoots(&self, business_id: &str) -> Result<Vec<Value>, String> {
        self.with_conn(|c| {
            let mut stmt = c
                .prepare("SELECT id, business_id, mode, product_asset_id, prompt, aspect_ratio, templates_json, results_json, system1_verdict_json, created_at FROM photoshoots WHERE business_id = ?1 ORDER BY created_at DESC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![business_id], |r| {
                    Ok(json!({
                        "id": r.get::<_, String>(0)?,
                        "businessId": r.get::<_, String>(1)?,
                        "mode": r.get::<_, String>(2)?,
                        "productAssetId": r.get::<_, Option<String>>(3)?,
                        "prompt": r.get::<_, String>(4)?,
                        "aspectRatio": r.get::<_, String>(5)?,
                        "templates": parse_json_or(&r.get::<_, String>(6)?, json!([])),
                        "results": parse_json_or(&r.get::<_, String>(7)?, json!([])),
                        "system1Verdict": parse_json_opt(r.get::<_, Option<String>>(8)?),
                        "createdAt": r.get::<_, String>(9)?,
                    }))
                })
                .map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r.map_err(|e| e.to_string())?);
            }
            Ok(out)
        })
    }

    pub fn create_photoshoot(&self, business_id: &str, input: &Value) -> Result<(Value, String), String> {
        let id = new_id("pht");
        let ts = now_iso();
        let mode = str_field(input, "mode").unwrap_or_else(|| "guided".to_owned());
        let product_asset_id = input.get("productAssetId").and_then(Value::as_str).map(str::to_owned);
        let prompt = str_field(input, "prompt").unwrap_or_default();
        let aspect_ratio = str_field(input, "aspectRatio").unwrap_or_else(|| "9:16".to_owned());
        let templates = input.get("templates").cloned().unwrap_or_else(|| json!([]));
        let results = input.get("results").cloned().unwrap_or_else(|| json!([]));
        let sys1 = input
            .get("system1Verdict")
            .cloned()
            .unwrap_or(Value::Null);
        let sys1_str = if sys1.is_null() { None } else { Some(json_str(&sys1)) };

        self.with_conn(|c| {
            c.execute(
                "INSERT INTO photoshoots (id, business_id, mode, product_asset_id, prompt, aspect_ratio, templates_json, results_json, system1_verdict_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    &id,
                    business_id,
                    &mode,
                    &product_asset_id,
                    &prompt,
                    &aspect_ratio,
                    json_str(&templates),
                    json_str(&results),
                    sys1_str,
                    &ts,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(())
        })?;
        let token = self.push_undo(UndoRecord::DeleteRow {
            table: "photoshoots",
            id: id.clone(),
        });
        Ok((
            json!({
                "id": id,
                "businessId": business_id,
                "mode": mode,
                "productAssetId": product_asset_id,
                "prompt": prompt,
                "aspectRatio": aspect_ratio,
                "templates": templates,
                "results": results,
                "system1Verdict": sys1,
                "createdAt": ts,
            }),
            token,
        ))
    }

    // ── Promo Videos ─────────────────────────────────────────────────────────

    pub fn list_promo_videos(&self, business_id: &str) -> Result<Vec<Value>, String> {
        self.with_conn(|c| {
            let mut stmt = c
                .prepare("SELECT id, business_id, video_type, preset, prompt, duration_label, music_enabled, captions_enabled, input_assets_json, storyboard_json, video_data_url, system1_verdict_json, created_at FROM promo_videos WHERE business_id = ?1 ORDER BY created_at DESC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![business_id], map_video_row)
                .map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r.map_err(|e| e.to_string())?);
            }
            Ok(out)
        })
    }

    pub fn create_promo_video(&self, business_id: &str, input: &Value) -> Result<(Value, String), String> {
        let id = new_id("vid");
        let ts = now_iso();
        let video_type = str_field(input, "videoType").unwrap_or_else(|| "narrative".to_owned());
        let preset = str_field(input, "preset").unwrap_or_default();
        let prompt = str_field(input, "prompt").unwrap_or_default();
        let duration_label = str_field(input, "durationLabel").unwrap_or_else(|| "8s".to_owned());
        let music_enabled = input.get("musicEnabled").and_then(Value::as_bool).unwrap_or(true);
        let captions_enabled = input.get("captionsEnabled").and_then(Value::as_bool).unwrap_or(true);
        let input_assets = input.get("inputAssets").cloned().unwrap_or_else(|| json!([]));
        let storyboard = input.get("storyboard").cloned().unwrap_or_else(|| json!({}));
        let video_data_url = str_field(input, "videoDataUrl").unwrap_or_default();
        let sys1 = input.get("system1Verdict").cloned().unwrap_or(Value::Null);
        let sys1_str = if sys1.is_null() { None } else { Some(json_str(&sys1)) };

        self.with_conn(|c| {
            c.execute(
                "INSERT INTO promo_videos
                    (id, business_id, video_type, preset, prompt, duration_label, music_enabled, captions_enabled, input_assets_json, storyboard_json, video_data_url, system1_verdict_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    &id,
                    business_id,
                    &video_type,
                    &preset,
                    &prompt,
                    &duration_label,
                    if music_enabled { 1_i64 } else { 0_i64 },
                    if captions_enabled { 1_i64 } else { 0_i64 },
                    json_str(&input_assets),
                    json_str(&storyboard),
                    &video_data_url,
                    sys1_str,
                    &ts,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(())
        })?;
        let token = self.push_undo(UndoRecord::DeleteRow {
            table: "promo_videos",
            id: id.clone(),
        });
        Ok((
            json!({
                "id": id,
                "businessId": business_id,
                "videoType": video_type,
                "preset": preset,
                "prompt": prompt,
                "durationLabel": duration_label,
                "musicEnabled": music_enabled,
                "captionsEnabled": captions_enabled,
                "inputAssets": input_assets,
                "storyboard": storyboard,
                "videoDataUrl": video_data_url,
                "system1Verdict": sys1,
                "createdAt": ts,
            }),
            token,
        ))
    }

    pub fn update_promo_video_data(&self, id: &str, data_url: &str) -> Result<Option<Value>, String> {
        self.with_conn(|c| {
            let changed = c
                .execute(
                    "UPDATE promo_videos SET video_data_url = ?1 WHERE id = ?2",
                    params![data_url, id],
                )
                .map_err(|e| e.to_string())?;
            if changed == 0 {
                return Ok(None);
            }
            c.query_row(
                "SELECT id, business_id, video_type, preset, prompt, duration_label, music_enabled, captions_enabled, input_assets_json, storyboard_json, video_data_url, system1_verdict_json, created_at FROM promo_videos WHERE id = ?1",
                params![id],
                map_video_row,
            )
            .optional()
            .map_err(|e| e.to_string())
        })
    }

    // ── Brand Books ──────────────────────────────────────────────────────────

    pub fn get_brand_book(&self, business_id: &str) -> Result<Option<Value>, String> {
        self.with_conn(|c| {
            c.query_row(
                "SELECT id, business_id, slug, cover_image, selected_images_json, sections_json, published, updated_at FROM brand_books WHERE business_id = ?1",
                params![business_id],
                map_brand_book_row,
            )
            .optional()
            .map_err(|e| e.to_string())
        })
    }

    pub fn get_brand_book_by_slug(&self, slug: &str) -> Result<Option<Value>, String> {
        self.with_conn(|c| {
            c.query_row(
                "SELECT id, business_id, slug, cover_image, selected_images_json, sections_json, published, updated_at FROM brand_books WHERE slug = ?1",
                params![slug],
                map_brand_book_row,
            )
            .optional()
            .map_err(|e| e.to_string())
        })
    }

    pub fn upsert_brand_book(&self, business_id: &str, input: &Value) -> Result<Value, String> {
        let existing = self.get_brand_book(business_id)?;
        let id = existing
            .as_ref()
            .and_then(|e| str_field(e, "id"))
            .or_else(|| str_field(input, "id"))
            .unwrap_or_else(|| new_id("bbk"));
        let slug = existing
            .as_ref()
            .and_then(|e| str_field(e, "slug"))
            .or_else(|| str_field(input, "slug"))
            .unwrap_or_else(|| slugify(business_id));
        let cover_image = str_field(input, "coverImage")
            .or_else(|| existing.as_ref().and_then(|e| str_field(e, "coverImage")))
            .unwrap_or_default();
        let selected_images = input
            .get("selectedImages")
            .cloned()
            .or_else(|| existing.as_ref().and_then(|e| e.get("selectedImages").cloned()))
            .unwrap_or_else(|| json!([]));
        let sections = input
            .get("sections")
            .cloned()
            .or_else(|| existing.as_ref().and_then(|e| e.get("sections").cloned()))
            .unwrap_or_else(|| {
                json!({
                    "overviewTitle": "01 Brand Overview",
                    "logoRules": {
                        "clearSpacePx": 20,
                        "minWidthInch": "0.83 inch",
                        "minWidthPx": 80,
                        "note": "Always maintain clear space around the logo to preserve legibility and visual impact."
                    },
                    "typographyNote": "Pair the display serif headline with the clean sans-serif body face.",
                    "colorNotes": "Use the primary accent sparingly for actions and focal highlights.",
                    "voiceSummary": ""
                })
            });
        let published = input
            .get("published")
            .and_then(Value::as_bool)
            .or_else(|| existing.as_ref().and_then(|e| e.get("published").and_then(Value::as_bool)))
            .unwrap_or(false);
        let ts = now_iso();

        self.with_conn(|c| {
            c.execute(
                "INSERT INTO brand_books (id, business_id, slug, cover_image, selected_images_json, sections_json, published, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(business_id) DO UPDATE SET
                    cover_image = excluded.cover_image,
                    selected_images_json = excluded.selected_images_json,
                    sections_json = excluded.sections_json,
                    published = excluded.published,
                    updated_at = excluded.updated_at",
                params![
                    &id,
                    business_id,
                    &slug,
                    &cover_image,
                    json_str(&selected_images),
                    json_str(&sections),
                    if published { 1_i64 } else { 0_i64 },
                    &ts,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(json!({
                "id": id,
                "businessId": business_id,
                "slug": slug,
                "coverImage": cover_image,
                "selectedImages": selected_images,
                "sections": sections,
                "published": published,
                "updatedAt": ts,
            }))
        })
    }

    // ── Websites ─────────────────────────────────────────────────────────────

    pub fn list_websites(&self, business_id: &str) -> Result<Vec<Value>, String> {
        self.with_conn(|c| {
            let mut stmt = c
                .prepare("SELECT id, business_id, slug, version_number, prompt, html_content, published, created_at FROM websites WHERE business_id = ?1 ORDER BY version_number DESC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![business_id], map_website_row)
                .map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r.map_err(|e| e.to_string())?);
            }
            Ok(out)
        })
    }

    pub fn get_website_by_slug(&self, slug: &str, version: Option<i64>) -> Result<Option<Value>, String> {
        self.with_conn(|c| match version {
            Some(v) => c
                .query_row(
                    "SELECT id, business_id, slug, version_number, prompt, html_content, published, created_at FROM websites WHERE slug = ?1 AND version_number = ?2 LIMIT 1",
                    params![slug, v],
                    map_website_row,
                )
                .optional()
                .map_err(|e| e.to_string()),
            None => c
                .query_row(
                    "SELECT id, business_id, slug, version_number, prompt, html_content, published, created_at FROM websites WHERE slug = ?1 ORDER BY version_number DESC LIMIT 1",
                    params![slug],
                    map_website_row,
                )
                .optional()
                .map_err(|e| e.to_string()),
        })
    }

    pub fn create_website_version(&self, business_id: &str, input: &Value) -> Result<(Value, String), String> {
        let id = new_id("web");
        let ts = now_iso();
        let slug = str_field(input, "slug").unwrap_or_else(|| slugify(business_id));
        let version_number = input.get("versionNumber").and_then(Value::as_i64).unwrap_or(1);
        let prompt = str_field(input, "prompt").unwrap_or_default();
        let html_content = str_field(input, "htmlContent").unwrap_or_default();
        let published = input.get("published").and_then(Value::as_bool).unwrap_or(false);

        self.with_conn(|c| {
            c.execute(
                "INSERT INTO websites (id, business_id, slug, version_number, prompt, html_content, published, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    &id,
                    business_id,
                    &slug,
                    version_number,
                    &prompt,
                    &html_content,
                    if published { 1_i64 } else { 0_i64 },
                    &ts,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(())
        })?;
        let token = self.push_undo(UndoRecord::DeleteRow {
            table: "websites",
            id: id.clone(),
        });
        Ok((
            json!({
                "id": id,
                "businessId": business_id,
                "slug": slug,
                "versionNumber": version_number,
                "prompt": prompt,
                "htmlContent": html_content,
                "published": published,
                "createdAt": ts,
            }),
            token,
        ))
    }

    pub fn set_website_published(&self, id: &str, published: bool) -> Result<Option<Value>, String> {
        self.with_conn(|c| {
            let n = c
                .execute(
                    "UPDATE websites SET published = ?1 WHERE id = ?2",
                    params![if published { 1_i64 } else { 0_i64 }, id],
                )
                .map_err(|e| e.to_string())?;
            if n == 0 {
                return Ok(None);
            }
            c.query_row(
                "SELECT id, business_id, slug, version_number, prompt, html_content, published, created_at FROM websites WHERE id = ?1",
                params![id],
                map_website_row,
            )
            .optional()
            .map_err(|e| e.to_string())
        })
    }

    pub fn delete_website(&self, id: &str) -> Result<bool, String> {
        self.with_conn(|c| {
            Ok(c.execute("DELETE FROM websites WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?
                > 0)
        })
    }

    // ── Agent Messages ───────────────────────────────────────────────────────

    pub fn list_agent_messages(&self, business_id: &str) -> Result<Vec<Value>, String> {
        self.with_conn(|c| {
            let mut stmt = c
                .prepare("SELECT id, business_id, role, content, attachments_json, system1_route_json, tool_actions_json, created_at FROM agent_messages WHERE business_id = ?1 ORDER BY created_at ASC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![business_id], |r| {
                    Ok(json!({
                        "id": r.get::<_, String>(0)?,
                        "businessId": r.get::<_, String>(1)?,
                        "role": r.get::<_, String>(2)?,
                        "content": r.get::<_, String>(3)?,
                        "attachments": parse_json_or(&r.get::<_, String>(4)?, json!([])),
                        "system1Route": parse_json_opt(r.get::<_, Option<String>>(5)?),
                        "toolActions": parse_json_or(&r.get::<_, String>(6)?, json!([])),
                        "createdAt": r.get::<_, String>(7)?,
                    }))
                })
                .map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r.map_err(|e| e.to_string())?);
            }
            Ok(out)
        })
    }

    pub fn add_agent_message(&self, business_id: &str, input: &Value) -> Result<Value, String> {
        let id = new_id("msg");
        let ts = now_iso();
        let role = str_field(input, "role").unwrap_or_else(|| "user".to_owned());
        let content = str_field(input, "content").unwrap_or_default();
        let attachments = input.get("attachments").cloned().unwrap_or_else(|| json!([]));
        let sys1 = input.get("system1Route").cloned().unwrap_or(Value::Null);
        let sys1_str = if sys1.is_null() { None } else { Some(json_str(&sys1)) };
        let tool_actions = input.get("toolActions").cloned().unwrap_or_else(|| json!([]));

        self.with_conn(|c| {
            c.execute(
                "INSERT INTO agent_messages (id, business_id, role, content, attachments_json, system1_route_json, tool_actions_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    &id,
                    business_id,
                    &role,
                    &content,
                    json_str(&attachments),
                    sys1_str,
                    json_str(&tool_actions),
                    &ts,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(json!({
                "id": id,
                "businessId": business_id,
                "role": role,
                "content": content,
                "attachments": attachments,
                "system1Route": sys1,
                "toolActions": tool_actions,
                "createdAt": ts,
            }))
        })
    }

    // ── Growth Reports ───────────────────────────────────────────────────────

    pub fn list_growth_reports(&self, business_id: &str, kind: Option<&str>) -> Result<Vec<Value>, String> {
        self.with_conn(|c| {
            let mut out = Vec::new();
            let map_fn = |r: &rusqlite::Row<'_>| {
                Ok(json!({
                    "id": r.get::<_, String>(0)?,
                    "businessId": r.get::<_, String>(1)?,
                    "kind": r.get::<_, String>(2)?,
                    "title": r.get::<_, String>(3)?,
                    "targetUrl": r.get::<_, String>(4)?,
                    "score": r.get::<_, i64>(5)?,
                    "payload": parse_json_or(&r.get::<_, String>(6)?, json!({})),
                    "system1Verdict": parse_json_opt(r.get::<_, Option<String>>(7)?),
                    "createdAt": r.get::<_, String>(8)?,
                }))
            };
            if let Some(k) = kind.filter(|s| !s.trim().is_empty()) {
                let mut stmt = c
                    .prepare("SELECT id, business_id, kind, title, target_url, score, payload_json, system1_verdict_json, created_at FROM growth_reports WHERE business_id = ?1 AND kind = ?2 ORDER BY created_at DESC LIMIT 40")
                    .map_err(|e| e.to_string())?;
                for r in stmt.query_map(params![business_id, k], map_fn).map_err(|e| e.to_string())? {
                    out.push(r.map_err(|e| e.to_string())?);
                }
            } else {
                let mut stmt = c
                    .prepare("SELECT id, business_id, kind, title, target_url, score, payload_json, system1_verdict_json, created_at FROM growth_reports WHERE business_id = ?1 ORDER BY created_at DESC LIMIT 60")
                    .map_err(|e| e.to_string())?;
                for r in stmt.query_map(params![business_id], map_fn).map_err(|e| e.to_string())? {
                    out.push(r.map_err(|e| e.to_string())?);
                }
            }
            Ok(out)
        })
    }

    pub fn create_growth_report(&self, business_id: &str, input: &Value) -> Result<(Value, String), String> {
        let id = new_id("grp");
        let ts = now_iso();
        let kind = str_field(input, "kind").unwrap_or_else(|| "seo-geo".to_owned());
        let title = str_field(input, "title").unwrap_or_else(|| "Growth Report".to_owned());
        let target_url = str_field(input, "targetUrl").unwrap_or_default();
        let score = input.get("score").and_then(Value::as_f64).unwrap_or(0.0).round() as i64;
        let payload = input.get("payload").cloned().unwrap_or_else(|| json!({}));
        let sys1 = input.get("system1Verdict").cloned().unwrap_or(Value::Null);
        let sys1_str = if sys1.is_null() { None } else { Some(json_str(&sys1)) };

        self.with_conn(|c| {
            c.execute(
                "INSERT INTO growth_reports (id, business_id, kind, title, target_url, score, payload_json, system1_verdict_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    &id,
                    business_id,
                    &kind,
                    &title,
                    &target_url,
                    score,
                    json_str(&payload),
                    sys1_str,
                    &ts,
                ],
            )
            .map_err(|e| e.to_string())?;
            Ok(())
        })?;
        let token = self.push_undo(UndoRecord::DeleteRow {
            table: "growth_reports",
            id: id.clone(),
        });
        Ok((
            json!({
                "id": id,
                "businessId": business_id,
                "kind": kind,
                "title": title,
                "targetUrl": target_url,
                "score": score,
                "payload": payload,
                "system1Verdict": sys1,
                "createdAt": ts,
            }),
            token,
        ))
    }

    pub fn delete_growth_report(&self, id: &str) -> Result<bool, String> {
        self.with_conn(|c| {
            Ok(c.execute("DELETE FROM growth_reports WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?
                > 0)
        })
    }

    // ── App Settings ─────────────────────────────────────────────────────────

    pub fn get_setting(&self, key: &str, fallback: Value) -> Result<Value, String> {
        self.with_conn(|c| {
            let raw: Option<String> = c
                .query_row(
                    "SELECT value_json FROM app_settings WHERE key = ?1",
                    params![key],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            Ok(raw
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or(fallback))
        })
    }

    pub fn set_setting(&self, key: &str, value: &Value) -> Result<(), String> {
        self.with_conn(|c| {
            c.execute(
                "INSERT INTO app_settings (key, value_json) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
                params![key, json_str(value)],
            )
            .map_err(|e| e.to_string())?;
            Ok(())
        })
    }

    // ── GAP Saga @compensate Undo ────────────────────────────────────────────

    pub fn undo_last_action(&self, token: Option<&str>) -> Result<(bool, String), String> {
        let popped = {
            let mut st = self
                .undo_stack
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(t) = token.filter(|s| !s.trim().is_empty()) {
                st.iter()
                    .position(|(k, _)| k == t)
                    .and_then(|idx| st.remove(idx))
            } else {
                st.pop_back()
            }
        };
        let Some((tok, rec)) = popped else {
            return Ok((false, "no undoable action on stack".to_owned()));
        };
        match rec {
            UndoRecord::DeleteRow { table, id } => {
                let sql = match table {
                    "businesses" => "DELETE FROM businesses WHERE id = ?1",
                    "catalog_items" => "DELETE FROM catalog_items WHERE id = ?1",
                    "assets" => "DELETE FROM assets WHERE id = ?1",
                    "campaigns" => "DELETE FROM campaigns WHERE id = ?1",
                    "photoshoots" => "DELETE FROM photoshoots WHERE id = ?1",
                    "promo_videos" => "DELETE FROM promo_videos WHERE id = ?1",
                    "websites" => "DELETE FROM websites WHERE id = ?1",
                    "growth_reports" => "DELETE FROM growth_reports WHERE id = ?1",
                    _ => return Ok((false, format!("unsupported undo table {table}"))),
                };
                self.with_conn(|c| {
                    c.execute(sql, params![&id]).map_err(|e| e.to_string())?;
                    Ok((true, format!("rolled back {table}:{id} ({tok})")))
                })
            }
            UndoRecord::RestoreRow { table, row } => {
                if table == "businesses" {
                    let id = str_field(&row, "id").unwrap_or_else(|| new_id("biz"));
                    let ts = now_iso();
                    self.with_conn(|c| {
                        c.execute(
                            "INSERT OR IGNORE INTO businesses
                                (id, name, url, logo_url, tagline, overview, colors_json, fonts_json, brand_values_json, brand_aesthetic_json, tone_of_voice_json, model_preferences_json, business_details_json, website_screenshot_svg, is_active, created_at, updated_at)
                             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
                            params![
                                &id,
                                str_field(&row, "name").unwrap_or_default(),
                                str_field(&row, "url").unwrap_or_default(),
                                str_field(&row, "logoUrl").unwrap_or_default(),
                                str_field(&row, "tagline").unwrap_or_default(),
                                str_field(&row, "overview").unwrap_or_default(),
                                json_str(row.get("colors").unwrap_or(&json!([]))),
                                json_str(row.get("fonts").unwrap_or(&json!([]))),
                                json_str(row.get("brandValues").unwrap_or(&json!([]))),
                                json_str(row.get("brandAesthetic").unwrap_or(&json!([]))),
                                json_str(row.get("toneOfVoice").unwrap_or(&json!([]))),
                                json_str(row.get("modelPreferences").unwrap_or(&default_model_prefs())),
                                json_str(row.get("businessDetails").unwrap_or(&default_business_details())),
                                str_field(&row, "websiteScreenshotSvg").unwrap_or_default(),
                                if row.get("isActive").and_then(Value::as_bool).unwrap_or(false) { 1_i64 } else { 0_i64 },
                                str_field(&row, "createdAt").unwrap_or_else(|| ts.clone()),
                                ts,
                            ],
                        )
                        .map_err(|e| e.to_string())?;
                        Ok((true, format!("restored business {id} ({tok})")))
                    })
                } else {
                    Ok((false, format!("unsupported restore table {table}")))
                }
            }
        }
    }
}

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn json_str(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "{}".to_owned())
}

fn default_model_prefs() -> Value {
    json!({
        "enabled": false,
        "ageRange": "25-40",
        "genderPresentation": "Diverse & inclusive",
        "ethnicityTraits": "Natural everyday representation",
        "stylingVibe": "Authentic modern editorial",
        "wardrobeColors": "Matches brand palette",
        "notes": ""
    })
}

fn default_business_details() -> Value {
    json!({
        "address": "",
        "phone": "",
        "openHours": "",
        "socials": {
            "facebook": "",
            "instagram": "",
            "x": "",
            "youtube": "",
            "linkedin": "",
            "tiktok": ""
        },
        "ctaLinks": [],
        "industry": "",
        "subcategory": ""
    })
}

fn map_provider_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<ProviderConfigRow> {
    let models_raw: String = r.get(7)?;
    let caps_raw: String = r.get(8)?;
    let headers_raw: String = r.get(9)?;
    let models: Vec<String> = serde_json::from_str(&models_raw).unwrap_or_default();
    let capabilities: Vec<String> = serde_json::from_str(&caps_raw).unwrap_or_default();
    let extra_headers: Map<String, Value> = serde_json::from_str(&headers_raw).unwrap_or_default();
    Ok(ProviderConfigRow {
        id: r.get(0)?,
        name: r.get(1)?,
        category: r.get(2)?,
        protocol: r.get(3)?,
        base_url: r.get(4)?,
        api_key: r.get(5)?,
        default_model: r.get(6)?,
        models,
        capabilities,
        extra_headers,
        enabled: r.get::<_, i64>(10)? != 0,
        updated_at: r.get(11)?,
    })
}

fn map_business_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "name": r.get::<_, String>(1)?,
        "url": r.get::<_, String>(2)?,
        "logoUrl": r.get::<_, String>(3)?,
        "tagline": r.get::<_, String>(4)?,
        "overview": r.get::<_, String>(5)?,
        "colors": parse_json_or(&r.get::<_, String>(6)?, json!([])),
        "fonts": parse_json_or(&r.get::<_, String>(7)?, json!([])),
        "brandValues": parse_json_or(&r.get::<_, String>(8)?, json!([])),
        "brandAesthetic": parse_json_or(&r.get::<_, String>(9)?, json!([])),
        "toneOfVoice": parse_json_or(&r.get::<_, String>(10)?, json!([])),
        "modelPreferences": parse_json_or(&r.get::<_, String>(11)?, default_model_prefs()),
        "businessDetails": parse_json_or(&r.get::<_, String>(12)?, default_business_details()),
        "websiteScreenshotSvg": r.get::<_, String>(13)?,
        "isActive": r.get::<_, i64>(14)? != 0,
        "createdAt": r.get::<_, String>(15)?,
        "updatedAt": r.get::<_, String>(16)?,
    }))
}

fn map_catalog_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "businessId": r.get::<_, String>(1)?,
        "title": r.get::<_, String>(2)?,
        "description": r.get::<_, String>(3)?,
        "price": r.get::<_, String>(4)?,
        "productUrl": r.get::<_, String>(5)?,
        "category": r.get::<_, String>(6)?,
        "isService": r.get::<_, i64>(7)? != 0,
        "images": parse_json_or(&r.get::<_, String>(8)?, json!([])),
        "createdAt": r.get::<_, String>(9)?,
    }))
}

fn map_asset_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "businessId": r.get::<_, String>(1)?,
        "kind": r.get::<_, String>(2)?,
        "title": r.get::<_, String>(3)?,
        "mimeType": r.get::<_, String>(4)?,
        "urlOrData": r.get::<_, String>(5)?,
        "width": r.get::<_, i64>(6)?,
        "height": r.get::<_, i64>(7)?,
        "source": r.get::<_, String>(8)?,
        "metadata": parse_json_or(&r.get::<_, String>(9)?, json!({})),
        "createdAt": r.get::<_, String>(10)?,
    }))
}

fn map_creative_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "campaignId": r.get::<_, String>(1)?,
        "title": r.get::<_, String>(2)?,
        "headline": r.get::<_, String>(3)?,
        "subtext": r.get::<_, String>(4)?,
        "cta": r.get::<_, String>(5)?,
        "layoutStyle": r.get::<_, String>(6)?,
        "aspectRatio": r.get::<_, String>(7)?,
        "bgColor": r.get::<_, String>(8)?,
        "accentColor": r.get::<_, String>(9)?,
        "textColor": r.get::<_, String>(10)?,
        "fontHeading": r.get::<_, String>(11)?,
        "fontBody": r.get::<_, String>(12)?,
        "imageUrl": r.get::<_, String>(13)?,
        "overrides": parse_json_or(&r.get::<_, String>(14)?, json!({})),
        "system1Score": parse_json_opt(r.get::<_, Option<String>>(15)?),
        "createdAt": r.get::<_, String>(16)?,
    }))
}

fn map_video_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "businessId": r.get::<_, String>(1)?,
        "videoType": r.get::<_, String>(2)?,
        "preset": r.get::<_, String>(3)?,
        "prompt": r.get::<_, String>(4)?,
        "durationLabel": r.get::<_, String>(5)?,
        "musicEnabled": r.get::<_, i64>(6)? != 0,
        "captionsEnabled": r.get::<_, i64>(7)? != 0,
        "inputAssets": parse_json_or(&r.get::<_, String>(8)?, json!([])),
        "storyboard": parse_json_or(&r.get::<_, String>(9)?, json!({})),
        "videoDataUrl": r.get::<_, String>(10)?,
        "system1Verdict": parse_json_opt(r.get::<_, Option<String>>(11)?),
        "createdAt": r.get::<_, String>(12)?,
    }))
}

fn map_brand_book_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "businessId": r.get::<_, String>(1)?,
        "slug": r.get::<_, String>(2)?,
        "coverImage": r.get::<_, String>(3)?,
        "selectedImages": parse_json_or(&r.get::<_, String>(4)?, json!([])),
        "sections": parse_json_or(&r.get::<_, String>(5)?, json!({})),
        "published": r.get::<_, i64>(6)? != 0,
        "updatedAt": r.get::<_, String>(7)?,
    }))
}

fn map_website_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "businessId": r.get::<_, String>(1)?,
        "slug": r.get::<_, String>(2)?,
        "versionNumber": r.get::<_, i64>(3)?,
        "prompt": r.get::<_, String>(4)?,
        "htmlContent": r.get::<_, String>(5)?,
        "published": r.get::<_, i64>(6)? != 0,
        "createdAt": r.get::<_, String>(7)?,
    }))
}
