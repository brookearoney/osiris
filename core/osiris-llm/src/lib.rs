//! osiris-llm
//!
//! Escalation client for ambiguous events. Calls Claude Sonnet 4.6 with the
//! system prompt + rules catalog cached. Hard 300ms ceiling — if the call
//! misses, the caller MUST proceed with the rule-only verdict.
//!
//! Prompt-caching design:
//!   - System prompt (the Osiris doctrine) → cache_control: ephemeral
//!   - Rules catalog (full enumerated list)  → cache_control: ephemeral
//!   - Per-event payload                     → uncached (changes every call)

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const ANTHROPIC_API: &str = "https://api.anthropic.com/v1/messages";
const MODEL:         &str = "claude-sonnet-4-6";
const TIMEOUT:       Duration = Duration::from_millis(300);

#[derive(Clone)]
pub struct LlmClient {
    http:    reqwest::Client,
    api_key: String,
}

impl LlmClient {
    pub fn from_env() -> Result<Self> {
        let api_key = std::env::var("ANTHROPIC_API_KEY")?;
        let http = reqwest::Client::builder().timeout(TIMEOUT).build()?;
        Ok(Self { http, api_key })
    }

    pub async fn classify(&self, _event_json: &str) -> Result<Verdict> {
        // TODO: build messages with cache_control on system + rules catalog,
        // call ANTHROPIC_API, parse Verdict.
        Ok(Verdict::default())
    }
}

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct Verdict {
    pub action:     String,
    pub risk:       String,
    pub confidence: f32,
    pub reason:     String,
}
