//! In-memory track store. Hot path — keep allocations off it.

use dashmap::DashMap;

#[derive(Default)]
pub struct TrackStore {
    pub tracks: DashMap<String, TrackEntry>,
}

pub struct TrackEntry {
    pub first_seen_ns: u64,
    pub last_seen_ns: u64,
    pub frames: u32,
    pub last_action: i32,
}
