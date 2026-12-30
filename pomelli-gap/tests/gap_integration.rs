use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use gap_ngc_sdk::connector::CallScope;
use gap_ngc_sdk::uds::UdsConnectorClient;
use gap_proto::ngc::v1::{DescribeRequest, HealthRequest, QueryRequest, ServingStatus};
use pomelli_gap::{PomelliGapConfig, PomelliGapRuntime, PomelliSafetyProfile};
use serde_json::{Value, json};
use tower::ServiceExt;

static SEQ: AtomicU64 = AtomicU64::new(1);

struct ShortTempDir {
    path: PathBuf,
}

impl ShortTempDir {
    fn new(prefix: &str) -> Self {
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let path = PathBuf::from(format!("/tmp/{prefix}-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create temp dir");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))
                .expect("chmod 0700");
        }
        Self { path }
    }
}

impl Drop for ShortTempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

async fn make_runtime(
    tmp: &ShortTempDir,
    web_dir: Option<PathBuf>,
) -> PomelliGapRuntime {
    let sock = tmp.path.join("p.sock");
    let cfg = PomelliGapConfig {
        listen_addr: std::net::SocketAddr::from(([127, 0, 0, 1], 0)),
        web_dir,
        db_path: tmp.path.join("pomelli.db"),
        state_dir: tmp.path.join("state"),
        project_root: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".."),
        uds_path: Some(sock),
        safety_profile: PomelliSafetyProfile::Standard,
        node_id: "pomelli-gap-test".to_owned(),
        enable_s1_bridge: false,
    };
    PomelliGapRuntime::assemble(cfg)
        .await
        .expect("assemble PomelliGapRuntime")
}

async fn send_json(
    app: &axum::Router,
    uri: &str,
    accept: &str,
    extra_headers: &[(&str, &str)],
    payload: Value,
) -> (StatusCode, String, Option<String>) {
    let body = serde_json::to_vec(&payload).expect("serialize JSON");
    let mut builder = Request::builder()
        .method("POST")
        .uri(uri)
        .header("host", "127.0.0.1")
        .header("content-type", "application/json")
        .header("accept", accept);
    for (k, v) in extra_headers {
        builder = builder.header(*k, *v);
    }
    let req = builder.body(Body::from(body)).expect("build request");
    let resp = app.clone().oneshot(req).await.expect("oneshot request");
    let status = resp.status();
    let sid = resp
        .headers()
        .get("mcp-session-id")
        .and_then(|v| v.to_str().ok())
        .map(ToOwned::to_owned);
    let bytes = axum::body::to_bytes(resp.into_body(), 10 * 1024 * 1024)
        .await
        .expect("read body");
    (status, String::from_utf8_lossy(&bytes).into_owned(), sid)
}

async fn send_get(app: &axum::Router, uri: &str) -> (StatusCode, String, Vec<u8>) {
    let req = Request::builder()
        .method("GET")
        .uri(uri)
        .header("host", "127.0.0.1")
        .body(Body::empty())
        .expect("build GET");
    let resp = app.clone().oneshot(req).await.expect("oneshot GET");
    let status = resp.status();
    let ct = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned();
    let bytes = axum::body::to_bytes(resp.into_body(), 10 * 1024 * 1024)
        .await
        .expect("read GET body");
    (status, ct, bytes.to_vec())
}

