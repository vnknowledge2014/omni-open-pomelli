use std::fmt;
use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use axum::Router;
use gap_core::config::GapConfig;
use gap_core::snapshot::TrustTier;
use gap_sec::crypto::hex_encode;
use gap_server::{EmbeddedGateway, EmbeddedGatewayBuilder};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};

use crate::a2a_agent::PomelliA2aAgent;
use crate::connector::{PomelliConnector, RuntimeMetaSnapshot};
use crate::db::{PomelliDb, resolve_secret};
use crate::policy::{PomelliAuditChain, PomelliSafetyProfile};
use crate::s1_bridge::OllamaS1Bridge;

#[derive(Debug, Clone)]
pub enum RuntimeError {
    Config(String),
    Gateway(String),
    Transport(String),
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(m) => write!(f, "config error: {m}"),
            Self::Gateway(m) => write!(f, "gateway error: {m}"),
            Self::Transport(m) => write!(f, "transport error: {m}"),
        }
    }
}

impl std::error::Error for RuntimeError {}

#[must_use]
pub fn default_pomelli_uds_path() -> Option<PathBuf> {
    #[cfg(unix)]
    {
        std::env::var_os("HOME")
            .filter(|h| !h.is_empty())
            .map(|h| PathBuf::from(h).join(".gap").join("run").join("pomelli.sock"))
    }
    #[cfg(not(unix))]
    {
        None
    }
}

#[derive(Debug, Clone)]
pub struct PomelliGapConfig {
    pub listen_addr: SocketAddr,
    pub web_dir: Option<PathBuf>,
    pub db_path: PathBuf,
    pub state_dir: PathBuf,
    pub project_root: PathBuf,
    pub uds_path: Option<PathBuf>,
    pub safety_profile: PomelliSafetyProfile,
    pub node_id: String,
    pub enable_s1_bridge: bool,
}

