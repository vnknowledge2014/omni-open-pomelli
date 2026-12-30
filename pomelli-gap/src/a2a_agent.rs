use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use gap_core::clock::{Clock, SystemClock};
use gap_core::context::RequestContext;
use gap_core::error::{ErrorCode, GapError, GapResult};
use gap_core::traits::BoxFuture;
use gap_sec::json::JsonValue;
use gap_server::{
    A2aArtifact, A2aMessage, A2aPart, A2aRole, A2aTask, A2aTaskState, A2aTaskStatus,
    A2aTextAgentHandler, InboundSendRequest,
};
use serde_json::{Value, json};

use crate::db::PomelliDb;
use crate::policy::PomelliAuditChain;
use crate::providers::chat_complete_messages;
use crate::s1_bridge::route_agent_intent;

fn intent_action(intent: &str) -> Vec<Value> {
    match intent {
        "create_campaign" => vec![json!({ "label": "Create Campaigns", "route": "/campaigns", "type": "navigate" })],
        "create_photoshoot" => vec![json!({ "label": "Create Photoshoot", "route": "/photoshoot", "type": "navigate" })],
        "create_video" => vec![json!({ "label": "Create Promo Video", "route": "/video", "type": "navigate" })],
        "create_brand_book" => vec![json!({ "label": "Create Brand Book", "route": "/brand-book", "type": "navigate" })],
        "create_website" => vec![json!({ "label": "Open Websites", "route": "/website", "type": "navigate" })],
        "edit_profile" => vec![json!({ "label": "Edit Business Profile", "route": "/bdna", "type": "navigate" })],
        "seo_audit" => vec![json!({ "label": "Open SEO & GEO Audit", "route": "/growth", "type": "navigate" })],
        "cro_copy" => vec![json!({ "label": "Open CRO & Ad Copy Lab", "route": "/growth", "type": "navigate" })],
        "ad_compliance" => vec![json!({ "label": "Open Ad Compliance Check", "route": "/growth", "type": "navigate" })],
        _ => vec![
            json!({ "label": "Create Photoshoot", "route": "/photoshoot", "type": "navigate" }),
            json!({ "label": "Create Campaigns", "route": "/campaigns", "type": "navigate" }),
        ],
    }
}

#[derive(Clone, Debug)]
pub struct PomelliA2aAgent {
    db: PomelliDb,
    audit: PomelliAuditChain,
    seq: Arc<AtomicU64>,
}

impl PomelliA2aAgent {
    #[must_use]
    pub fn new(db: PomelliDb, audit: PomelliAuditChain) -> Self {
        Self {
            db,
            audit,
            seq: Arc::new(AtomicU64::new(1)),
        }
    }

