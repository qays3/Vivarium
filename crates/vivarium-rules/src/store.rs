use crate::catalog::{Catalog, RuleSource, SourceKind};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum RulesError {
    #[error("unknown rule source: {0}")]
    UnknownSource(String),
    #[error("rule pack {0} is not installed")]
    NotInstalled(String),
    #[error("download failed: {0}")]
    Download(String),
    #[error("archive is not readable: {0}")]
    Archive(String),
    #[error("the archive held no rule files for this source")]
    Empty,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledPack {
    pub id: String,
    pub kind: SourceKind,
    pub title: String,
    pub home: String,
    pub files: usize,
    pub bytes: u64,
    pub installed_at: String,
}

pub struct RuleStore {
    root: PathBuf,
}

impl RuleStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn pack_dir(&self, source: &RuleSource) -> PathBuf {
        self.root.join(source.subdir()).join(source.id)
    }

    pub fn index_path(&self) -> PathBuf {
        self.root.join("installed.json")
    }

    pub fn ensure(&self) -> Result<(), RulesError> {
        std::fs::create_dir_all(self.root.join("sigma"))?;
        std::fs::create_dir_all(self.root.join("yara"))?;
        Ok(())
    }

    pub fn installed(&self) -> Result<Vec<InstalledPack>, RulesError> {
        let path = self.index_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        Ok(serde_json::from_str(&std::fs::read_to_string(path)?)?)
    }

    pub fn record(&self, pack: InstalledPack) -> Result<(), RulesError> {
        let mut packs = self.installed()?;
        packs.retain(|existing| existing.id != pack.id);
        packs.push(pack);
        packs.sort_by(|a, b| a.id.cmp(&b.id));
        self.ensure()?;
        std::fs::write(self.index_path(), serde_json::to_string_pretty(&packs)?)?;
        Ok(())
    }

    pub fn forget(&self, id: &str) -> Result<(), RulesError> {
        let source = Catalog::find(id).ok_or_else(|| RulesError::UnknownSource(id.to_string()))?;
        let dir = self.pack_dir(source);
        if !dir.exists() {
            return Err(RulesError::NotInstalled(id.to_string()));
        }
        std::fs::remove_dir_all(dir)?;
        let mut packs = self.installed()?;
        packs.retain(|existing| existing.id != id);
        std::fs::write(self.index_path(), serde_json::to_string_pretty(&packs)?)?;
        Ok(())
    }

    pub fn paths_for(&self, kind: SourceKind) -> Result<Vec<PathBuf>, RulesError> {
        let sub = match kind {
            SourceKind::Sigma => "sigma",
            SourceKind::Yara => "yara",
        };
        let dir = self.root.join(sub);
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir)? {
            out.push(entry?.path());
        }
        out.sort();
        Ok(out)
    }
}
