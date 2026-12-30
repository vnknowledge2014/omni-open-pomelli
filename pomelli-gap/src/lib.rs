//! Native GraphProtocol (`GAP v2.2.0`) embedded gateway, peer subgraph, SQLite store,
//! multi-provider AI/System-1 router, and Growth/SEO/Studio backend for Pomelli Open.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]

pub mod a2a_agent;
pub mod connector;
pub mod crawler;
pub mod db;
pub mod growth;
pub mod policy;
pub mod providers;
pub mod runtime;
pub mod s1_bridge;
pub mod speech;
pub mod studio;

pub use a2a_agent::PomelliA2aAgent;
pub use connector::{POMELLI_SCHEMA_SDL, PomelliConnector};
pub use db::PomelliDb;
pub use policy::{
    AuditEntry, PomelliAuditChain, PomelliSafetyProfile, escape_untrusted_tags,
    wrap_untrusted_text,
};
pub use runtime::{
    PomelliGapConfig, PomelliGapRuntime, PomelliGapStatus, RuntimeError,
    default_pomelli_uds_path, run_doctor, serve_stdio,
};
pub use s1_bridge::OllamaS1Bridge;
