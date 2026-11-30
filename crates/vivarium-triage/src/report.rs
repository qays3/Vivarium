use crate::hashes::Hashes;
use crate::kind::{detect_kind, SampleKind};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum TriageError {
    #[error("cannot read the sample: {0}")]
    Io(#[from] std::io::Error),
    #[error("sample is empty")]
    Empty,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriageReport {
    pub name: String,
    pub size: u64,
    pub kind: SampleKind,
    pub hashes: Hashes,
    pub entropy: f64,
    pub yara_hits: Vec<String>,
    pub strings_sampled: usize,
}

impl TriageReport {
    pub fn sample_id(&self) -> String {
        self.hashes.sample_id()
    }
}

pub fn triage_file(path: impl AsRef<Path>) -> Result<TriageReport, TriageError> {
    let path = path.as_ref();
    let bytes = std::fs::read(path)?;
    if bytes.is_empty() {
        return Err(TriageError::Empty);
    }
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    Ok(TriageReport {
        size: bytes.len() as u64,
        kind: detect_kind(&bytes, Some(&name)),
        hashes: Hashes::of(&bytes),
        entropy: shannon_entropy(&bytes),
        yara_hits: Vec::new(),
        strings_sampled: 0,
        name,
    })
}

pub fn shannon_entropy(bytes: &[u8]) -> f64 {
    let mut counts = [0u64; 256];
    for b in bytes {
        counts[*b as usize] += 1;
    }
    let len = bytes.len() as f64;
    counts
        .iter()
        .filter(|c| **c > 0)
        .map(|c| {
            let p = *c as f64 / len;
            -p * p.log2()
        })
        .sum()
}
