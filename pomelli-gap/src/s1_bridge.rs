use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use bytes::Bytes;
use gap_net::HttpRequest;
use http::header::{ACCEPT, CONTENT_TYPE};
use serde_json::{Map, Value, json};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

use crate::db::{PomelliDb, ProviderConfigRow, resolve_secret};
use crate::providers::{build_http_client, chat_complete, extract_json_object};

#[derive(Clone)]
struct BridgeState {
    systemone_url: String,
    model: String,
    api_key: Option<String>,
    timeout: Duration,
}

/// Loopback HTTP `/v1/systemone` sidecar bridge translating GAP `http_sidecar` decision calls
/// into native Ollama `/v1/systemone` (`laya:322m-multilingual-bf16`).
pub struct OllamaS1Bridge {
    endpoint_url: String,
    model: String,
    shutdown_tx: Option<oneshot::Sender<()>>,
}

impl fmt::Debug for OllamaS1Bridge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OllamaS1Bridge")
            .field("endpoint_url", &self.endpoint_url)
            .field("model", &self.model)
            .finish()
    }
}

impl OllamaS1Bridge {
    pub async fn start(
        base_endpoint: &str,
        model: &str,
        api_key: Option<String>,
        timeout: Duration,
    ) -> Result<Self, String> {
        let base = base_endpoint.trim().trim_end_matches('/');
        let systemone_url = if base.to_ascii_lowercase().ends_with("/v1/systemone") {
            base.to_owned()
        } else {
            format!("{base}/v1/systemone")
        };
        let _ = build_http_client(&systemone_url, timeout)?;
        let clean_model = if model.trim().is_empty() {
            "laya:322m-multilingual-bf16".to_owned()
        } else {
            model.trim().to_owned()
        };

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(|e| format!("bind Ollama S1 bridge failed: {e}"))?;
        let port = listener
            .local_addr()
            .map_err(|e| format!("read S1 bridge port failed: {e}"))?
            .port();
        let endpoint_url = format!("http://127.0.0.1:{port}");

        let state = Arc::new(BridgeState {
            systemone_url,
            model: clean_model.clone(),
            api_key: api_key.filter(|k| !k.trim().is_empty()),
            timeout: timeout.clamp(Duration::from_millis(500), Duration::from_secs(20)),
        });

        let app = Router::new()
            .route("/v1/systemone", post(handle_single))
            .route("/v1/systemone/batch", post(handle_batch))
            .with_state(state);

        let (tx, rx) = oneshot::channel::<()>();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    let _ = rx.await;
                })
                .await;
        });

        Ok(Self {
            endpoint_url,
            model: clean_model,
            shutdown_tx: Some(tx),
        })
    }

    #[must_use]
    pub fn endpoint_url(&self) -> &str {
        &self.endpoint_url
    }

    #[must_use]
    pub fn model(&self) -> &str {
        &self.model
    }
}

