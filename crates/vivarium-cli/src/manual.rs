pub const TOPICS: &[(&str, &str)] = &[
    ("quickstart", "First run, from --doctor to a finished report"),
    ("samples", "File types that are detected, and how --triage differs from a full run"),
    ("profiles", "Profile fields, templates, auto-selection rules, writing your own"),
    (
        "rules",
        "Installing rule packs from SigmaHQ and YARAhub, where they live, how matching works",
    ),
    ("images", "Building a base image, snapshots, aging an image so it looks used"),
    ("backends", "gVisor, Kata, Firecracker, KVM, Hyper-V, and when each is picked"),
    ("network", "The three modes, the fake services, allow lists, packet capture"),
    ("events", "Event schema, categories, fields, reading the NDJSON stream"),
    ("reports", "Formats, output locations, indicator export to STIX and MISP"),
    ("intel", "Sources, keys, caching, offline mirrors, what --upload really sends"),
    ("evasion", "What the tool does about sandbox checks, and what it cannot fix"),
    ("safety", "Trust zones, the rules that follow from them, operator guidance"),
    ("exitcodes", "Every exit code with its usual cause"),
    ("troubleshooting", "Guest will not boot, agent never connects, isolation self-test fails"),
];

pub fn list() -> String {
    let mut out = String::from("Manual topics\n\n");
    for (name, summary) in TOPICS {
        out.push_str(&format!("  {name:<16}{summary}\n"));
    }
    out.push_str("\nRead one with --man=<topic>\n");
    out
}

pub fn page(topic: &str) -> Option<String> {
    let entry = TOPICS.iter().find(|(name, _)| *name == topic)?;
    Some(format!(
        "{}\n\n{}\n\nThis page ships with the binary and needs no network.\n",
        entry.0, entry.1
    ))
}

pub fn examples() -> String {
    [
        "vivarium --sample=./invoice.exe",
        "vivarium --sample=./invoice.exe --profile=win10-re --timeout=300 --report=md,json",
        "vivarium --sample=./suspicious.elf --triage --yara=~/my-rules/",
        "vivarium --rules-sources",
        "vivarium --rules-install=sigmahq",
        "vivarium --rules-install=yarahub",
        "vivarium --rules-list",
        "vivarium --new-profile=win10-re",
        "vivarium --sample=./sample.dll --entry=ServiceMain --sample-args=\"-k test\" --shell",
        "vivarium --sample=./x.elf --watch --json",
        "vivarium --sample=./client-case.exe --offline --no-intel --net=isolated",
        "vivarium --up=win10-re",
        "vivarium --shell --lab=lab-7f3a",
        "vivarium --down=lab-7f3a",
        "vivarium --doctor",
        "vivarium --build-image=win10-re",
        "vivarium --web --no-browser --port=8777",
    ]
    .join("\n")
}
