use std::time::Duration;

pub fn profiles() -> &'static [&'static str] {
    &["idle", "office-worker", "developer", "random"]
}

pub fn run(profile: &str, timeout_s: u32) -> anyhow::Result<()> {
    if !profiles().contains(&profile) {
        anyhow::bail!("unknown simulator profile: {profile}");
    }
    let _ = Duration::from_secs(timeout_s as u64);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_profiles_are_refused() {
        assert!(run("nope", 1).is_err());
    }
}