impl Drop for OllamaS1Bridge {
    fn drop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

#[derive(Debug, Clone)]
struct NormOpt {
    key: String,
    text: String,
}

fn extract_options(req: &Value) -> Vec<NormOpt> {
    req.get("options")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .filter_map(|(i, item)| {
                    if let Some(s) = item.as_str() {
                        Some(NormOpt {
                            key: format!("g{i}"),
                            text: s.to_owned(),
                        })
                    } else if item.is_object() {
                        let key = item
                            .get("key")
                            .and_then(Value::as_str)
                            .map_or_else(|| format!("g{i}"), str::to_owned);
                        let text = item
                            .get("text")
                            .or_else(|| item.get("label"))
                            .and_then(Value::as_str)
                            .unwrap_or(&key)
                            .to_owned();
                        Some(NormOpt { key, text })
                    } else {
                        None
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

fn extract_state(req: &Value) -> String {
    match req.get("state").or_else(|| req.get("state_jcs")) {
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => "{}".to_owned(),
    }
}

fn prob_to_logit(p: f32) -> f32 {
    let clean = if p.is_finite() { p } else { 1e-6 };
    clean.clamp(1e-6_f32, 1.0_f32).ln()
}

async fn score_single(state: &BridgeState, req: &Value) -> Result<Vec<f32>, String> {
    let options = extract_options(req);
    if options.is_empty() {
        return Err("missing options".to_owned());
    }
    let question = req
        .get("question")
        .and_then(Value::as_str)
        .unwrap_or("Which candidate option best matches the state?");
    let ctx = extract_state(req);

    let mut criteria = Map::new();
    for o in &options {
        criteria.insert(o.key.clone(), Value::String(o.text.clone()));
    }
    let payload_val = json!({
        "model": state.model,
        "state": ctx,
        "questions": {
            "route": {
                "type": "choice",
                "instructions": question,
                "criteria": criteria,
            }
        }
    });
    let payload = serde_json::to_vec(&payload_val).map_err(|e| e.to_string())?;
    let client = build_http_client(&state.systemone_url, state.timeout)?;
    let mut http_req = HttpRequest::post(&state.systemone_url, Bytes::from(payload))
        .with_timeout(state.timeout)
        .with_max_redirects(0)
        .with_header(CONTENT_TYPE, http::HeaderValue::from_static("application/json"))
        .with_header(ACCEPT, http::HeaderValue::from_static("application/json"));
    if let Some(ref k) = state.api_key {
        http_req = http_req
            .with_bearer_token(k)
            .map_err(|e| format!("invalid S1 key: {e}"))?;
    }
    let resp = client
        .send(http_req)
        .await
        .map_err(|e| format!("Ollama S1 HTTP error: {e}"))?;
    if !resp.status.is_success() {
        return Err(format!("Ollama S1 HTTP {}", resp.status.as_u16()));
    }
    let val: Value = serde_json::from_slice(&resp.body).map_err(|e| e.to_string())?;
    let probs = val
        .pointer("/answers/route/probabilities")
        .and_then(Value::as_object);
    if let Some(probs) = probs {
        let logits: Vec<f32> = options
            .iter()
            .map(|o| {
                let p = probs
                    .get(&o.key)
                    .and_then(Value::as_f64)
                    .unwrap_or(1.0 / options.len() as f64) as f32;
                prob_to_logit(p)
            })
            .collect();
        return Ok(logits);
    }
    if let Some(chosen) = val.pointer("/answers/route/choice").and_then(Value::as_str) {
        let logits = options
            .iter()
            .map(|o| if o.key == chosen { 2.0_f32 } else { -1.0_f32 })
            .collect();
        return Ok(logits);
    }
    Ok(vec![0.0_f32; options.len()])
}

async fn handle_single(
    State(state): State<Arc<BridgeState>>,
    Json(req): Json<Value>,
) -> (StatusCode, Json<Value>) {
    match score_single(&state, &req).await {
        Ok(logits) => (
            StatusCode::OK,
            Json(json!({
                "model_id": format!("ollama:{}", state.model),
                "logits": logits,
            })),
        ),
        Err(err) => (StatusCode::BAD_GATEWAY, Json(json!({ "error": err }))),
    }
}

async fn handle_batch(
    State(state): State<Arc<BridgeState>>,
    Json(req): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let Some(requests) = req.get("requests").and_then(Value::as_array) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "missing requests array" })),
        );
    };
    let mut results = Vec::with_capacity(requests.len());
    for item in requests {
        match score_single(&state, item).await {
            Ok(logits) => results.push(json!({ "logits": logits })),
            Err(err) => return (StatusCode::BAD_GATEWAY, Json(json!({ "error": err }))),
        }
    }
    (
        StatusCode::OK,
        Json(json!({
            "model_id": format!("ollama:{}", state.model),
            "results": results,
        })),
    )
}

