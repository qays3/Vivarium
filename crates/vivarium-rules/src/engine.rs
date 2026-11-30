use crate::catalog::SourceKind;
use crate::store::{RuleStore, RulesError};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleHit {
    pub rule: String,
    pub source: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Default)]
pub struct LoadReport {
    pub loaded: usize,
    pub skipped: usize,
}

pub struct YaraEngine {
    rules: yara_x::Rules,
    report: LoadReport,
}

impl YaraEngine {
    pub fn load(store: &RuleStore) -> Result<Self, RulesError> {
        let mut compiler = yara_x::Compiler::new();
        let mut report = LoadReport::default();
        for pack in store.paths_for(SourceKind::Yara)? {
            for file in walk(&pack, &["yar", "yara"]) {
                match std::fs::read_to_string(&file) {
                    Ok(text) => match compiler.add_source(text.as_str()) {
                        Ok(_) => report.loaded += 1,
                        Err(_) => report.skipped += 1,
                    },
                    Err(_) => report.skipped += 1,
                }
            }
        }
        Ok(Self { rules: compiler.build(), report })
    }

    pub fn report(&self) -> &LoadReport {
        &self.report
    }

    pub fn scan_bytes(&self, bytes: &[u8]) -> Result<Vec<RuleHit>, RulesError> {
        let mut scanner = yara_x::Scanner::new(&self.rules);
        let results = scanner.scan(bytes).map_err(|err| RulesError::Archive(err.to_string()))?;
        Ok(results
            .matching_rules()
            .map(|rule| RuleHit {
                rule: rule.identifier().to_string(),
                source: "yara".into(),
                tags: rule.tags().map(|tag| tag.identifier().to_string()).collect(),
            })
            .collect())
    }

    pub fn scan_file(&self, path: impl AsRef<Path>) -> Result<Vec<RuleHit>, RulesError> {
        self.scan_bytes(&std::fs::read(path)?)
    }
}

pub struct SigmaEngine {
    rules: Vec<(String, sigma_rust::Rule)>,
    report: LoadReport,
}

impl SigmaEngine {
    pub fn load(store: &RuleStore) -> Result<Self, RulesError> {
        let mut rules = Vec::new();
        let mut report = LoadReport::default();
        for pack in store.paths_for(SourceKind::Sigma)? {
            for file in walk(&pack, &["yml", "yaml"]) {
                let Ok(text) = std::fs::read_to_string(&file) else {
                    report.skipped += 1;
                    continue;
                };
                match sigma_rust::rule_from_yaml(&text) {
                    Ok(rule) => {
                        report.loaded += 1;
                        let name = file
                            .file_stem()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_default();
                        rules.push((name, rule));
                    }
                    Err(_) => report.skipped += 1,
                }
            }
        }
        Ok(Self { rules, report })
    }

    pub fn report(&self) -> &LoadReport {
        &self.report
    }

    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    pub fn match_event(&self, event_json: &str) -> Result<Vec<RuleHit>, RulesError> {
        let event = sigma_rust::event_from_json(event_json)
            .map_err(|err| RulesError::Archive(err.to_string()))?;
        Ok(self
            .rules
            .iter()
            .filter(|(_, rule)| rule.is_match(&event))
            .map(|(name, rule)| RuleHit {
                rule: rule.title.clone(),
                source: format!("sigma:{name}"),
                tags: rule.tags.clone().unwrap_or_default(),
            })
            .collect())
    }
}

fn walk(root: &Path, extensions: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| extensions.contains(&e))
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}
