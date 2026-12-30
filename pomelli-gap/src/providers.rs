use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::Bytes;
use gap_net::{HttpClient, HttpRequest, PqcTlsMode, TlsClientConfig, default_alpn_protocols};
use gap_sec::egress::{EgressPolicy, Scheme, parse_target_url};
use http::header::{ACCEPT, CONTENT_TYPE};
use rustls::RootCertStore;
use serde_json::{Value, json};

use crate::db::{PomelliDb, ProviderConfigRow, resolve_secret};

#[derive(Debug, Clone)]
pub struct LlmCompletion {
    pub text: String,
    pub thinking: String,
    pub provider_id: String,
    pub model: String,
    pub latency_ms: u64,
}

fn is_rfc1918_or_ula(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, _, _] = v4.octets();
            a == 10 || (a == 172 && (16..=31).contains(&b)) || (a == 192 && b == 168)
        }
        IpAddr::V6(v6) => (v6.segments()[0] & 0xfe00) == 0xfc00,
    }
}

/// Builds an `EgressGuard`-pinned [`HttpClient`] for configured local/LAN/cloud AI providers.
pub fn build_http_client(target_url: &str, timeout: Duration) -> Result<HttpClient, String> {
    let parsed =
        parse_target_url(target_url).map_err(|e| format!("URL egress validation failed: {e}"))?;

    let mut extra_rules = Vec::new();
    if let Some(ip) = parsed.literal_ip
        && is_rfc1918_or_ula(ip)
    {
        let cidr = match ip {
            IpAddr::V4(v4) => format!("{v4}/32"),
            IpAddr::V6(v6) => format!("{v6}/128"),
        };
        extra_rules.push(cidr);
    }

    let allow_insecure = parsed.scheme == Scheme::Http;
    let policy = EgressPolicy::for_branch(target_url, allow_insecure, extra_rules)
        .map_err(|e| format!("egress policy build failed: {e}"))?;

    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let tls = TlsClientConfig::from_root_store_with_pqc(
        Arc::new(roots),
        None,
        default_alpn_protocols(),
        None,
        PqcTlsMode::HybridPreferred,
    )
    .map_err(|e| format!("TLS root store init failed: {e}"))?;

    Ok(HttpClient::new(policy)
        .with_tls(tls)
        .with_timeout(timeout)
        .with_max_redirects(0))
}

/// Builds a strict public-only [`HttpClient`] that refuses loopback/private/link-local hosts (SSRF protection).
pub fn build_public_crawler_client(timeout: Duration) -> Result<HttpClient, String> {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let tls = TlsClientConfig::from_root_store_with_pqc(
        Arc::new(roots),
        None,
        default_alpn_protocols(),
        None,
        PqcTlsMode::HybridPreferred,
    )
    .map_err(|e| format!("TLS root store init failed: {e}"))?;

    Ok(HttpClient::new(EgressPolicy::default())
        .with_tls(tls)
        .with_timeout(timeout)
        .with_max_redirects(3))
}

pub fn strip_thinking_blocks(raw: &str) -> (String, String) {
    let mut thinking = String::new();
    let mut out = String::new();
    let mut rest = raw;
    while let Some(start) = rest.to_ascii_lowercase().find("<think>") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 7..];
        if let Some(end) = after.to_ascii_lowercase().find("</think>") {
            if !thinking.is_empty() {
                thinking.push('\n');
            }
            thinking.push_str(after[..end].trim());
            rest = &after[end + 8..];
        } else {
            thinking.push_str(after.trim());
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    (out.trim().to_owned(), thinking)
}

pub fn extract_json_object(raw: &str) -> Result<Value, String> {
    let (cleaned, _) = strip_thinking_blocks(raw);
    if let Ok(v) = serde_json::from_str::<Value>(&cleaned) {
        return Ok(v);
    }
    // Check fenced code block
    if let Some(fence_start) = cleaned.find("```") {
        let after = &cleaned[fence_start + 3..];
        let body = if let Some(nl) = after.find('\n') {
            &after[nl + 1..]
        } else {
            after
        };
        if let Some(fence_end) = body.find("```") {
            let candidate = body[..fence_end].trim();
            if let Ok(v) = serde_json::from_str::<Value>(candidate) {
                return Ok(v);
            }
        }
    }
    // Balanced brace/bracket extraction
    let obj_idx = cleaned.find('{');
    let arr_idx = cleaned.find('[');
    let (start, open_c, close_c) = match (obj_idx, arr_idx) {
        (Some(o), Some(a)) if o < a => (o, '{', '}'),
        (Some(o), None) => (o, '{', '}'),
        (_, Some(a)) => (a, '[', ']'),
        (None, None) => return Err("no JSON object found in model output".to_owned()),
    };
    let mut depth = 0_usize;
    let mut in_str = false;
    let mut esc = false;
    for (offset, ch) in cleaned[start..].char_indices() {
        if in_str {
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
        } else if ch == '"' {
            in_str = true;
        } else if ch == open_c {
            depth += 1;
        } else if ch == close_c {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                let slice = &cleaned[start..start + offset + ch.len_utf8()];
                return serde_json::from_str::<Value>(slice)
                    .map_err(|e| format!("JSON parse failed: {e}"));
            }
        }
    }
    serde_json::from_str::<Value>(&cleaned[start..])
        .map_err(|e| format!("JSON parse failed: {e}"))
}

