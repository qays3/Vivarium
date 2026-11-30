use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseRule {
    pub matches: String,
    pub status: u16,
    pub content_type: String,
    pub body: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuleSet {
    #[serde(default)]
    pub dns_nxdomain: Vec<String>,
    #[serde(default)]
    pub dns_static: Vec<(String, String)>,
    #[serde(default)]
    pub http: Vec<ResponseRule>,
}

impl RuleSet {
    pub fn http_for(&self, path: &str) -> Option<&ResponseRule> {
        self.http.iter().find(|rule| path.starts_with(&rule.matches))
    }

    pub fn is_nxdomain(&self, host: &str) -> bool {
        self.dns_nxdomain.iter().any(|h| h == host)
    }
}