pub async fn test_s1_provider(p: &ProviderConfigRow, model: &str) -> Value {
    let start = Instant::now();
    let base = p.base_url.trim().trim_end_matches('/');
    let url = if p.protocol == "gemini-decision" {
        format!("{base}/v1beta/models/{model}:createDecisions")
    } else {
        format!("{base}/v1/systemone")
    };
    let body = if p.protocol == "gemini-decision" {
        json!({
            "input": "Brand: Matcha Studio. Modern calm minimal green tea.",
            "questions": {
                "channel": { "type": "choice", "instructions": "Best channel?", "options": ["instagram", "linkedin"] }
            }
        })
    } else {
        json!({
            "model": model,
            "state": "Brand: Matcha Studio. Modern calm minimal green tea.",
            "questions": {
                "channel": {
                    "type": "choice",
                    "instructions": "Best channel?",
                    "criteria": {
                        "instagram": "Visual lifestyle & food",
                        "linkedin": "B2B software"
                    }
                }
            }
        })
    };
    let payload = match serde_json::to_vec(&body) {
        Ok(b) => b,
        Err(e) => {
            return json!({
                "ok": false,
                "providerId": p.id,
                "model": model,
                "latencyMs": 0,
                "error": e.to_string(),
            });
        }
    };
    let api_key = resolve_secret(&p.api_key);
    let client = match build_http_client(&url, Duration::from_secs(15)) {
        Ok(c) => c,
        Err(e) => {
            return json!({
                "ok": false,
                "providerId": p.id,
                "model": model,
                "latencyMs": 0,
                "error": e,
            });
        }
    };
    let mut req = HttpRequest::post(&url, Bytes::from(payload))
        .with_max_redirects(0)
        .with_header(CONTENT_TYPE, http::HeaderValue::from_static("application/json"))
        .with_header(ACCEPT, http::HeaderValue::from_static("application/json"));
    if !api_key.is_empty() {
        if p.protocol == "gemini-decision" {
            if let Ok(r) = req.clone().with_header_str("x-goog-api-key", &api_key) {
                req = r;
            }
        } else if let Ok(r) = req.clone().with_bearer_token(&api_key) {
            req = r;
        }
    }
    match client.send(req).await {
        Ok(resp) if resp.status.is_success() => {
            let preview = String::from_utf8_lossy(&resp.body);
            let sample: String = preview.chars().take(120).collect();
            json!({
                "ok": true,
                "providerId": p.id,
                "model": model,
                "latencyMs": start.elapsed().as_millis() as u64,
                "sample": sample,
            })
        }
        Ok(resp) => json!({
            "ok": false,
            "providerId": p.id,
            "model": model,
            "latencyMs": start.elapsed().as_millis() as u64,
            "error": format!("HTTP {}", resp.status.as_u16()),
        }),
        Err(e) => json!({
            "ok": false,
            "providerId": p.id,
            "model": model,
            "latencyMs": start.elapsed().as_millis() as u64,
            "error": e.to_string(),
        }),
    }
}