impl Default for PomelliGapConfig {
    fn default() -> Self {
        Self {
            listen_addr: SocketAddr::from(([127, 0, 0, 1], 4173)),
            web_dir: Some(PathBuf::from("build")),
            db_path: PathBuf::from("data/pomelli.db"),
            state_dir: PathBuf::from(".gap-state"),
            project_root: PathBuf::from("."),
            uds_path: default_pomelli_uds_path(),
            safety_profile: PomelliSafetyProfile::Standard,
            node_id: "pomelli-gap".to_owned(),
            enable_s1_bridge: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PomelliGapStatus {
    pub gap_version: String,
    pub node_id: String,
    pub http_endpoint: String,
    pub uds_endpoint: Option<String>,
    pub safety_profile: String,
    pub snapshot_generation: u64,
    pub s1_router: String,
    pub using_s1: bool,
    pub warnings: Vec<String>,
}

pub struct PomelliGapRuntime {
    pub gateway: Arc<EmbeddedGateway>,
    pub db: PomelliDb,
    pub audit: PomelliAuditChain,
    pub status: PomelliGapStatus,
    _s1_bridge: Option<OllamaS1Bridge>,
    uds_shutdown: Option<gap_ngc_sdk::uds::CancellationToken>,
    uds_task: Option<tokio::task::JoinHandle<()>>,
    uds_cleanup: Option<PathBuf>,
}

impl fmt::Debug for PomelliGapRuntime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PomelliGapRuntime")
            .field("status", &self.status)
            .finish_non_exhaustive()
    }
}

impl PomelliGapRuntime {
    pub async fn assemble(config: PomelliGapConfig) -> Result<Self, RuntimeError> {
        fs::create_dir_all(&config.state_dir)
            .map_err(|e| RuntimeError::Config(format!("create state_dir failed: {e}")))?;
        ensure_receipt_signing_key(&config.state_dir)?;

        let db = PomelliDb::open(&config.db_path)
            .map_err(|e| RuntimeError::Config(format!("open pomelli db failed: {e}")))?;
        let audit = PomelliAuditChain::new();
        let policy_store = Arc::new(
            config
                .safety_profile
                .compile_policy_store()
                .map_err(|e| RuntimeError::Config(format!("Cedar compile failed: {e}")))?,
        );

        let mut s1_bridge: Option<OllamaS1Bridge> = None;
        let mut s1_endpoint: Option<String> = None;
        let mut s1_model: Option<String> = None;
        if config.enable_s1_bridge
            && let Ok(route) = db.get_route("system1")
            && let Ok(Some(prov)) = db.get_provider_raw(&route.provider_id)
            && prov.protocol == "ollama-systemone"
        {
            let key = resolve_secret(&prov.api_key);
            let model = if route.model.trim().is_empty() {
                prov.default_model.clone()
            } else {
                route.model.clone()
            };
            match OllamaS1Bridge::start(
                &prov.base_url,
                &model,
                (!key.is_empty()).then_some(key),
                Duration::from_secs(6),
            )
            .await
            {
                Ok(b) => {
                    s1_endpoint = Some(b.endpoint_url().to_owned());
                    s1_model = Some(model);
                    s1_bridge = Some(b);
                }
                Err(e) => {
                    eprintln!("[pomelli-gap] WARN: OllamaS1Bridge disabled ({e})");
                }
            }
        }

        let gap_cfg = build_gap_config(
            &config,
            s1_endpoint.as_deref(),
            s1_model.as_deref(),
        )?;

        let http_ep = format!("http://{}", config.listen_addr);
        let meta = Arc::new(RwLock::new(RuntimeMetaSnapshot {
            safety_profile: config.safety_profile,
            snapshot_generation: 1,
            uds_socket: config
                .uds_path
                .as_ref()
                .map_or_else(String::new, |p| format!("unix://{}", p.display())),
            http_endpoint: http_ep.clone(),
            s1_router: "baseline".to_owned(),
            using_s1: false,
        }));

        let a2a = PomelliA2aAgent::new(db.clone(), audit.clone());
        let connector = PomelliConnector::new(
            db.clone(),
            audit.clone(),
            a2a.clone(),
            config.project_root.clone(),
            Arc::clone(&meta),
        );
        let peer_connector = connector.clone();

        let gw = EmbeddedGatewayBuilder::from_config(gap_cfg)
            .with_base_dir(&config.state_dir)
            .with_sqlite_path(config.state_dir.join("context.db"))
            .with_branch("pomelli", TrustTier::T1, connector)
            .map_err(|e| RuntimeError::Gateway(e.to_string()))?
            .with_a2a_text_agent(Arc::new(a2a))
            .with_a2a_base_url(http_ep.clone())
            .with_policy_store(policy_store)
            .build()
            .await
            .map_err(|e| RuntimeError::Gateway(e.to_string()))?;

        let gw_arc = Arc::new(gw);
        let discovery = &gw_arc.assembled().discovery;
        let snap_gen = gw_arc.assembled().snapshot_handle.generation();
        let router_label = if discovery.using_s1 {
            format!("s1:ollama:{}", s1_model.as_deref().unwrap_or("laya"))
        } else {
            discovery.router_id().to_owned()
        };
        let mut warnings: Vec<String> = gw_arc
            .warnings()
            .iter()
            .map(|w| format!("[{}] {}: {}", w.branch_id, w.code, w.message))
            .collect();

        let mut uds_endpoint: Option<String> = None;
        let mut uds_shutdown: Option<gap_ngc_sdk::uds::CancellationToken> = None;
        let mut uds_task: Option<tokio::task::JoinHandle<()>> = None;
        let mut uds_cleanup: Option<PathBuf> = None;

        #[cfg(unix)]
        if let Some(ref sock_path) = config.uds_path {
            if let Some(parent) = sock_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            match gap_ngc_sdk::uds::bind_secure_uds(sock_path).and_then(|l| {
                gap_ngc_sdk::uds::socket_owner_uid(sock_path).map(|uid| (l, uid))
            }) {
                Ok((listener, owner_uid)) => {
                    let cancel = gap_ngc_sdk::uds::CancellationToken::new();
                    let cancel_bg = cancel.clone();
                    let core = Arc::new(gap_ngc_sdk::core::ServerCore::new(
                        peer_connector,
                        gap_ngc_sdk::core::ServerConfig::default(),
                    ));
                    let handle = tokio::spawn(async move {
                        let _ = gap_ngc_sdk::uds::serve_uds_with_listener(
                            listener,
                            owner_uid,
                            core,
                            gap_ngc_sdk::uds::UdsServeOptions::default(),
                            cancel_bg,
                        )
                        .await;
                    });
                    uds_endpoint = Some(format!("unix://{}", sock_path.display()));
                    uds_shutdown = Some(cancel);
                    uds_task = Some(handle);
                    uds_cleanup = Some(sock_path.clone());
                }
                Err(err) => {
                    warnings.push(format!(
                        "[uds] WARN: {} unavailable ({err}); continuing HTTP-only",
                        sock_path.display()
                    ));
                }
            }
        }
        #[cfg(not(unix))]
        let _ = &peer_connector;

        {
            let mut m = meta
                .write()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            m.snapshot_generation = snap_gen;
            m.uds_socket = uds_endpoint.clone().unwrap_or_default();
            m.s1_router = router_label.clone();
            m.using_s1 = discovery.using_s1;
        }

        let status = PomelliGapStatus {
            gap_version: "2.2.0".to_owned(),
            node_id: config.node_id,
            http_endpoint: http_ep,
            uds_endpoint,
            safety_profile: config.safety_profile.as_str().to_owned(),
            snapshot_generation: snap_gen,
            s1_router: router_label,
            using_s1: discovery.using_s1,
            warnings,
        };

        Ok(Self {
            gateway: gw_arc,
            db,
            audit,
            status,
            _s1_bridge: s1_bridge,
            uds_shutdown,
            uds_task,
            uds_cleanup,
        })
    }

