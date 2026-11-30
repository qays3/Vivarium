use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceKind {
    Sigma,
    Yara,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleSource {
    pub id: &'static str,
    pub kind: SourceKind,
    pub title: &'static str,
    pub home: &'static str,
    pub archive: &'static str,
    pub license_note: &'static str,
    pub strip_prefix: bool,
}

pub struct Catalog;

impl Catalog {
    pub fn all() -> &'static [RuleSource] {
        &[
            RuleSource {
                id: "sigmahq",
                kind: SourceKind::Sigma,
                title: "SigmaHQ core rule set",
                home: "https://github.com/SigmaHQ/sigma",
                archive: "https://codeload.github.com/SigmaHQ/sigma/zip/refs/heads/master",
                license_note: "Detection Rule License, see the repository",
                strip_prefix: true,
            },
            RuleSource {
                id: "sigmahq-emerging",
                kind: SourceKind::Sigma,
                title: "SigmaHQ emerging threats",
                home: "https://github.com/SigmaHQ/sigma",
                archive: "https://codeload.github.com/SigmaHQ/sigma/zip/refs/heads/master",
                license_note: "Detection Rule License, see the repository",
                strip_prefix: true,
            },
            RuleSource {
                id: "yarahub",
                kind: SourceKind::Yara,
                title: "YARAhub public rules from abuse.ch",
                home: "https://yaraify.abuse.ch/yarahub/",
                archive: "https://yaraify-api.abuse.ch/download/yaraify-rules.zip",
                license_note: "TLP:WHITE rules only, fair use, see abuse.ch terms",
                strip_prefix: false,
            },
        ]
    }

    pub fn find(id: &str) -> Option<&'static RuleSource> {
        Self::all().iter().find(|source| source.id == id)
    }

    pub fn ids() -> Vec<&'static str> {
        Self::all().iter().map(|source| source.id).collect()
    }
}

impl RuleSource {
    pub fn subdir(&self) -> &'static str {
        match self.kind {
            SourceKind::Sigma => "sigma",
            SourceKind::Yara => "yara",
        }
    }

    pub fn keep(&self, path: &str) -> bool {
        let lower = path.to_ascii_lowercase();
        match self.kind {
            SourceKind::Sigma => {
                let in_scope = if self.id == "sigmahq-emerging" {
                    lower.contains("/rules-emerging-threats/")
                } else {
                    lower.contains("/rules/")
                };
                in_scope && (lower.ends_with(".yml") || lower.ends_with(".yaml"))
            }
            SourceKind::Yara => lower.ends_with(".yar") || lower.ends_with(".yara"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sigma_only_keeps_rule_yaml() {
        let source = Catalog::find("sigmahq").unwrap();
        assert!(source.keep("sigma-master/rules/windows/process_creation/x.yml"));
        assert!(!source.keep("sigma-master/tests/test_rules.py"));
        assert!(!source.keep("sigma-master/rules-emerging-threats/y.yml"));
    }

    #[test]
    fn emerging_set_takes_the_other_tree() {
        let source = Catalog::find("sigmahq-emerging").unwrap();
        assert!(source.keep("sigma-master/rules-emerging-threats/2026/y.yml"));
        assert!(!source.keep("sigma-master/rules/windows/x.yml"));
    }

    #[test]
    fn yara_keeps_rule_files_only() {
        let source = Catalog::find("yarahub").unwrap();
        assert!(source.keep("pack/rule.yar"));
        assert!(!source.keep("pack/readme.txt"));
    }
}
