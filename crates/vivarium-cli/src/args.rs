use clap::{ArgGroup, Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "lowercase")]
pub enum NetMode {
    Isolated,
    Controlled,
    Passthrough,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "lowercase")]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
    Powershell,
}

#[derive(Debug, Parser)]
#[command(
    name = "vivarium",
    about = "Malware analysis sandbox. Flags in a terminal, or a local web interface on a double click.",
    version,
    disable_help_flag = false
)]
#[command(group(
    ArgGroup::new("action")
        .multiple(false)
        .args([
            "sample", "web", "doctor", "up", "down", "list_labs", "snapshot", "revert",
            "build_image", "install_tools", "list_profiles", "show_profile", "new_profile",
            "pcap", "iocs", "timeline", "lookup", "intel_sync", "man", "examples", "explain",
            "completions", "help_all", "rules_install", "rules_update", "rules_list",
            "rules_remove", "rules_sources",
        ])
))]
pub struct Args {
    #[arg(short = 's', long, value_name = "PATH")]
    pub sample: Option<PathBuf>,

    #[arg(short = 'p', long, value_name = "NAME")]
    pub profile: Option<String>,

    #[arg(long)]
    pub triage: bool,

    #[arg(long)]
    pub shell: bool,

    #[arg(short = 't', long, value_name = "SECONDS")]
    pub timeout: Option<u32>,

    #[arg(long, value_name = "STRING")]
    pub sample_args: Option<String>,

    #[arg(long, value_name = "NAME")]
    pub entry: Option<String>,

    #[arg(long, value_name = "PATH")]
    pub yara: Option<PathBuf>,

    #[arg(long)]
    pub keep: bool,

    #[arg(short = 'l', long, value_name = "ID")]
    pub lab: Option<String>,

    #[arg(short = 'r', long, value_name = "FORMATS", value_delimiter = ',')]
    pub report: Vec<String>,

    #[arg(short = 'o', long, value_name = "PATH")]
    pub out: Option<PathBuf>,

    #[arg(short = 'w', long)]
    pub watch: bool,

    #[arg(long, value_name = "FORMATS", value_delimiter = ',')]
    pub iocs: Option<Vec<String>>,

    #[arg(long)]
    pub timeline: bool,

    #[arg(long, value_name = "PATH")]
    pub pcap: Option<PathBuf>,

    #[arg(long)]
    pub json: bool,

    #[arg(short = 'q', long)]
    pub quiet: bool,

    #[arg(long, overrides_with = "no_defang")]
    pub defang: bool,

    #[arg(long)]
    pub no_defang: bool,

    #[arg(short = 'n', long, value_enum, value_name = "MODE")]
    pub net: Option<NetMode>,

    #[arg(long, value_name = "LIST", value_delimiter = ',')]
    pub allow: Vec<String>,

    #[arg(long, value_name = "PATH")]
    pub net_rules: Option<PathBuf>,

    #[arg(long, overrides_with = "no_tls_intercept")]
    pub tls_intercept: bool,

    #[arg(long)]
    pub no_tls_intercept: bool,

    #[arg(long)]
    pub i_understand_the_risk: bool,

    #[arg(long, overrides_with = "no_intel")]
    pub intel: bool,

    #[arg(long)]
    pub no_intel: bool,

    #[arg(long)]
    pub offline: bool,

    #[arg(long)]
    pub upload: bool,

    #[arg(long, value_name = "INDICATOR")]
    pub lookup: Option<String>,

    #[arg(long)]
    pub intel_sync: bool,

    #[arg(long, value_name = "PROFILE")]
    pub up: Option<String>,

    #[arg(long, value_name = "LAB")]
    pub down: Option<String>,

    #[arg(long)]
    pub list_labs: bool,

    #[arg(long, value_name = "NAME")]
    pub snapshot: Option<String>,

    #[arg(long, value_name = "NAME")]
    pub revert: Option<String>,

    #[arg(long, value_name = "PROFILE")]
    pub build_image: Option<String>,

    #[arg(long)]
    pub install_tools: bool,

    #[arg(long)]
    pub list_profiles: bool,

    #[arg(long, value_name = "NAME")]
    pub show_profile: Option<String>,

    #[arg(long, value_name = "NAME")]
    pub new_profile: Option<String>,

    #[arg(long, value_name = "SOURCE")]
    pub rules_install: Option<String>,

    #[arg(long)]
    pub rules_update: bool,

    #[arg(long)]
    pub rules_list: bool,

    #[arg(long, value_name = "SOURCE")]
    pub rules_remove: Option<String>,

    #[arg(long)]
    pub rules_sources: bool,

    #[arg(long)]
    pub web: bool,

    #[arg(long, value_name = "PORT")]
    pub port: Option<u16>,

    #[arg(long, value_name = "ADDRESS")]
    pub bind: Option<String>,

    #[arg(long)]
    pub no_browser: bool,

    #[arg(long, value_name = "STRING")]
    pub token: Option<String>,

    #[arg(long)]
    pub read_only: bool,

    #[arg(long)]
    pub expose: bool,

    #[arg(long)]
    pub help_all: bool,

    #[arg(long, value_name = "TOPIC", num_args = 0..=1, default_missing_value = "all")]
    pub man: Option<String>,

    #[arg(long)]
    pub examples: bool,

    #[arg(long, value_name = "CODE")]
    pub explain: Option<String>,

    #[arg(long, value_enum, value_name = "SHELL")]
    pub completions: Option<Shell>,

    #[arg(long)]
    pub doctor: bool,

    #[arg(short = 'c', long, value_name = "PATH")]
    pub config: Option<PathBuf>,

    #[arg(long, value_name = "PATH")]
    pub workdir: Option<PathBuf>,
}

impl Args {
    pub fn has_action(&self) -> bool {
        self.sample.is_some()
            || self.web
            || self.doctor
            || self.up.is_some()
            || self.down.is_some()
            || self.list_labs
            || self.snapshot.is_some()
            || self.revert.is_some()
            || self.build_image.is_some()
            || self.install_tools
            || self.list_profiles
            || self.show_profile.is_some()
            || self.new_profile.is_some()
            || self.rules_install.is_some()
            || self.rules_update
            || self.rules_list
            || self.rules_remove.is_some()
            || self.rules_sources
            || self.pcap.is_some()
            || self.iocs.is_some()
            || self.timeline
            || self.lookup.is_some()
            || self.intel_sync
            || self.man.is_some()
            || self.examples
            || self.explain.is_some()
            || self.completions.is_some()
            || self.help_all
    }

    pub fn any_flag_given(&self) -> bool {
        std::env::args_os().count() > 1
    }
}