    /// Builds an Axum router merging explicit GAP routes (`/graphql`, `/graphql/stream`,
    /// `/ag-ui`, `/mcp`, `/a2a`, `/.well-known/agent-card.json`, `/healthz`, `/readyz`, `/metrics`)
    /// with the compiled Svelte 5 static SPA (`ServeDir` + `index.html` fallback).
    pub fn build_router(&self, web_dir: Option<&Path>) -> Router {
        let gap_routes = self.gateway.routes_explicit();
        let cors = CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any);
        if let Some(dir) = web_dir
            && dir.join("index.html").is_file()
        {
            let index = dir.join("index.html");
            let serve = ServeDir::new(dir).fallback(ServeFile::new(index));
            gap_routes.fallback_service(serve).layer(cors)
        } else {
            gap_routes.layer(cors)
        }
    }

    pub async fn serve(mut self, listen_addr: SocketAddr, web_dir: Option<PathBuf>) -> Result<(), RuntimeError> {
        let router = self.build_router(web_dir.as_deref());
        let listener = TcpListener::bind(listen_addr)
            .await
            .map_err(|e| RuntimeError::Transport(format!("bind {listen_addr} failed: {e}")))?;

        eprintln!(
            "pomelli-gap v{} ready | HTTP={} | UDS={} | S1={} | gen={} | warnings={}",
            self.status.gap_version,
            self.status.http_endpoint,
            self.status.uds_endpoint.as_deref().unwrap_or("disabled"),
            self.status.s1_router,
            self.status.snapshot_generation,
            self.status.warnings.len(),
        );
        for w in &self.status.warnings {
            eprintln!("  warn: {w}");
        }

        let serve_res = axum::serve(listener, router)
            .with_graceful_shutdown(shutdown_signal())
            .await
            .map_err(|e| RuntimeError::Transport(format!("axum serve failed: {e}")));

        self.shutdown_uds().await;
        serve_res
    }

    pub async fn shutdown_uds(&mut self) {
        if let Some(cancel) = self.uds_shutdown.take() {
            cancel.cancel();
        }
        if let Some(task) = self.uds_task.take() {
            let _ = tokio::time::timeout(Duration::from_secs(2), task).await;
        }
        if let Some(path) = self.uds_cleanup.take() {
            let _ = fs::remove_file(path);
        }
    }
}

pub async fn serve_stdio(config: PomelliGapConfig) -> Result<(), RuntimeError> {
    let db = PomelliDb::open(&config.db_path).map_err(RuntimeError::Config)?;
    let audit = PomelliAuditChain::new();
    let meta = Arc::new(RwLock::new(RuntimeMetaSnapshot {
        safety_profile: config.safety_profile,
        ..RuntimeMetaSnapshot::default()
    }));
    let a2a = PomelliA2aAgent::new(db.clone(), audit.clone());
    let connector = PomelliConnector::new(db, audit, a2a, config.project_root, meta);
    let core = Arc::new(gap_ngc_sdk::core::ServerCore::new(
        connector,
        gap_ngc_sdk::core::ServerConfig::default(),
    ));
    gap_ngc_sdk::stdio::serve_process_stdio(core)
        .await
        .map_err(|e| RuntimeError::Transport(format!("stdio server failed: {e}")))
}

