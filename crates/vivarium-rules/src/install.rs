use crate::catalog::{Catalog, RuleSource};
use crate::store::{InstalledPack, RuleStore, RulesError};
use std::io::{Cursor, Read, Write};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct InstallOutcome {
    pub id: String,
    pub files: usize,
    pub bytes: u64,
}

pub async fn install(store: &RuleStore, id: &str) -> Result<InstallOutcome, RulesError> {
    let source = Catalog::find(id).ok_or_else(|| RulesError::UnknownSource(id.to_string()))?;
    store.ensure()?;
    let archive = fetch(source).await?;
    let dir = store.pack_dir(source);
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    std::fs::create_dir_all(&dir)?;
    let (files, bytes) = extract(source, &archive, &dir)?;
    if files == 0 {
        return Err(RulesError::Empty);
    }
    store.record(InstalledPack {
        id: source.id.to_string(),
        kind: source.kind,
        title: source.title.to_string(),
        home: source.home.to_string(),
        files,
        bytes,
        installed_at: now_rfc3339(),
    })?;
    Ok(InstallOutcome { id: source.id.to_string(), files, bytes })
}

pub async fn update_all(store: &RuleStore) -> Result<Vec<InstallOutcome>, RulesError> {
    let mut out = Vec::new();
    for pack in store.installed()? {
        out.push(install(store, &pack.id).await?);
    }
    Ok(out)
}

async fn fetch(source: &RuleSource) -> Result<Vec<u8>, RulesError> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("vivarium/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|err| RulesError::Download(err.to_string()))?;
    let response = client
        .get(source.archive)
        .send()
        .await
        .map_err(|err| RulesError::Download(err.to_string()))?;
    if !response.status().is_success() {
        return Err(RulesError::Download(format!(
            "{} answered {}",
            source.archive,
            response.status()
        )));
    }
    let bytes = response.bytes().await.map_err(|err| RulesError::Download(err.to_string()))?;
    Ok(bytes.to_vec())
}

fn extract(source: &RuleSource, archive: &[u8], dir: &Path) -> Result<(usize, u64), RulesError> {
    let mut zip = zip::ZipArchive::new(Cursor::new(archive))
        .map_err(|err| RulesError::Archive(err.to_string()))?;
    let mut files = 0usize;
    let mut total = 0u64;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(|err| RulesError::Archive(err.to_string()))?;
        if !entry.is_file() {
            continue;
        }
        let name = entry.name().to_string();
        if !source.keep(&name) {
            continue;
        }
        let relative = sanitize(&name, source.strip_prefix)
            .ok_or_else(|| RulesError::Archive(format!("refusing path {name}")))?;
        let target = dir.join(&relative);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut buffer = Vec::new();
        entry.read_to_end(&mut buffer)?;
        let mut file = std::fs::File::create(&target)?;
        file.write_all(&buffer)?;
        files += 1;
        total += buffer.len() as u64;
    }
    Ok((files, total))
}

fn sanitize(name: &str, strip_prefix: bool) -> Option<String> {
    let mut parts: Vec<&str> = name.split('/').collect();
    if strip_prefix && parts.len() > 1 {
        parts.remove(0);
    }
    if parts
        .iter()
        .any(|part| part.is_empty() || *part == "." || *part == ".." || part.contains('\\'))
    {
        return None;
    }
    if parts.iter().any(|part| part.contains(':')) {
        return None;
    }
    Some(parts.join("/"))
}

fn now_rfc3339() -> String {
    use time::format_description::well_known::Rfc3339;
    time::OffsetDateTime::now_utc().format(&Rfc3339).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traversal_is_refused() {
        assert!(sanitize("sigma-master/../../etc/passwd", true).is_none());
        assert!(sanitize("pack/..\\win.yar", false).is_none());
    }

    #[test]
    fn the_archive_root_is_stripped() {
        assert_eq!(
            sanitize("sigma-master/rules/windows/a.yml", true).unwrap(),
            "rules/windows/a.yml"
        );
        assert_eq!(sanitize("rule.yar", false).unwrap(), "rule.yar");
    }
}