fn chat_endpoint_for(p: &ProviderConfigRow, model: &str) -> String {
    let base = p.base_url.trim().trim_end_matches('/');
    let lower = base.to_ascii_lowercase();
    match p.protocol.as_str() {
        "ollama" => {
            if lower.ends_with("/api/chat") {
                base.to_owned()
            } else if lower.ends_with("/api") {
                format!("{base}/chat")
            } else {
                format!("{base}/api/chat")
            }
        }
        "anthropic" => {
            if lower.ends_with("/messages") {
                base.to_owned()
            } else if lower.ends_with("/v1") {
                format!("{base}/messages")
            } else {
                format!("{base}/v1/messages")
            }
        }
        "google" => {
            let clean = model.strip_prefix("models/").unwrap_or(model);
            if lower.ends_with(":generatecontent") {
                base.to_owned()
            } else if lower.ends_with("/v1beta") || lower.ends_with("/v1") {
                format!("{base}/models/{clean}:generateContent")
            } else {
                format!("{base}/v1beta/models/{clean}:generateContent")
            }
        }
        _ => {
            if lower.ends_with("/chat/completions") {
                base.to_owned()
            } else if lower.ends_with("/v1")
                || lower.ends_with("/v2")
                || lower.ends_with("/v1beta")
                || lower.ends_with("/v4")
                || lower.ends_with("/openai")
            {
                format!("{base}/chat/completions")
            } else {
                format!("{base}/v1/chat/completions")
            }
        }
    }
}

