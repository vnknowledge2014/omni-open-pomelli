use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use gap_core::error::GapResult;
use gap_sec::authz::{CompiledPolicySet, DEFAULT_CEDAR_SCHEMA, PolicyStore};
use gap_sec::crypto::{blake3_hash, hex_encode};
use serde::{Deserialize, Serialize};

/// Safety profile governing deterministic GAP Cedar authorization policies (`INV-04`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PomelliSafetyProfile {
    /// Read-only discovery/queries; mutating operations require explicit approval.
    Strict,
    /// Normal studio workflows permitted; `IRREVERSIBLE` (`purgeBusiness`) and tainted-dataflow
    /// mutations require approval.
    #[default]
    Standard,
    /// Permissive local-operator mode preserving full BLAKE3-chained audit trail.
    Permissive,
}

impl PomelliSafetyProfile {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Strict => "Strict",
            Self::Standard => "Standard",
            Self::Permissive => "Permissive",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "strict" => Ok(Self::Strict),
            "standard" => Ok(Self::Standard),
            "permissive" | "allowall" | "allow_all" => Ok(Self::Permissive),
            other => Err(format!("unknown safety profile `{other}`")),
        }
    }

    #[must_use]
    pub const fn cedar_policy(self) -> &'static str {
        match self {
            Self::Strict => STRICT_CEDAR_POLICY,
            Self::Standard => STANDARD_CEDAR_POLICY,
            Self::Permissive => PERMISSIVE_CEDAR_POLICY,
        }
    }

    pub fn compile_policy_store(self) -> GapResult<PolicyStore> {
        let compiled =
            CompiledPolicySet::compile(DEFAULT_CEDAR_SCHEMA, &[self.cedar_policy()])?;
        Ok(PolicyStore::new(compiled))
    }
}

impl fmt::Display for PomelliSafetyProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

const STRICT_CEDAR_POLICY: &str = r#"
@id("pomelli-strict-forbid-cross-tenant")
forbid (principal, action, resource) when {
    principal.tenant != resource.tenant
        && !(principal.scopes.contains("admin:impersonate"))
};

@id("pomelli-strict-forbid-t2")
forbid (principal, action, resource) when {
    resource has trust && resource.trust == "T2"
};

@id("pomelli-strict-forbid-unapproved-mutate")
forbid (principal, action == Action::"Mutate", resource) when {
    !(context.approved && context.approverIsDifferent)
};

@id("pomelli-strict-permit-readonly")
permit (
    principal,
    action in [
        Action::"Discover",
        Action::"Execute",
        Action::"Traverse",
        Action::"SubmitTask",
        Action::"CancelTask"
    ],
    resource
) when {
    principal.tenant == resource.tenant
};

@id("pomelli-strict-permit-approved-mutate")
permit (principal, action == Action::"Mutate", resource) when {
    principal.tenant == resource.tenant
        && context.approved
        && context.approverIsDifferent
};

@id("pomelli-strict-permit-decide-approval")
permit (principal, action == Action::"DecideApproval", resource) when {
    principal.tenant == resource.tenant
        && principal.scopes.contains("tasks:decide")
};
"#;

const STANDARD_CEDAR_POLICY: &str = r#"
@id("pomelli-standard-forbid-cross-tenant")
forbid (principal, action, resource) when {
    principal.tenant != resource.tenant
        && !(principal.scopes.contains("admin:impersonate"))
};

@id("pomelli-standard-forbid-t2-mutate")
forbid (principal, action == Action::"Mutate", resource) when {
    resource has trust && resource.trust == "T2"
};

@id("pomelli-standard-forbid-irreversible-unapproved")
forbid (principal, action == Action::"Mutate", resource) when {
    resource has sideEffect
        && (resource.sideEffect == "IRREVERSIBLE" || resource.sideEffect == "UNKNOWN")
        && !(context.approved && context.approverIsDifferent)
};

@id("pomelli-standard-forbid-tainted-mutate")
forbid (principal, action == Action::"Mutate", resource) when {
    context.taintedDataflow
        && !(context.approved && context.approverIsDifferent)
};

@id("pomelli-standard-permit-tenant")
permit (
    principal,
    action in [
        Action::"Discover",
        Action::"Execute",
        Action::"Traverse",
        Action::"Mutate",
        Action::"SubmitTask",
        Action::"CancelTask"
    ],
    resource
) when {
    principal.tenant == resource.tenant
};

