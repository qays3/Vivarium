use rand::Rng;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionToken(String);

impl SessionToken {
    pub fn mint() -> Self {
        let mut bytes = [0u8; 24];
        rand::thread_rng().fill(&mut bytes);
        Self(bytes.iter().map(|b| format!("{b:02x}")).collect())
    }

    pub fn fixed(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn matches(&self, presented: &str) -> bool {
        let expected = self.0.as_bytes();
        let got = presented.as_bytes();
        if expected.len() != got.len() {
            return false;
        }
        expected.iter().zip(got).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0
    }
}

#[allow(dead_code)]
pub fn origin_is_local(origin: &str, bound: &str) -> bool {
    let allowed = [
        format!("http://{bound}"),
        format!("https://{bound}"),
        format!("http://localhost:{}", bound.rsplit(':').next().unwrap_or_default()),
        format!("http://127.0.0.1:{}", bound.rsplit(':').next().unwrap_or_default()),
    ];
    allowed.iter().any(|a| a == origin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrong_token_never_matches() {
        let token = SessionToken::mint();
        assert!(!token.matches("deadbeef"));
        assert!(token.matches(token.as_str()));
    }

    #[test]
    fn foreign_origins_are_rejected() {
        assert!(origin_is_local("http://127.0.0.1:8777", "127.0.0.1:8777"));
        assert!(!origin_is_local("http://evil.example", "127.0.0.1:8777"));
    }
}
