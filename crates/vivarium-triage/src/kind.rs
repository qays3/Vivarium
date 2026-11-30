use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SampleKind {
    PeExecutable,
    PeDll,
    PeDriver,
    DotNet,
    Elf,
    MachO,
    Apk,
    Ooxml,
    Ole,
    Archive,
    Script,
    Shellcode,
    Unknown,
}

impl SampleKind {
    pub fn needs_windows_guest(self) -> bool {
        matches!(
            self,
            Self::PeExecutable
                | Self::PeDll
                | Self::PeDriver
                | Self::DotNet
                | Self::Ooxml
                | Self::Ole
        )
    }

    pub fn is_executable(self) -> bool {
        !matches!(self, Self::Unknown | Self::Archive)
    }
}

pub fn detect_kind(bytes: &[u8], name_hint: Option<&str>) -> SampleKind {
    if bytes.len() < 4 {
        return SampleKind::Unknown;
    }
    if bytes.starts_with(b"MZ") {
        return classify_pe(bytes);
    }
    if bytes.starts_with(&[0x7f, b'E', b'L', b'F']) {
        return SampleKind::Elf;
    }
    if bytes.starts_with(&[0xcf, 0xfa, 0xed, 0xfe]) || bytes.starts_with(&[0xfe, 0xed, 0xfa, 0xcf])
    {
        return SampleKind::MachO;
    }
    if bytes.starts_with(&[0xd0, 0xcf, 0x11, 0xe0]) {
        return SampleKind::Ole;
    }
    if bytes.starts_with(b"PK") {
        return classify_zip(bytes, name_hint);
    }
    if looks_like_script(bytes, name_hint) {
        return SampleKind::Script;
    }
    SampleKind::Unknown
}

fn classify_pe(bytes: &[u8]) -> SampleKind {
    match goblin::pe::PE::parse(bytes) {
        Ok(pe) => {
            if pe.header.coff_header.characteristics & 0x2000 != 0 {
                if pe.header.optional_header.map(|o| o.windows_fields.subsystem) == Some(1) {
                    SampleKind::PeDriver
                } else {
                    SampleKind::PeDll
                }
            } else if has_clr(&pe) {
                SampleKind::DotNet
            } else {
                SampleKind::PeExecutable
            }
        }
        Err(_) => SampleKind::PeExecutable,
    }
}

fn has_clr(pe: &goblin::pe::PE<'_>) -> bool {
    pe.header
        .optional_header
        .and_then(|o| o.data_directories.get_clr_runtime_header().map(|d| d.size > 0))
        .unwrap_or(false)
}

fn classify_zip(bytes: &[u8], name_hint: Option<&str>) -> SampleKind {
    let window = &bytes[..bytes.len().min(16 * 1024)];
    let text = String::from_utf8_lossy(window);
    if text.contains("AndroidManifest.xml") || name_hint.is_some_and(|n| n.ends_with(".apk")) {
        return SampleKind::Apk;
    }
    if text.contains("word/") || text.contains("xl/") || text.contains("ppt/") {
        return SampleKind::Ooxml;
    }
    SampleKind::Archive
}

fn looks_like_script(bytes: &[u8], name_hint: Option<&str>) -> bool {
    if bytes.starts_with(b"#!") {
        return true;
    }
    let exts = [".ps1", ".vbs", ".js", ".bat", ".cmd", ".sh", ".py", ".pl", ".lnk"];
    if name_hint.is_some_and(|n| exts.iter().any(|e| n.to_ascii_lowercase().ends_with(e))) {
        return true;
    }
    let window = &bytes[..bytes.len().min(4096)];
    window.iter().all(|b| *b == b'\n' || *b == b'\r' || *b == b'\t' || (0x20..0x7f).contains(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elf_magic_is_detected() {
        assert_eq!(detect_kind(&[0x7f, b'E', b'L', b'F', 2, 1, 1, 0], None), SampleKind::Elf);
    }

    #[test]
    fn text_without_magic_is_a_script() {
        assert_eq!(detect_kind(b"Write-Host hello", Some("a.ps1")), SampleKind::Script);
    }

    #[test]
    fn short_input_is_unknown() {
        assert_eq!(detect_kind(b"MZ", None), SampleKind::Unknown);
    }
}
