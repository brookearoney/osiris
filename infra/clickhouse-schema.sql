-- Osiris telemetry schema. Append-only event log; downsampled views later.

CREATE DATABASE IF NOT EXISTS osiris;

CREATE TABLE IF NOT EXISTS osiris.decisions
(
    ts             DateTime64(9)   CODEC(Delta, ZSTD),
    track_id       String,
    camera_id      LowCardinality(String),
    object_class   LowCardinality(String),
    action         LowCardinality(String),
    risk           LowCardinality(String),
    confidence     Float32,
    reason         String,
    bbox_x         Float32,
    bbox_y         Float32,
    bbox_w         Float32,
    bbox_h         Float32,
    llm_escalated  UInt8
)
ENGINE = MergeTree
PARTITION BY toYYYYMMDD(ts)
ORDER BY (camera_id, ts, track_id)
TTL toDateTime(ts) + INTERVAL 30 DAY;

CREATE TABLE IF NOT EXISTS osiris.system_state
(
    ts                DateTime64(9) CODEC(Delta, ZSTD),
    overall_threat    LowCardinality(String),
    active_alerts     UInt32,
    system_confidence Float32
)
ENGINE = MergeTree
ORDER BY ts
TTL toDateTime(ts) + INTERVAL 30 DAY;
