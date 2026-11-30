use crate::model::ProfileError;
use std::path::Path;

pub struct Template {
    pub name: &'static str,
    pub summary: &'static str,
    pub yaml: &'static str,
}

const WIN10_RE: &str = r#"name: win10-re
description: Windows 10 analysis lab with reverse engineering tooling
os: windows
backend: auto
resources:
  cpus: 4
  memory_mb: 6144
  disk_gb: 60
network:
  mode: isolated
  services: [dns, http, https, smtp, ftp, catchall]
  tls_intercept: true
monitors:
  network: true
  process: true
  file: true
  registry: true
  persistence_diff: true
  memory_dump_on_exit: true
simulator:
  profile: office-worker
  duration_s: 120
tools: [capa, floss, pe-sieve, tshark, cdb]
timeouts:
  run_s: 300
  boot_s: 90
snapshot: clean-baseline
"#;

const WIN10_OFFICE: &str = r#"name: win10-office
description: Windows 10 lab with Office installed, for macro and document samples
os: windows
backend: auto
resources:
  cpus: 4
  memory_mb: 8192
  disk_gb: 80
network:
  mode: isolated
  services: [dns, http, https, smtp, catchall]
  tls_intercept: true
monitors:
  network: true
  process: true
  file: true
  registry: true
  persistence_diff: true
simulator:
  profile: office-worker
  duration_s: 180
tools: [oletools, capa, floss, tshark]
timeouts:
  run_s: 420
  boot_s: 120
snapshot: clean-baseline
"#;

const LINUX_ELF: &str = r#"name: linux-elf
description: Fast Linux container lab for ELF samples
os: linux
backend: gvisor
resources: { cpus: 2, memory_mb: 2048 }
network: { mode: isolated, services: [dns, http, https, catchall], tls_intercept: true }
monitors: { network: true, process: true, file: true, syscalls: true }
tools: [radare2, strace, ltrace, tshark, capa]
timeouts: { run_s: 180, boot_s: 20 }
"#;

const LINUX_SCRIPT: &str = r#"name: linux-script
description: Linux container lab for shell, Python and Perl samples
os: linux
backend: gvisor
resources: { cpus: 2, memory_mb: 1024 }
network: { mode: isolated, services: [dns, http, https, catchall], tls_intercept: true }
monitors: { network: true, process: true, file: true, syscalls: true }
tools: [strace, tshark]
timeouts: { run_s: 120, boot_s: 20 }
"#;

const ANDROID: &str = r#"name: android
description: Android emulator lab for APK samples
os: android
backend: kvm
resources: { cpus: 4, memory_mb: 4096, disk_gb: 16 }
network: { mode: isolated, services: [dns, http, https, catchall], tls_intercept: true }
monitors: { network: true, process: true, file: true }
tools: [jadx, apktool, frida-tools, adb]
timeouts: { run_s: 300, boot_s: 180 }
"#;

pub fn templates() -> &'static [Template] {
    &[
        Template {
            name: "win10-re",
            summary: "Windows lab with reverse engineering tools",
            yaml: WIN10_RE,
        },
        Template { name: "win10-office", summary: "Windows lab with Office", yaml: WIN10_OFFICE },
        Template {
            name: "linux-elf",
            summary: "Fast container lab for ELF samples",
            yaml: LINUX_ELF,
        },
        Template {
            name: "linux-script",
            summary: "Container lab for script samples",
            yaml: LINUX_SCRIPT,
        },
        Template { name: "android", summary: "Emulator lab for APK samples", yaml: ANDROID },
    ]
}

pub fn template(name: &str) -> Option<&'static Template> {
    templates().iter().find(|t| t.name == name)
}

pub fn write_template(
    dir: impl AsRef<Path>,
    name: &str,
) -> Result<std::path::PathBuf, ProfileError> {
    let template = template(name).ok_or_else(|| ProfileError::NotFound(name.to_string()))?;
    let dir = dir.as_ref();
    std::fs::create_dir_all(dir)?;
    let path = dir.join(format!("{name}.yaml"));
    if path.exists() {
        return Err(ProfileError::Invalid {
            name: name.to_string(),
            reason: "a profile with that name already exists".into(),
        });
    }
    std::fs::write(&path, template.yaml)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_parses_as_a_profile() {
        for template in templates() {
            let profile: crate::model::Profile = serde_yaml::from_str(template.yaml).unwrap();
            profile.validate().unwrap();
            assert_eq!(profile.name, template.name);
        }
    }

    #[test]
    fn an_unknown_template_is_refused() {
        assert!(template("nope").is_none());
    }
}