pub async fn chat_complete_with_provider(
    p: &ProviderConfigRow,
    model: &str,
    messages: &[Value],
    temperature: f64,
    max_tokens: Option<u32>,
    json_mode: bool,
    timeout: Duration,
) -> Result<LlmCompletion, String> {
    let start = Instant::now();
    let url = chat_endpoint_for(p, model);
    let api_key = resolve_secret(&p.api_key);
    let client = build_http_client(&url, timeout)?;

    let body_json = match p.protocol.as_str() {
        "ollama" => {
            let mut body = json!({
                "model": model,
                "stream": false,
                "options": { "temperature": temperature },
                "messages": messages,
            });
            if json_mode && let Some(obj) = body.as_object_mut() {
                obj.insert("format".to_owned(), Value::String("json".to_owned()));
            }
            if let Some(mt) = max_tokens && let Some(opts) = body.get_mut("options").and_then(Value::as_object_mut) {
                opts.insert("num_predict".to_owned(), json!(mt));
            }
            body
        }
        "anthropic" => {
            let mut system_text = String::new();
            let mut conv = Vec::new();
            for m in messages {
                let role = m.get("role").and_then(Value::as_str).unwrap_or("user");
                let content = m.get("content").and_then(Value::as_str).unwrap_or("");
                if role == "system" {
                    if !system_text.is_empty() {
                        system_text.push('\n');
                    }
                    system_text.push_str(content);
                } else {
                    conv.push(json!({ "role": role, "content": content }));
                }
            }
            let mut body = json!({
                "model": model,
                "max_tokens": max_tokens.unwrap_or(2048),
                "temperature": temperature,
                "messages": conv,
            });
            if !system_text.is_empty() && let Some(obj) = body.as_object_mut() {
                obj.insert("system".to_owned(), Value::String(system_text));
            }
            body
        }
        "google" => {
            let mut system_text = String::new();
            let mut contents = Vec::new();
            for m in messages {
                let role = m.get("role").and_then(Value::as_str).unwrap_or("user");
                let content = m.get("content").and_then(Value::as_str).unwrap_or("");
                if role == "system" {
                    if !system_text.is_empty() {
                        system_text.push('\n');
                    }
                    system_text.push_str(content);
                } else {
                    let g_role = if role == "assistant" { "model" } else { "user" };
                    contents.push(json!({
                        "role": g_role,
                        "parts": [{ "text": content }]
                    }));
                }
            }
            let mut gen_cfg = json!({ "temperature": temperature });
            if json_mode && let Some(o) = gen_cfg.as_object_mut() {
                o.insert("responseMimeType".to_owned(), Value::String("application/json".to_owned()));
            }
            if let Some(mt) = max_tokens && let Some(o) = gen_cfg.as_object_mut() {
                o.insert("maxOutputTokens".to_owned(), json!(mt));
            }
            let mut body = json!({
                "contents": contents,
                "generationConfig": gen_cfg,
            });
            if !system_text.is_empty() && let Some(o) = body.as_object_mut() {
                o.insert(
                    "systemInstruction".to_owned(),
                    json!({ "parts": [{ "text": system_text }] }),
                );
            }
            body
        }
        _ => {
            let mut body = json!({
                "model": model,
                "temperature": temperature,
                "messages": messages,
            });
            if json_mode && let Some(o) = body.as_object_mut() {
                o.insert(
                    "response_format".to_owned(),
                    json!({ "type": "json_object" }),
                );
            }
            if let Some(mt) = max_tokens && let Some(o) = body.as_object_mut() {
                o.insert("max_tokens".to_owned(), json!(mt));
            }
            body
        }
    };

    let payload = serde_json::to_vec(&body_json).map_err(|e| e.to_string())?;
    let mut req = HttpRequest::post(&url, Bytes::from(payload))
        .with_timeout(timeout)
        .with_max_redirects(0)
        .with_header(CONTENT_TYPE, http::HeaderValue::from_static("application/json"))
        .with_header(ACCEPT, http::HeaderValue::from_static("application/json"));

    match p.protocol.as_str() {
        "anthropic" => {
            if !api_key.is_empty() {
                req = req
                    .with_header_str("x-api-key", &api_key)
                    .map_err(|e| format!("invalid x-api-key: {e}"))?;
            }
            req = req
                .with_header_str("anthropic-version", "2023-06-01")
                .map_err(|e| e.to_string())?;
        }
        "google" => {
            if !api_key.is_empty() {
                req = req
                    .with_header_str("x-goog-api-key", &api_key)
                    .map_err(|e| format!("invalid x-goog-api-key: {e}"))?;
            }
        }
        _ => {
            if !api_key.is_empty() {
                req = req
                    .with_bearer_token(&api_key)
                    .map_err(|e| format!("invalid bearer token: {e}"))?;
            }
        }
    }

    for (k, v) in &p.extra_headers {
        if let Some(s) = v.as_str()
            && !k.trim().is_empty()
            && !s.trim().is_empty()
            && let Ok(updated) = req.clone().with_header_str(k, s)
        {
            req = updated;
        }
    }

    let resp = client
        .send(req)
        .await
        .map_err(|e| format!("provider `{}` HTTP error: {e}", p.id))?;
    let status = resp.status.as_u16();
    let body_str = String::from_utf8_lossy(&resp.body).into_owned();
    if !(200..300).contains(&status) {
        let snippet: String = body_str.chars().take(280).collect();
        return Err(format!("HTTP {status} from `{}`: {snippet}", p.id));
    }

    let val: Value = serde_json::from_str(&body_str)
        .map_err(|e| format!("non-JSON response from `{}`: {e}", p.id))?;
    let raw_text = extract_assistant_text(&p.protocol, &val);
    let (text, thinking) = strip_thinking_blocks(&raw_text);
    Ok(LlmCompletion {
        text,
        thinking,
        provider_id: p.id.clone(),
        model: model.to_owned(),
        latency_ms: start.elapsed().as_millis() as u64,
    })
}