async fn gql(app: &axum::Router, query: &str, variables: Value) -> (StatusCode, Value) {
    let (st, raw, _) = send_json(
        app,
        "/graphql",
        "application/json",
        &[],
        json!({
            "query": query,
            "variables": variables,
        }),
    )
    .await;
    let parsed: Value = serde_json::from_str(&raw).unwrap_or_else(|e| {
        panic!("invalid GraphQL JSON (HTTP {st}): {e}\nbody={raw}");
    });
    (st, parsed)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn full_native_gap_v22_integration() {
    let tmp = ShortTempDir::new("pgt");
    let web_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../build");
    let mut rt = make_runtime(&tmp, web_dir.join("index.html").is_file().then_some(web_dir)).await;

    // 1. Zero composition warnings on EmbeddedGateway assembly.
    assert!(
        rt.status.warnings.is_empty(),
        "expected 0 composition warnings, got: {:?}",
        rt.status.warnings
    );
    assert_eq!(rt.status.gap_version, "2.2.0");

    let app = rt.build_router(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../build")
            .is_dir()
            .then_some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../build"))
            .as_deref(),
    );

    // 2. Bootstrap query + 15 seeded providers + runtime metadata.
    let (st, boot) = gql(
        &app,
        r#"{
            bootstrap {
                businessesJson
                providersJson
                routesJson
                bannerDismissed
                gapStatus {
                    gapVersion
                    branchId
                    safetyProfile
                    operationsCount
                    protocols
                }
            }
        }"#,
        json!({}),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert!(boot["errors"].is_null(), "bootstrap errors: {boot}");
    let gs = &boot["data"]["bootstrap"]["gapStatus"];
    assert_eq!(gs["gapVersion"], "2.2.0");
    assert_eq!(gs["branchId"], "pomelli");
    assert!(
        gs["operationsCount"].as_i64().unwrap_or(0) >= 40,
        "expected >= 40 operations, got {gs}"
    );
    let providers: Vec<Value> =
        serde_json::from_str(boot["data"]["bootstrap"]["providersJson"].as_str().unwrap())
            .expect("parse providersJson");
    assert_eq!(providers.len(), 15, "expected 15 seeded providers");

    // 3. Business CRUD + campaign + SEO + compliance + undo + export + REA parity + audit chain.
    let (_, created) = gql(
        &app,
        r#"mutation {
            createBusiness(name: "Test Matcha", crawl: false) {
                ok dataJson undoToken auditHash
            }
        }"#,
        json!({}),
    )
    .await;
    assert!(created["errors"].is_null(), "createBusiness errors: {created}");
    assert_eq!(created["data"]["createBusiness"]["ok"], true);
    let created_payload: Value =
        serde_json::from_str(created["data"]["createBusiness"]["dataJson"].as_str().unwrap())
            .expect("parse created payload");
    let biz_id = created_payload["business"]["id"]
        .as_str()
        .expect("business id")
        .to_owned();

    let (_, biz_list) = gql(&app, r#"{ businesses { id name } }"#, json!({})).await;
    assert!(biz_list["errors"].is_null(), "businesses errors: {biz_list}");
    assert_eq!(biz_list["data"]["businesses"][0]["id"], biz_id);

    let (_, exported) = gql(
        &app,
        r#"query Export($id: String!) { exportBusiness(id: $id) }"#,
        json!({ "id": biz_id }),
    )
    .await;
    assert!(exported["errors"].is_null(), "exportBusiness errors: {exported}");
    assert!(
        exported["data"]["exportBusiness"]
            .as_str()
            .unwrap_or("")
            .contains("Test Matcha"),
        "exportBusiness missing business name: {exported}"
    );

    let (_, cmp_res) = gql(
        &app,
        r#"mutation Gen($bid: String!, $payload: String!) {
            generateCampaign(businessId: $bid, payloadJson: $payload) { ok dataJson undoToken auditHash }
        }"#,
        json!({
            "bid": biz_id,
            "payload": serde_json::to_string(&json!({
                "prompt": "Spring Ceremonial Launch — drive first-time sampler orders",
                "aspectRatio": "9:16",
                "framework": "AIDA"
            })).unwrap()
        }),
    )
    .await;
    assert!(cmp_res["errors"].is_null(), "generateCampaign errors: {cmp_res}");
    assert_eq!(cmp_res["data"]["generateCampaign"]["ok"], true);

    let (_, seo_res) = gql(
        &app,
        r#"mutation Seo($bid: String!, $payload: String!) {
            runSeoAudit(businessId: $bid, payloadJson: $payload) { ok dataJson }
        }"#,
        json!({
            "bid": biz_id,
            "payload": serde_json::to_string(&json!({
                "html": "<html><head><title>Test Matcha</title><meta name=\"description\" content=\"Organic stone-milled Uji matcha for calm focus.\"></head><body><h1>Test Matcha</h1><p>Crafted daily in small batches.</p></body></html>",
                "url": "https://test-matcha.example"
            })).unwrap()
        }),
    )
    .await;
    assert!(seo_res["errors"].is_null(), "runSeoAudit errors: {seo_res}");
    assert_eq!(seo_res["data"]["runSeoAudit"]["ok"], true);

    let (_, comp_res) = gql(
        &app,
        r#"mutation Comp($bid: String!, $payload: String!) {
            runAdCompliance(businessId: $bid, payloadJson: $payload) { ok dataJson }
        }"#,
        json!({
            "bid": biz_id,
            "payload": serde_json::to_string(&json!({
                "scriptOrCopy": "Miracle cure! Guaranteed income overnight! I personally used it.",
                "platforms": ["TikTok Shop", "Meta"],
                "category": "supplements",
                "usesAiVisuals": true,
                "usesAiVoiceOrAvatar": true
            })).unwrap()
        }),
    )
    .await;
    assert!(comp_res["errors"].is_null(), "runAdCompliance errors: {comp_res}");
    let comp_data: Value =
        serde_json::from_str(comp_res["data"]["runAdCompliance"]["dataJson"].as_str().unwrap())
            .expect("parse compliance JSON");
    assert_eq!(comp_data["compliance"]["status"], "BLOCK");

    let (_, parity_res) = gql(
        &app,
        r#"{ reaParity { found itemJson } auditTrail(limit: 10) { seq action hash } transcribeAudio(audioBase64: "!!!invalid!!!", mimeType: "audio/webm") { found itemJson } }"#,
        json!({}),
    )
    .await;
    assert!(parity_res["errors"].is_null(), "reaParity/audit/transcribe errors: {parity_res}");
    assert_eq!(parity_res["data"]["reaParity"]["found"], true);
    assert_eq!(parity_res["data"]["transcribeAudio"]["found"], false);
    assert!(
        !parity_res["data"]["auditTrail"]
            .as_array()
            .unwrap_or(&vec![])
            .is_empty(),
        "expected non-empty auditTrail"
    );
    assert!(rt.audit.verify(), "BLAKE3 audit chain integrity check failed");

    // 4. IRREVERSIBLE purgeBusiness(approved: false) must be rejected.
    let (_, purge_denied) = gql(
        &app,
        r#"mutation Purge($id: String!) { purgeBusiness(id: $id, approved: false) { ok message } }"#,
        json!({ "id": biz_id }),
    )
    .await;
    assert!(
        purge_denied["errors"].is_array() && !purge_denied["errors"].as_array().unwrap().is_empty(),
        "expected IRREVERSIBLE purgeBusiness(approved: false) to be rejected, got: {purge_denied}"
    );

    // 5. Undo compensation works cleanly.
    let (_, undo_res) = gql(
        &app,
        r#"mutation { undoLastAction { ok message auditHash } }"#,
        json!({}),
    )
    .await;
    assert!(undo_res["errors"].is_null(), "undoLastAction errors: {undo_res}");
    assert_eq!(undo_res["data"]["undoLastAction"]["ok"], true);

    // 6. Native Query.gap.decide executes cleanly (even without external S1 bridge, degrades gracefully).
    let (decide_st, decide_res) = gql(
        &app,
        r#"query {
            gap {
                decide(input: {
                    state: { text: "Need a spring matcha launch campaign" },
                    questions: [{
                        key: "lane",
                        kind: CHOICE,
                        instructions: "Pick the best studio lane",
                        criteria: [
                            { key: "campaigns", description: "Generate campaign briefs and ads" },
                            { key: "growth", description: "Run SEO audits and ad compliance" }
                        ]
                    }]
                }) {
                    status
                    router
                    model
                    answers {
                        key
                        kind
                        choice
                        confidence
                    }
                }
            }
        }"#,
        json!({}),
    )
    .await;
    assert_eq!(decide_st, StatusCode::OK, "decide HTTP {decide_st}: {decide_res}");
    assert!(decide_res["errors"].is_null(), "Query.gap.decide errors: {decide_res}");

    // 7. MCP JSON-RPC: initialize, tools/list, tools/call (gap_search).
    let (st, body, mcp_sid) = send_json(
        &app,
        "/mcp",
        "application/json, text/event-stream",
        &[],
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": { "name": "pomelli-gap-test", "version": "0.2.0" }
            }
        }),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "mcp init HTTP {st}: {body}");
    let sid_hdr: Vec<(&str, &str)> = mcp_sid
        .as_deref()
        .map(|s| vec![("mcp-session-id", s)])
        .unwrap_or_default();
    let (st, tools_body, _) = send_json(
        &app,
        "/mcp",
        "application/json, text/event-stream",
        &sid_hdr,
        json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} }),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "mcp tools/list HTTP {st}: {tools_body}");
    for expected in ["gap_search", "gap_describe", "gap_query", "gap_mutate"] {
        assert!(
            tools_body.contains(expected),
            "missing MCP tool `{expected}` in {tools_body}"
        );
    }
    let (st, search_body, _) = send_json(
        &app,
        "/mcp",
        "application/json, text/event-stream",
        &sid_hdr,
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "gap_search",
                "arguments": { "query": "campaign" }
            }
        }),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "mcp gap_search HTTP {st}: {search_body}");
    assert!(
        search_body.contains("generateCampaign") || search_body.contains("campaigns"),
        "gap_search did not return campaign ops: {search_body}"
    );

    // 8. A2A AgentCard + SendMessage (both text and gapql metadata).
    let (st, _ct, card_bytes) = send_get(&app, "/.well-known/agent-card.json").await;
    assert_eq!(st, StatusCode::OK);
    let card: Value = serde_json::from_slice(&card_bytes).expect("parse AgentCard");
    assert!(card["name"].as_str().is_some_and(|n| !n.is_empty()));
    assert!(
        card["skills"].as_array().is_some_and(|s| !s.is_empty()),
        "expected non-empty A2A skills: {card}"
    );

    let (st, a2a_body, _) = send_json(
        &app,
        "/a2a",
        "application/json",
        &[("a2a-version", "1.0")],
        json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "SendMessage",
            "params": {
                "message": {
                    "messageId": "m-test-1",
                    "role": "ROLE_USER",
                    "parts": [{ "text": "Help me review SEO score for Test Matcha" }]
                }
            }
        }),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "a2a HTTP {st}: {a2a_body}");
    assert!(
        a2a_body.contains("TASK_STATE_COMPLETED"),
        "unexpected A2A reply: {a2a_body}"
    );

    // 9. AG-UI v1.0 capabilities + SSE stream.
    let (st, _ct, agui_cap_bytes) = send_get(&app, "/ag-ui/capabilities").await;
    assert_eq!(st, StatusCode::OK);
    let agui_cap: Value = serde_json::from_slice(&agui_cap_bytes).expect("ag-ui caps JSON");
    assert_eq!(agui_cap["protocol"], "ag-ui");

    let (st, sse_body, _) = send_json(
        &app,
        "/ag-ui",
        "text/event-stream",
        &[],
        json!({
            "threadId": "th-pomelli-test",
            "runId": "run-1",
            "messages": [{ "id": "u1", "role": "user", "content": "list businesses" }],
            "forwardedProps": {
                "gapql": {
                    "query": "{ businesses { id name } }",
                    "extensions": { "gap": { "features": ["executionReceipt"] } }
                }
            }
        }),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "ag-ui POST HTTP {st}: {sse_body}");
    assert!(sse_body.contains("RUN_STARTED"), "missing RUN_STARTED: {sse_body}");
    assert!(
        sse_body.contains("TEXT_MESSAGE_CONTENT") || sse_body.contains("Test Matcha"),
        "missing streamed content: {sse_body}"
    );
    assert!(sse_body.contains("RUN_FINISHED"), "missing RUN_FINISHED: {sse_body}");

    // 10. Native UDS peer socket (0600 perms + Health + Describe + Query).
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let sock_path = tmp.path.join("p.sock");
        let meta = std::fs::metadata(&sock_path).expect("stat UDS socket");
        assert_eq!(
            meta.permissions().mode() & 0o777,
            0o600,
            "UDS socket must be 0600"
        );
        let scope = CallScope::for_test(
            tokio::time::Instant::now() + std::time::Duration::from_secs(5),
        );
        let uds = UdsConnectorClient::connect(&sock_path)
            .await
            .expect("connect UDS peer");
        let health = uds
            .health(HealthRequest::default(), &scope)
            .await
            .expect("UDS health");
        assert_eq!(health.status, ServingStatus::Serving as i32);
        let desc = uds
            .describe(DescribeRequest::default(), &scope)
            .await
            .expect("UDS describe");
        assert!(desc.description.is_some());
        let mut args = prost_types::Struct::default();
        args.fields.insert(
            "id".to_owned(),
            prost_types::Value {
                kind: Some(prost_types::value::Kind::StringValue(biz_id.clone())),
            },
        );
        let _q = uds
            .query(
                QueryRequest {
                    operation: "business".to_owned(),
                    arguments: Some(args),
                    ..QueryRequest::default()
                },
                &scope,
            )
            .await
            .expect("UDS query business");
    }

    // 11. Static SPA fallback + studio image asset.
    let (st, ct, index_bytes) = send_get(&app, "/").await;
    assert_eq!(st, StatusCode::OK);
    assert!(ct.contains("text/html"), "root content-type: {ct}");
    let index_html = String::from_utf8_lossy(&index_bytes).to_ascii_lowercase();
    assert!(index_html.contains("<!doctype html"), "missing doctype on /");

    let (st, ct, _cmp_bytes) = send_get(&app, "/campaigns").await;
    assert_eq!(st, StatusCode::OK);
    assert!(ct.contains("text/html"), "/campaigns fallback content-type: {ct}");

    let (st, _ct, img_bytes) = send_get(&app, "/images/editorial/matcha-pour.png").await;
    assert_eq!(st, StatusCode::OK);
    assert!(!img_bytes.is_empty(), "matcha-pour.png empty");

    rt.shutdown_uds().await;
}