@id("pomelli-standard-permit-decide-approval")
permit (principal, action == Action::"DecideApproval", resource) when {
    principal.tenant == resource.tenant
        && principal.scopes.contains("tasks:decide")
};
"#;

const PERMISSIVE_CEDAR_POLICY: &str = r#"
@id("pomelli-permissive-forbid-cross-tenant")
forbid (principal, action, resource) when {
    principal.tenant != resource.tenant
        && !(principal.scopes.contains("admin:impersonate"))
};

@id("pomelli-permissive-permit-all-tenant")
permit (
    principal,
    action in [
        Action::"Discover",
        Action::"Execute",
        Action::"Traverse",
        Action::"Mutate",
        Action::"SubmitTask",
        Action::"CancelTask",
        Action::"DecideApproval"
    ],
    resource
) when {
    principal.tenant == resource.tenant
};
"#;

/// Single tamper-evident BLAKE3-chained audit record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditEntry {
    pub seq: u64,
    pub action: String,
    pub resource: String,
    pub decision: String,
    pub prev_hash: String,
    pub hash: String,
    pub timestamp: String,
}

#[derive(Clone, Debug)]
pub struct PomelliAuditChain {
    inner: Arc<Mutex<Vec<AuditEntry>>>,
}

impl Default for PomelliAuditChain {
    fn default() -> Self {
        Self::new()
    }
}

impl PomelliAuditChain {
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(Vec::new())),
        }
    }

    #[must_use]
    pub fn genesis_hash() -> String {
        hex_encode(&blake3_hash(b"pomelli-gap:audit:genesis:v1"))
    }

    pub fn record(
        &self,
        action: impl Into<String>,
        resource: impl Into<String>,
        decision: impl Into<String>,
    ) -> AuditEntry {
        let mut entries = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let seq = (entries.len() as u64) + 1;
        let prev_hash = entries
            .last()
            .map_or_else(Self::genesis_hash, |e| e.hash.clone());
        let action_s = action.into();
        let resource_s = resource.into();
        let decision_s = decision.into();
        let timestamp = now_rfc3339();
        let digest_input = format!("{seq}|{prev_hash}|{action_s}|{resource_s}|{decision_s}|{timestamp}");
        let hash = hex_encode(&blake3_hash(digest_input.as_bytes()));
        let entry = AuditEntry {
            seq,
            action: action_s,
            resource: resource_s,
            decision: decision_s,
            prev_hash,
            hash,
            timestamp,
        };
        if entries.len() >= 1000 {
            entries.remove(0);
        }
        entries.push(entry.clone());
        entry
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[must_use]
    pub fn recent(&self, limit: usize) -> Vec<AuditEntry> {
        let entries = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let take = limit.clamp(1, 200);
        entries.iter().rev().take(take).cloned().collect()
    }

    #[must_use]
    pub fn verify(&self) -> bool {
        let entries = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut expected_prev = Self::genesis_hash();
        for (idx, e) in entries.iter().enumerate() {
            if idx > 0 && e.prev_hash != expected_prev {
                return false;
            }
            let recomputed = hex_encode(&blake3_hash(
                format!(
                    "{}|{}|{}|{}|{}|{}",
                    e.seq, e.prev_hash, e.action, e.resource, e.decision, e.timestamp
                )
                .as_bytes(),
            ));
            if recomputed != e.hash {
                return false;
            }
            expected_prev = e.hash.clone();
        }
        true
    }
}

/// Escapes any embedded `<gap:untrusted>` / `</gap:untrusted>` sequences so untrusted web text
/// cannot break out of its spotlight envelope (`INV-15` / Rule-of-Two).
#[must_use]
pub fn escape_untrusted_tags(raw: &str) -> String {
    raw.replace('<', "&lt;").replace('>', "&gt;")
}

/// Wraps untrusted external crawled text in a spotlighted `<gap:untrusted>` envelope.
#[must_use]
pub fn wrap_untrusted_text(source: &str, raw: &str) -> String {
    let safe_source = escape_untrusted_tags(source);
    let safe_body = escape_untrusted_tags(raw);
    format!("<gap:untrusted source=\"{safe_source}\">\n{safe_body}\n</gap:untrusted>")
}

fn now_rfc3339() -> String {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64);
    chrono::DateTime::from_timestamp_millis(ms)
        .map_or_else(|| "1970-01-01T00:00:00.000Z".to_owned(), |dt| dt.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
}
