//! osiris-gateway
//!
//! Subscribes to `osiris.detections.*` on NATS, runs each batch through the
//! rules engine, optionally escalates ambiguous events to the LLM, and
//! publishes `osiris.decisions.*` for the HUD client.

use anyhow::Result;
use futures::StreamExt;
use std::sync::Arc;
use tracing::{info, warn};

mod pb {
    include!("pb/osiris.v1.rs");
}

mod state;

use osiris_rules::Engine;
use state::TrackStore;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,osiris_gateway=debug".into()),
        )
        .init();

    let nats_url = std::env::var("NATS_URL").unwrap_or_else(|_| "nats://127.0.0.1:4222".into());
    info!(%nats_url, "connecting to NATS");
    let nc = async_nats::connect(&nats_url).await?;

    let tracks = Arc::new(TrackStore::default());
    let engine = Arc::new(Engine::default());

    let mut sub = nc.subscribe("osiris.detections.>").await?;
    info!("subscribed to osiris.detections.>");

    while let Some(msg) = sub.next().await {
        let nc = nc.clone();
        let tracks = tracks.clone();
        let engine = engine.clone();
        tokio::spawn(async move {
            if let Err(e) = handle(msg, nc, tracks, engine).await {
                warn!(error = %e, "detection handler failed");
            }
        });
    }

    Ok(())
}

async fn handle(
    msg: async_nats::Message,
    nc: async_nats::Client,
    _tracks: Arc<TrackStore>,
    engine: Arc<Engine>,
) -> Result<()> {
    use prost::Message;
    let batch = pb::DetectionBatch::decode(msg.payload)?;

    for det in batch.detections {
        let decision = engine.evaluate(&det);
        // TODO: escalate ambiguous decisions (risk 0.4–0.7) to osiris-llm.
        let mut buf = Vec::with_capacity(64);
        decision.encode(&mut buf)?;
        nc.publish("osiris.decisions.v1", buf.into()).await?;
    }

    Ok(())
}