pub async fn run_doctor(config: PomelliGapConfig) -> Value {
    let db_check = PomelliDb::open(&config.db_path).map(|d| {
        let biz = d.list_businesses().map_or(0, |v| v.len());
        let prov = d.list_providers_raw().map_or(0, |v| v.len());
        json!({ "ok": true, "businesses": biz, "providers": prov })
    });
    let cedar_ok = config.safety_profile.compile_policy_store().is_ok();
    let web_ok = config
        .web_dir
        .as_ref()
        .is_some_and(|d| d.join("index.html").is_file());
    let cfg_ok = build_gap_config(&config, None, None).is_ok();

    let llm_status = if let Ok(db) = PomelliDb::open(&config.db_path) {
        crate::providers::test_provider(&db, "ollama").await
    } else {
        json!({ "ok": false, "error": "db unavailable" })
    };
    let s1_status = if let Ok(db) = PomelliDb::open(&config.db_path) {
        crate::providers::test_provider(&db, "ollama-systemone").await
    } else {
        json!({ "ok": false, "error": "db unavailable" })
    };

    json!({
        "gapVersion": "2.2.0",
        "cedarPolicyValid": cedar_ok,
        "gapConfigValid": cfg_ok,
        "webBundleReady": web_ok,
        "sqlite": db_check.unwrap_or_else(|e| json!({ "ok": false, "error": e })),
        "ollamaLlm": llm_status,
        "ollamaSystem1": s1_status,
    })
}

fn toml_escape(raw: &str) -> String {
    raw.replace('\\', "\\\\").replace('"', "\\\"")
}

fn build_gap_config(
    config: &PomelliGapConfig,
    s1_endpoint: Option<&str>,
    s1_model: Option<&str>,
) -> Result<GapConfig, RuntimeError> {
    let sqlite = toml_escape(&config.state_dir.join("context.db").display().to_string());
    let node_id = toml_escape(&config.node_id);
    let mut toml = format!(
        r#"
profile = "dev"

[auth]
allow_anonymous = true

[storage]
sqlite_path = "{sqlite}"

[server]
listen = "{}"
shutdown_grace_ms = 2000

[limits]
request_deadline_ms = 120000

[gateway.fast_path]
operation_cache_enabled = true
operation_cache_max_entries = 4096
pre_parse_response_cache = true

[exec.micro_batch]
enabled = true
window_us = 150
max_batch = 32
ring_capacity = 512

[federation]
node_id = "{node_id}"
max_hops = 4
inbound_enabled = true

[federation.mtls]
require_client_cert = false
"#,
        config.listen_addr
    );

    if let Some(ep) = s1_endpoint {
        let model = s1_model.unwrap_or("laya:322m-multilingual-bf16");
        toml.push_str(&format!(
            r#"
[router]
provider = "http_sidecar"
endpoint = "{}"
model = "{}"
timeout_ms = 5000
use_system_ca_bundle = true
pqc_tls_mode = "classical_only"
"#,
            toml_escape(ep),
            toml_escape(model),
        ));
    }

    GapConfig::from_toml_str(&toml)
        .map_err(|e| RuntimeError::Config(format!("invalid GapConfig TOML: {e}")))
}

fn ensure_receipt_signing_key(state_dir: &Path) -> Result<(), RuntimeError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if let Ok(meta) = fs::symlink_metadata(state_dir)
            && !meta.file_type().is_symlink()
            && meta.is_dir()
        {
            let _ = fs::set_permissions(state_dir, fs::Permissions::from_mode(0o700));
        }
    }
    let key_path = state_dir.join("receipt-signing.key");
    if let Ok(meta) = fs::symlink_metadata(&key_path) {
        if meta.file_type().is_symlink() {
            return Err(RuntimeError::Config(
                "receipt-signing.key must not be a symlink".to_owned(),
            ));
        }
        return Ok(());
    }
    let mut seed = [0_u8; 32];
    #[cfg(unix)]
    {
        use std::io::Read as _;
        let mut f = fs::File::open("/dev/urandom")
            .map_err(|e| RuntimeError::Config(format!("open /dev/urandom failed: {e}")))?;
        f.read_exact(&mut seed)
            .map_err(|e| RuntimeError::Config(format!("read CSPRNG failed: {e}")))?;
    }
    #[cfg(not(unix))]
    {
        let u1 = uuid::Uuid::new_v4();
        let u2 = uuid::Uuid::new_v4();
        seed[..16].copy_from_slice(u1.as_bytes());
        seed[16..].copy_from_slice(u2.as_bytes());
    }
    let encoded = format!("{}\n", hex_encode(&seed));
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.mode(0o600);
    }
    match opts.open(&key_path) {
        Ok(mut file) => {
            use std::io::Write as _;
            file.write_all(encoded.as_bytes()).map_err(|e| {
                RuntimeError::Config(format!("write receipt-signing.key failed: {e}"))
            })?;
            Ok(())
        }
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(err) => Err(RuntimeError::Config(format!(
            "create receipt-signing.key failed: {err}"
        ))),
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = term => {},
    }
}
