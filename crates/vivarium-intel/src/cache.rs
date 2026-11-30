use crate::indicator::Indicator;
use crate::source::IntelResult;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry {
    pub result: IntelResult,
    pub stored_at: i64,
}

#[derive(Debug, Default)]
pub struct IntelCache {
    ttl_hours: i64,
    entries: HashMap<String, CacheEntry>,
}

impl IntelCache {
    pub fn new(ttl_hours: i64) -> Self {
        Self { ttl_hours, entries: HashMap::new() }
    }

    pub fn get(&self, indicator: &Indicator) -> Option<&IntelResult> {
        let entry = self.entries.get(&indicator.cache_key())?;
        if self.is_fresh(entry) {
            Some(&entry.result)
        } else {
            None
        }
    }

    pub fn put(&mut self, result: IntelResult) {
        let key = result.indicator.cache_key();
        self.entries.insert(key, CacheEntry { result, stored_at: now() });
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn is_fresh(&self, entry: &CacheEntry) -> bool {
        now() - entry.stored_at < self.ttl_hours * 3600
    }
}

fn now() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}
