use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA_ID: &str = "vivarium.event/1";
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum EventError {
    #[error("unknown schema: {0}")]
    UnknownSchema(String),
    #[error("missing required field: {0}")]
    MissingField(&'static str),
    #[error("event exceeds the size limit of {limit} bytes")]
    TooLarge { limit: usize },
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Agent,
    Gateway,
    Host,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Os {
    Windows,
    Linux,
    Android,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Process,
    File,
    Registry,
    Network,
    Persistence,
    Memory,
    Ui,
    System,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Actor {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ppid: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cmdline: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Target {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(flatten)]
    pub fields: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub schema: String,
    pub ts: String,
    pub lab: String,
    pub sample: String,
    pub source: Source,
    pub os: Os,
    pub category: Category,
    pub action: String,
    pub actor: Actor,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub data: BTreeMap<String, serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_norm: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attack: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq: Option<u64>,
}

pub const MAX_EVENT_BYTES: usize = 64 * 1024;

impl Event {
    pub fn new(
        lab: impl Into<String>,
        sample: impl Into<String>,
        source: Source,
        os: Os,
        category: Category,
        action: impl Into<String>,
    ) -> Self {
        Self {
            schema: SCHEMA_ID.to_string(),
            ts: now_rfc3339(),
            lab: lab.into(),
            sample: sample.into(),
            source,
            os,
            category,
            action: action.into(),
            actor: Actor::default(),
            target: None,
            data: BTreeMap::new(),
            path_norm: None,
            tags: Vec::new(),
            attack: Vec::new(),
            seq: None,
        }
    }

    pub fn validate(&self) -> Result<(), EventError> {
        if self.schema != SCHEMA_ID {
            return Err(EventError::UnknownSchema(self.schema.clone()));
        }
        if self.lab.is_empty() {
            return Err(EventError::MissingField("lab"));
        }
        if self.sample.is_empty() {
            return Err(EventError::MissingField("sample"));
        }
        if self.action.is_empty() {
            return Err(EventError::MissingField("action"));
        }
        Ok(())
    }

    pub fn from_guest_bytes(raw: &[u8]) -> Result<Self, EventError> {
        if raw.len() > MAX_EVENT_BYTES {
            return Err(EventError::TooLarge { limit: MAX_EVENT_BYTES });
        }
        let event: Event = serde_json::from_slice(raw)?;
        event.validate()?;
        Ok(event)
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    pub fn attack(mut self, technique: impl Into<String>) -> Self {
        self.attack.push(technique.into());
        self
    }
}

fn now_rfc3339() -> String {
    use time::format_description::well_known::Rfc3339;
    time::OffsetDateTime::now_utc().format(&Rfc3339).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_keeps_required_fields() {
        let event = Event::new(
            "lab-7f3a",
            "sha256:9b1f",
            Source::Agent,
            Os::Windows,
            Category::Process,
            "create",
        );
        let raw = serde_json::to_vec(&event).unwrap();
        let parsed = Event::from_guest_bytes(&raw).unwrap();
        assert_eq!(parsed.lab, "lab-7f3a");
        assert_eq!(parsed.schema, SCHEMA_ID);
    }

    #[test]
    fn oversized_guest_message_is_rejected() {
        let raw = vec![b'x'; MAX_EVENT_BYTES + 1];
        assert!(matches!(Event::from_guest_bytes(&raw), Err(EventError::TooLarge { .. })));
    }
}