fn extract_assistant_text(protocol: &str, v: &Value) -> String {
    match protocol {
        "ollama" => v
            .pointer("/message/content")
            .or_else(|| v.get("response"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        "anthropic" => v
            .get("content")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| item.get("text").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default(),
        "google" => v
            .pointer("/candidates/0/content/parts/0/text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        _ => v
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
    }
}

pub async fn chat_complete(
    db: &PomelliDb,
    capability: &str,
    system_prompt: &str,
    user_prompt: &str,
    temperature: f64,
    json_mode: bool,
    timeout: Duration,
) -> Result<LlmCompletion, String> {
    let route = db.get_route(capability)?;
    let prov = db
        .get_provider_raw(&route.provider_id)?
        .ok_or_else(|| format!("provider `{}` not found", route.provider_id))?;
    let model = if route.model.trim().is_empty() {
        prov.default_model.clone()
    } else {
        route.model.clone()
    };
    let msgs = vec![
        json!({ "role": "system", "content": system_prompt }),
        json!({ "role": "user", "content": user_prompt }),
    ];
    chat_complete_with_provider(&prov, &model, &msgs, temperature, None, json_mode, timeout).await
}

pub async fn chat_complete_messages(
    db: &PomelliDb,
    capability: &str,
    messages: &[Value],
    temperature: f64,
    timeout: Duration,
) -> Result<LlmCompletion, String> {
    let route = db.get_route(capability)?;
    let prov = db
        .get_provider_raw(&route.provider_id)?
        .ok_or_else(|| format!("provider `{}` not found", route.provider_id))?;
    let model = if route.model.trim().is_empty() {
        prov.default_model.clone()
    } else {
        route.model.clone()
    };
    chat_complete_with_provider(&prov, &model, messages, temperature, None, false, timeout).await
}

pub async fn test_provider(db: &PomelliDb, id: &str) -> Value {
    let start = Instant::now();
    let Ok(Some(p)) = db.get_provider_raw(id) else {
        return json!({
            "ok": false,
            "providerId": id,
            "model": "",
            "latencyMs": 0,
            "error": format!("Provider `{id}` not found"),
        });
    };

    if p.protocol == "wasm-studio" {
        return json!({
            "ok": true,
            "providerId": p.id,
            "model": p.default_model,
            "latencyMs": 1,
            "sample": "Built-in Rust WASM Studio ready ($0 local).",
        });
    }

    if p.protocol == "ollama-systemone" || p.protocol == "gemini-decision" || p.protocol == "jev" {
        let res = crate::s1_bridge::test_s1_provider(&p, &p.default_model).await;
        return res;
    }

    if p.protocol == "comfyui" {
        let url = format!("{}/system_stats", p.base_url.trim_end_matches('/'));
        let res = match build_http_client(&url, Duration::from_secs(6)) {
            Ok(client) => client.send(HttpRequest::get(&url).with_max_redirects(0)).await.map_err(|e| e.to_string()),
            Err(e) => Err(e),
        };
        return match res {
            Ok(r) if r.status.is_success() => json!({
                "ok": true,
                "providerId": p.id,
                "model": p.default_model,
                "latencyMs": start.elapsed().as_millis() as u64,
                "sample": "ComfyUI reachable",
            }),
            Ok(r) => json!({
                "ok": false,
                "providerId": p.id,
                "model": p.default_model,
                "latencyMs": start.elapsed().as_millis() as u64,
                "error": format!("HTTP {}", r.status.as_u16()),
            }),
            Err(e) => json!({
                "ok": false,
                "providerId": p.id,
                "model": p.default_model,
                "latencyMs": start.elapsed().as_millis() as u64,
                "error": e,
            }),
        };
    }

    let msgs = vec![json!({
        "role": "user",
        "content": "Reply with one concise phrase confirming you are online: Pomelli GAP OK"
    })];
    match chat_complete_with_provider(
        &p,
        &p.default_model,
        &msgs,
        0.1,
        Some(48),
        false,
        Duration::from_secs(20),
    )
    .await
    {
        Ok(res) => json!({
            "ok": true,
            "providerId": p.id,
            "model": res.model,
            "latencyMs": res.latency_ms,
            "sample": res.text.chars().take(120).collect::<String>(),
        }),
        Err(err) => json!({
            "ok": false,
            "providerId": p.id,
            "model": p.default_model,
            "latencyMs": start.elapsed().as_millis() as u64,
            "error": err,
        }),
    }
}

pub async fn list_provider_models(db: &PomelliDb, id: &str) -> Value {
    let Ok(Some(p)) = db.get_provider_raw(id) else {
        return json!({
            "ok": false,
            "models": [],
            "source": "missing",
            "error": format!("Provider `{id}` not found"),
        });
    };
    let base = p.base_url.trim().trim_end_matches('/');
    let api_key = resolve_secret(&p.api_key);

    if p.protocol == "ollama" || p.protocol == "ollama-systemone" {
        let url = format!("{base}/api/tags");
        if let Ok(client) = build_http_client(&url, Duration::from_secs(8))
            && let Ok(resp) = client
                .send(HttpRequest::get(&url).with_max_redirects(0).with_header(ACCEPT, http::HeaderValue::from_static("application/json")))
                .await
            && resp.status.is_success()
            && let Ok(val) = serde_json::from_slice::<Value>(&resp.body)
            && let Some(arr) = val.get("models").and_then(Value::as_array)
        {
            let models: Vec<String> = arr
                .iter()
                .filter_map(|m| m.get("name").and_then(Value::as_str).map(str::to_owned))
                .collect();
            if !models.is_empty() {
                return json!({
                    "ok": true,
                    "models": models,
                    "source": "live",
                    "error": Value::Null,
                });
            }
        }
    } else if p.protocol == "openai" {
        let url = if base.to_ascii_lowercase().ends_with("/v1") {
            format!("{base}/models")
        } else {
            format!("{base}/v1/models")
        };
        if let Ok(client) = build_http_client(&url, Duration::from_secs(8)) {
            let mut req = HttpRequest::get(&url)
                .with_max_redirects(0)
                .with_header(ACCEPT, http::HeaderValue::from_static("application/json"));
            if !api_key.is_empty()
                && let Ok(r) = req.clone().with_bearer_token(&api_key)
            {
                req = r;
            }
            if let Ok(resp) = client.send(req).await
                && resp.status.is_success()
                && let Ok(val) = serde_json::from_slice::<Value>(&resp.body)
                && let Some(arr) = val.get("data").and_then(Value::as_array)
            {
                let models: Vec<String> = arr
                    .iter()
                    .filter_map(|m| m.get("id").and_then(Value::as_str).map(str::to_owned))
                    .take(80)
                    .collect();
                if !models.is_empty() {
                    return json!({
                        "ok": true,
                        "models": models,
                        "source": "live",
                        "error": Value::Null,
                    });
                }
            }
        }
    }

    json!({
        "ok": true,
        "models": p.models,
        "source": "cached",
        "error": Value::Null,
    })
}

pub async fn try_generate_external_image(
    p: &ProviderConfigRow,
    model: &str,
    prompt: &str,
) -> Option<String> {
    if p.protocol == "wasm-studio" {
        return None;
    }
    let api_key = resolve_secret(&p.api_key);
    if api_key.is_empty() && p.protocol != "comfyui" {
        return None;
    }
    let base = p.base_url.trim().trim_end_matches('/');
    match p.protocol.as_str() {
        "google" => {
            let url = format!("{base}/v1beta/models/{model}:predict");
            let client = build_http_client(&url, Duration::from_secs(45)).ok()?;
            let body = serde_json::to_vec(&json!({
                "instances": [{ "prompt": prompt }],
                "parameters": { "sampleCount": 1 }
            }))
            .ok()?;
            let req = HttpRequest::post(&url, Bytes::from(body))
                .with_max_redirects(0)
                .with_header(CONTENT_TYPE, http::HeaderValue::from_static("application/json"))
                .with_header_str("x-goog-api-key", &api_key)
                .ok()?;
            let resp = client.send(req).await.ok()?;
            if !resp.status.is_success() {
                return None;
            }
            let val: Value = serde_json::from_slice(&resp.body).ok()?;
            let b64 = val.pointer("/predictions/0/bytesBase64Encoded")?.as_str()?;
            let mime = val
                .pointer("/predictions/0/mimeType")
                .and_then(Value::as_str)
                .unwrap_or("image/png");
            Some(format!("data:{mime};base64,{b64}"))
        }
        "openai" => {
            let url = if base.to_ascii_lowercase().ends_with("/v1") {
                format!("{base}/images/generations")
            } else {
                format!("{base}/v1/images/generations")
            };
            let client = build_http_client(&url, Duration::from_secs(45)).ok()?;
            let body = serde_json::to_vec(&json!({
                "model": model,
                "prompt": prompt,
                "n": 1,
                "size": "1024x1024"
            }))
            .ok()?;
            let req = HttpRequest::post(&url, Bytes::from(body))
                .with_max_redirects(0)
                .with_header(CONTENT_TYPE, http::HeaderValue::from_static("application/json"))
                .with_bearer_token(&api_key)
                .ok()?;
            let resp = client.send(req).await.ok()?;
            if !resp.status.is_success() {
                return None;
            }
            let val: Value = serde_json::from_slice(&resp.body).ok()?;
            if let Some(b64) = val.pointer("/data/0/b64_json").and_then(Value::as_str) {
                return Some(format!("data:image/png;base64,{b64}"));
            }
            val.pointer("/data/0/url")
                .and_then(Value::as_str)
                .map(str::to_owned)
        }
        _ => None,
    }
}