    pub async fn run_turn(
        &self,
        business_id_opt: Option<&str>,
        user_text: &str,
        attachments: Value,
        page_context: Option<&str>,
    ) -> Result<Value, String> {
        let business = match business_id_opt.filter(|s| !s.trim().is_empty()) {
            Some(id) => self.db.get_business(id)?,
            None => self.db.get_active_business()?,
        }
        .ok_or_else(|| "No active business profile".to_owned())?;
        let biz_id = business
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();

        let user_msg = self.db.add_agent_message(
            &biz_id,
            &json!({
                "role": "user",
                "content": user_text,
                "attachments": attachments,
                "system1Route": Value::Null,
                "toolActions": [],
            }),
        )?;

        let route_verdict = route_agent_intent(&self.db, &business, user_text).await;
        let intent = route_verdict
            .pointer("/verdicts/intent/answer")
            .and_then(Value::as_str)
            .unwrap_or("general_chat")
            .to_owned();

        let history = self.db.list_agent_messages(&biz_id)?;
        let b_name = business.get("name").and_then(Value::as_str).unwrap_or("Brand");
        let b_url = business.get("url").and_then(Value::as_str).unwrap_or("");
        let b_tag = business.get("tagline").and_then(Value::as_str).unwrap_or("");
        let b_ov = business.get("overview").and_then(Value::as_str).unwrap_or("");
        let page_note = page_context
            .filter(|s| !s.trim().is_empty())
            .map_or_else(String::new, |p| format!("\nActive workspace route: {p}"));

        let sys_prompt = format!(
            "You are Pomelli Agent running natively on GraphProtocol (GAP v2.2.0), collaborating on \"{b_name}\".\nBusiness DNA:\n- URL: {b_url}\n- Tagline: {b_tag}\n- Overview: {b_ov}{page_note}\nSystem-1 detected intent: \"{intent}\".\nCopywriting rule: Be concrete, grounded, and concise. Avoid AI clichés like \"it's not X, it's Y\", \"unlock the power\", \"game-changer\", or \"delve\"."
        );
        let mut messages = vec![json!({ "role": "system", "content": sys_prompt })];
        for m in history.iter().rev().take(8).rev() {
            let role = m.get("role").and_then(Value::as_str).unwrap_or("user");
            let content = m.get("content").and_then(Value::as_str).unwrap_or("");
            messages.push(json!({ "role": role, "content": content }));
        }

        let llm_res = chat_complete_messages(&self.db, "chat", &messages, 0.65, Duration::from_secs(45)).await;
        let (assistant_text, model_used) = match llm_res {
            Ok(c) => (c.text, format!("{}:{}", c.provider_id, c.model)),
            Err(err) => (
                format!("I couldn't reach the active LLM provider ({err}). Switch providers from the top-right status pill, or jump directly to the tool below."),
                "fallback".to_owned(),
            ),
        };

        let actions = intent_action(&intent);
        let assistant_msg = self.db.add_agent_message(
            &biz_id,
            &json!({
                "role": "assistant",
                "content": assistant_text,
                "attachments": [],
                "system1Route": route_verdict,
                "toolActions": actions,
            }),
        )?;

        self.audit.record("agent:send", &biz_id, &intent);
        Ok(json!({
            "userMessage": user_msg,
            "assistantMessage": assistant_msg,
            "system1Route": route_verdict,
            "intent": intent,
            "modelUsed": model_used,
        }))
    }
}

impl A2aTextAgentHandler for PomelliA2aAgent {
    fn handle_text_message<'a>(
        &'a self,
        _ctx: &'a RequestContext,
        user_text: &'a str,
        request: &'a InboundSendRequest,
    ) -> BoxFuture<'a, GapResult<Option<A2aTask>>> {
        Box::pin(async move {
            let turn = self
                .run_turn(None, user_text, json!([]), Some("/a2a"))
                .await
                .map_err(|e| GapError::new(ErrorCode::BranchUnavailable, e))?;
            let reply_text = turn
                .pointer("/assistantMessage/content")
                .and_then(Value::as_str)
                .unwrap_or("Done.")
                .to_owned();
            let id_num = self.seq.fetch_add(1, Ordering::Relaxed);
            let task_id = format!("pomelli-task-{id_num}");
            let context_id = request
                .message
                .context_id
                .clone()
                .unwrap_or_else(|| format!("pomelli-ctx-{id_num}"));

            let msg = A2aMessage {
                message_id: format!("pomelli-msg-{id_num}"),
                context_id: Some(context_id.clone()),
                task_id: Some(task_id.clone()),
                role: A2aRole::Agent,
                parts: vec![A2aPart::Text {
                    text: reply_text.clone(),
                    metadata: BTreeMap::new(),
                }],
                metadata: BTreeMap::new(),
                extensions: Vec::new(),
                reference_task_ids: Vec::new(),
            };
            let turn_str = serde_json::to_string(&turn)
                .map_err(|e| GapError::new(ErrorCode::Internal, e.to_string()))?;
            let turn_jv = JsonValue::parse(&turn_str)?;
            let artifact = A2aArtifact {
                artifact_id: format!("pomelli-art-{id_num}"),
                name: Some("pomelli-agent-turn".to_owned()),
                description: Some("Structured Pomelli Agent turn with System-1 route".to_owned()),
                parts: vec![
                    A2aPart::Text {
                        text: reply_text,
                        metadata: BTreeMap::new(),
                    },
                    A2aPart::Data {
                        data: turn_jv,
                        media_type: "application/json".to_owned(),
                        metadata: BTreeMap::new(),
                    },
                ],
                metadata: BTreeMap::new(),
                extensions: Vec::new(),
            };

            Ok(Some(A2aTask {
                id: task_id,
                context_id,
                status: A2aTaskStatus {
                    state: A2aTaskState::Completed,
                    message: Some(msg.clone()),
                    timestamp: Some(SystemClock.now_timestamp()),
                },
                artifacts: vec![artifact],
                history: vec![request.message.clone(), msg],
                metadata: BTreeMap::new(),
            }))
        })
    }
}