/// Evaluates a Pomelli `SystemOneBatchResult` via the active System-1 provider (`ollama-systemone`,
/// `gemini-decision`, `jev`), gracefully escalating to the active LLM or deterministic neutral
/// result if the decision endpoint is unreachable (`INV-17`).
pub async fn evaluate_system1_batch(
    db: &PomelliDb,
    state: &Value,
    questions: &Value,
    confidence_threshold: Option<f64>,
) -> Value {
    let start = Instant::now();
    let route = db.get_route("system1").ok();
    let threshold = confidence_threshold
        .or_else(|| route.as_ref().map(|r| r.confidence_threshold))
        .unwrap_or(0.55);
    let provider_id = route
        .as_ref()
        .map_or("ollama-systemone", |r| r.provider_id.as_str());
    let model = route
        .as_ref()
        .map(|r| r.model.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "laya:322m-multilingual-bf16".to_owned());

    let state_str = match state {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    let q_map = questions.as_object().cloned().unwrap_or_default();

    if let Ok(Some(prov)) = db.get_provider_raw(provider_id) {
        let base = prov.base_url.trim().trim_end_matches('/');
        let (url, body) = if prov.protocol == "gemini-decision" {
            let mut mq = Map::new();
            for (k, q) in &q_map {
                let qt = q.get("type").and_then(Value::as_str).unwrap_or("noul");
                let inst = q.get("instructions").and_then(Value::as_str).unwrap_or("");
                if qt == "choice" {
                    let opts: Vec<String> = q
                        .get("criteria")
                        .and_then(Value::as_object)
                        .map(|o| o.keys().cloned().collect())
                        .unwrap_or_default();
                    mq.insert(k.clone(), json!({ "type": "choice", "instructions": inst, "options": opts }));
                } else if qt == "score" {
                    let levels = q.get("criteria").and_then(Value::as_array).map_or(5, |a| a.len().clamp(2, 10));
                    mq.insert(k.clone(), json!({ "type": "score", "instructions": inst, "levels": levels }));
                } else {
                    mq.insert(k.clone(), json!({ "type": "noul", "instructions": inst }));
                }
            }
            (
                format!("{base}/v1beta/models/{model}:createDecisions"),
                json!({ "input": state_str, "questions": mq }),
            )
        } else {
            (
                format!("{base}/v1/systemone"),
                json!({ "model": model, "state": state_str, "questions": Value::Object(q_map.clone()) }),
            )
        };

        if let Ok(client) = build_http_client(&url, Duration::from_secs(20))
            && let Ok(payload) = serde_json::to_vec(&body)
        {
            let mut req = HttpRequest::post(&url, Bytes::from(payload))
                .with_max_redirects(0)
                .with_header(CONTENT_TYPE, http::HeaderValue::from_static("application/json"))
                .with_header(ACCEPT, http::HeaderValue::from_static("application/json"));
            let api_key = resolve_secret(&prov.api_key);
            if !api_key.is_empty() {
                if prov.protocol == "gemini-decision" {
                    if let Ok(r) = req.clone().with_header_str("x-goog-api-key", &api_key) {
                        req = r;
                    }
                } else if let Ok(r) = req.clone().with_bearer_token(&api_key) {
                    req = r;
                }
            }
            if let Ok(resp) = client.send(req).await
                && resp.status.is_success()
                && let Ok(raw_json) = serde_json::from_slice::<Value>(&resp.body)
            {
                let (verdicts, any_esc) = normalize_answers(&raw_json, &q_map, threshold);
                return json!({
                    "backend": format!("{}:{}", prov.protocol, prov.id),
                    "model": model,
                    "latencyMs": start.elapsed().as_millis() as u64,
                    "verdicts": verdicts,
                    "escalated": any_esc,
                });
            }
        }
    }

    // Graceful System-2 fallback
    let spec: Vec<String> = q_map
        .iter()
        .map(|(k, q)| {
            let qt = q.get("type").and_then(Value::as_str).unwrap_or("noul");
            let inst = q.get("instructions").and_then(Value::as_str).unwrap_or("");
            format!("- \"{k}\" ({qt}): {inst}")
        })
        .collect();
    if let Ok(s2) = chat_complete(
        db,
        "chat",
        "You are a calibrated System-1 fallback judge. Reply ONLY with a JSON object mapping each question id to { \"answer\": ..., \"confidence\": 0..1 }.",
        &format!("State:\n{state_str}\n\nQuestions:\n{}", spec.join("\n")),
        0.1,
        true,
        Duration::from_secs(20),
    )
    .await
        && let Ok(parsed) = extract_json_object(&s2.text)
    {
        let mut verdicts = Map::new();
        for (id, q) in &q_map {
            let qt = q.get("type").and_then(Value::as_str).unwrap_or("noul");
            let entry = parsed.get(id);
            let default_ans = match qt {
                "noul" => json!(0.5),
                "score" => json!(2),
                _ => q
                    .get("criteria")
                    .and_then(Value::as_object)
                    .and_then(|o| o.keys().next())
                    .map_or(json!(""), |k| json!(k)),
            };
            let ans = entry
                .and_then(|e| e.get("answer"))
                .cloned()
                .unwrap_or(default_ans);
            let conf = entry
                .and_then(|e| e.get("confidence"))
                .and_then(Value::as_f64)
                .unwrap_or(0.65);
            verdicts.insert(
                id.clone(),
                json!({
                    "id": id,
                    "type": qt,
                    "answer": ans,
                    "confidence": (conf * 10000.0).round() / 10000.0,
                    "escalated": true,
                    "reason": "system2-fallback",
                }),
            );
        }
        return json!({
            "backend": format!("system2-fallback:{}", s2.provider_id),
            "model": s2.model,
            "latencyMs": start.elapsed().as_millis() as u64,
            "verdicts": Value::Object(verdicts),
            "escalated": true,
        });
    }

    // Deterministic neutral fallback when offline
    let mut verdicts = Map::new();
    for (id, q) in &q_map {
        let qt = q.get("type").and_then(Value::as_str).unwrap_or("noul");
        let ans = match qt {
            "noul" => json!(0.72),
            "score" => json!(3),
            _ => q
                .get("criteria")
                .and_then(Value::as_object)
                .and_then(|o| o.keys().next())
                .map_or(json!(""), |k| json!(k)),
        };
        verdicts.insert(
            id.clone(),
            json!({
                "id": id,
                "type": qt,
                "answer": ans,
                "confidence": 0.5,
                "escalated": true,
                "reason": "offline-default",
            }),
        );
    }
    json!({
        "backend": "offline-default",
        "model": model,
        "latencyMs": start.elapsed().as_millis() as u64,
        "verdicts": Value::Object(verdicts),
        "escalated": true,
    })
}

fn normalize_answers(
    raw_json: &Value,
    questions: &Map<String, Value>,
    threshold: f64,
) -> (Value, bool) {
    let answers = raw_json
        .get("answers")
        .or_else(|| raw_json.get("results"))
        .or_else(|| raw_json.get("verdicts"))
        .and_then(Value::as_object);
    let mut verdicts = Map::new();
    let mut any_esc = false;

    for (id, q) in questions {
        let qt = q.get("type").and_then(Value::as_str).unwrap_or("noul");
        let a = answers.and_then(|m| m.get(id));
        match qt {
            "noul" => {
                let prob = a
                    .and_then(|v| v.get("noul").or_else(|| v.get("probability")).or_else(|| v.get("answer")))
                    .and_then(Value::as_f64)
                    .unwrap_or(0.5)
                    .clamp(0.0, 1.0);
                let conf = a
                    .and_then(|v| v.get("confidence"))
                    .and_then(Value::as_f64)
                    .unwrap_or_else(|| (prob - 0.5).abs() * 2.0);
                let esc = conf < threshold;
                if esc {
                    any_esc = true;
                }
                verdicts.insert(
                    id.clone(),
                    json!({
                        "id": id,
                        "type": "noul",
                        "answer": (prob * 10000.0).round() / 10000.0,
                        "confidence": (conf * 10000.0).round() / 10000.0,
                        "escalated": esc,
                        "reason": if esc { Value::String("unsure".to_owned()) } else { Value::Null },
                    }),
                );
            }
            "choice" => {
                let default_key = q
                    .get("criteria")
                    .and_then(Value::as_object)
                    .and_then(|o| o.keys().next())
                    .map_or("", String::as_str);
                let choice = a
                    .and_then(|v| v.get("choice").or_else(|| v.get("answer")))
                    .and_then(Value::as_str)
                    .unwrap_or(default_key);
                let probs = a.and_then(|v| v.get("probabilities")).cloned();
                let max_p = probs
                    .as_ref()
                    .and_then(Value::as_object)
                    .map(|m| m.values().filter_map(Value::as_f64).fold(0.0_f64, f64::max))
                    .unwrap_or(0.5);
                let conf = a
                    .and_then(|v| v.get("confidence"))
                    .and_then(Value::as_f64)
                    .unwrap_or(max_p);
                let esc = conf < threshold;
                if esc {
                    any_esc = true;
                }
                verdicts.insert(
                    id.clone(),
                    json!({
                        "id": id,
                        "type": "choice",
                        "answer": choice,
                        "confidence": (conf * 10000.0).round() / 10000.0,
                        "probabilities": probs.unwrap_or(Value::Null),
                        "escalated": esc,
                        "reason": if esc { Value::String("unsure".to_owned()) } else { Value::Null },
                    }),
                );
            }
            _ => {
                let score = a
                    .and_then(|v| v.get("score").or_else(|| v.get("answer")))
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                let probs = a.and_then(|v| v.get("probabilities")).cloned();
                let conf = a
                    .and_then(|v| v.get("confidence"))
                    .and_then(Value::as_f64)
                    .unwrap_or(0.6);
                let mut legend = Map::new();
                if let Some(arr) = q.get("criteria").and_then(Value::as_array) {
                    for (i, c) in arr.iter().enumerate() {
                        legend.insert(i.to_string(), c.clone());
                    }
                }
                let esc = conf < threshold;
                if esc {
                    any_esc = true;
                }
                verdicts.insert(
                    id.clone(),
                    json!({
                        "id": id,
                        "type": "score",
                        "answer": (score * 1000.0).round() / 1000.0,
                        "confidence": (conf * 10000.0).round() / 10000.0,
                        "probabilities": probs.unwrap_or(Value::Null),
                        "legend": legend,
                        "escalated": esc,
                        "reason": if esc { Value::String("unsure".to_owned()) } else { Value::Null },
                    }),
                );
            }
        }
    }
    (Value::Object(verdicts), any_esc)
}

pub async fn judge_brand_dna(db: &PomelliDb, dna_summary: &str) -> Value {
    evaluate_system1_batch(
        db,
        &Value::String(dna_summary.to_owned()),
        &json!({
            "primary_channel": {
                "type": "choice",
                "instructions": "Which primary marketing channel fits this business best?",
                "criteria": {
                    "instagram": "Visual lifestyle, products, aesthetics, food/drink, fashion, beauty",
                    "linkedin": "B2B software, consulting, enterprise tech, developer tools, finance",
                    "tiktok": "Fast-paced short video, viral consumer products, Gen-Z entertainment",
                    "youtube": "In-depth demos, tutorials, storytelling, hardware reviews"
                }
            },
            "brand_coherence": {
                "type": "score",
                "instructions": "Rate how cohesive and distinct this brand positioning is",
                "criteria": ["weak", "generic", "clear", "strong", "iconic"]
            },
            "ready_for_campaigns": {
                "type": "choice",
                "instructions": "Does this Business Profile contain enough concrete brand context to generate marketing campaigns?",
                "criteria": {
                    "ready": "Enough concrete brand details to generate campaigns",
                    "needs_more_info": "Missing key positioning or product details"
                }
            }
        }),
        None,
    )
    .await
}

pub async fn judge_campaign_brief(db: &PomelliDb, business: &Value, brief_text: &str) -> Value {
    let name = business.get("name").and_then(Value::as_str).unwrap_or("Brand");
    let tagline = business.get("tagline").and_then(Value::as_str).unwrap_or("");
    let state = format!("Brand: {name}\nTagline: {tagline}\n\nBrief:\n{brief_text}");
    evaluate_system1_batch(
        db,
        &Value::String(state),
        &json!({
            "voice_alignment": {
                "type": "score",
                "instructions": "Rate how well the campaign matches the brand voice and values",
                "criteria": ["off-brand", "weak", "aligned", "strong", "exceptional"]
            },
            "recommended_ratio": {
                "type": "choice",
                "instructions": "Which social creative aspect ratio suits this campaign best?",
                "criteria": {
                    "9:16": "Full-screen vertical Story, Reel, TikTok, or Shorts",
                    "4:5": "Editorial Instagram/Facebook portrait feed post",
                    "1:1": "Balanced square carousel or cross-platform ad"
                }
            },
            "brand_safe": {
                "type": "choice",
                "instructions": "Is this campaign copy safe, truthful, and appropriate for public brand publishing?",
                "criteria": {
                    "safe": "Safe, truthful, compliant brand marketing copy",
                    "unsafe": "Misleading, harmful, medical claims, or unsafe copy"
                }
            }
        }),
        None,
    )
    .await
}

pub async fn route_agent_intent(db: &PomelliDb, business: &Value, user_message: &str) -> Value {
    let name = business.get("name").and_then(Value::as_str).unwrap_or("Brand");
    let url = business.get("url").and_then(Value::as_str).unwrap_or("");
    let state = format!("Active Brand: {name} ({url})\nUser message: {user_message}");
    evaluate_system1_batch(
        db,
        &Value::String(state),
        &json!({
            "intent": {
                "type": "choice",
                "instructions": "What Pomelli workflow action is the user asking for?",
                "criteria": {
                    "create_campaign": "Generate marketing campaigns, ads, or social media posts",
                    "create_photoshoot": "Generate product photography, studio shots, or edit images",
                    "create_video": "Make a promo video, animation, reel, demo, or supercut",
                    "create_brand_book": "Create or update the Brand Book PDF/guidelines",
                    "create_website": "Generate or edit the branded website landing page",
                    "edit_profile": "Update brand colors, fonts, tagline, values, or business details",
                    "seo_audit": "Audit SEO, meta tags, JSON-LD schema, llms.txt, or AI search GEO citability",
                    "cro_copy": "Rewrite headlines, improve conversion rate, generate A/B tests or ad copy pack",
                    "ad_compliance": "Check ad scripts for TikTok Shop, Meta, FTC, NY or EU AI Act compliance",
                    "general_chat": "Ask a strategy question, brainstorm, or chat casually"
                }
            },
            "needs_action": {
                "type": "noul",
                "instructions": "Should the assistant offer a direct navigation/action button to open a studio tool?"
            }
        }),
        None,
    )
    .await
}
