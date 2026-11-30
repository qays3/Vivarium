use vivarium_triage::SampleKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    pub profile: &'static str,
    pub execute: bool,
}

pub fn auto_select(kind: SampleKind) -> Selection {
    match kind {
        SampleKind::PeExecutable
        | SampleKind::PeDll
        | SampleKind::PeDriver
        | SampleKind::DotNet => Selection { profile: "win10-re", execute: true },
        SampleKind::Ooxml | SampleKind::Ole => Selection { profile: "win10-office", execute: true },
        SampleKind::Elf => Selection { profile: "linux-elf", execute: true },
        SampleKind::Script => Selection { profile: "linux-script", execute: true },
        SampleKind::Apk => Selection { profile: "android", execute: true },
        SampleKind::MachO | SampleKind::Shellcode | SampleKind::Archive | SampleKind::Unknown => {
            Selection { profile: "triage", execute: false }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pe_goes_to_a_windows_profile() {
        assert_eq!(auto_select(SampleKind::PeExecutable).profile, "win10-re");
    }

    #[test]
    fn unknown_is_never_executed() {
        assert!(!auto_select(SampleKind::Unknown).execute);
    }
}
