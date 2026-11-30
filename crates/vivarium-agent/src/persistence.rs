#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistenceItem {
    pub location: String,
    pub name: String,
    pub value: String,
}

pub fn locations() -> Vec<&'static str> {
    if cfg!(windows) {
        vec![
            "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
            "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
            "services",
            "scheduled-tasks",
            "startup-folder",
            "wmi-subscriptions",
        ]
    } else {
        vec!["cron", "systemd-units", "rc.local", "shell-profiles", "ld-preload", "ssh-keys"]
    }
}

#[allow(dead_code)]
pub fn diff(before: &[PersistenceItem], after: &[PersistenceItem]) -> Vec<PersistenceItem> {
    after.iter().filter(|item| !before.contains(item)).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_new_entries_are_reported() {
        let item = |name: &str| PersistenceItem {
            location: "run".into(),
            name: name.into(),
            value: "x.dll".into(),
        };
        let added = diff(&[item("a")], &[item("a"), item("b")]);
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].name, "b");
    }
}
