use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IndicatorKind {
    Sha256,
    Md5,
    Domain,
    Ip,
    Url,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Indicator {
    pub kind: IndicatorKind,
    pub value: String,
}

impl Indicator {
    pub fn new(kind: IndicatorKind, value: impl Into<String>) -> Self {
        Self { kind, value: value.into() }
    }

    pub fn defanged(&self) -> String {
        match self.kind {
            IndicatorKind::Url => self.value.replacen("http", "hxxp", 1).replace('.', "[.]"),
            IndicatorKind::Domain | IndicatorKind::Ip => self.value.replace('.', "[.]"),
            _ => self.value.clone(),
        }
    }

    pub fn cache_key(&self) -> String {
        format!("{:?}:{}", self.kind, self.value).to_ascii_lowercase()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_are_defanged() {
        let ioc = Indicator::new(IndicatorKind::Url, "http://gate.example/a.php");
        assert_eq!(ioc.defanged(), "hxxp://gate[.]example/a[.]php");
    }
}
