use crate::config::Config;
use crate::job::{Job, JobError, JobState, RunOptions};
use crate::paths::Paths;
use std::path::PathBuf;
use vivarium_net::{Gateway, GatewayConfig};
use vivarium_profile::{auto_select, NetworkMode, Profile};
use vivarium_report::{Report, Verdict};
use vivarium_triage::{triage_file, TriageReport};

pub struct Orchestrator {
    config: Config,
    paths: Paths,
    profiles_dir: PathBuf,
}

impl Orchestrator {
    pub fn new(config: Config, paths: Paths, profiles_dir: PathBuf) -> Self {
        Self { config, paths, profiles_dir }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    pub fn triage(&self, options: &RunOptions) -> Result<TriageReport, JobError> {
        Ok(triage_file(&options.sample)?)
    }

    pub fn resolve_profile(
        &self,
        options: &RunOptions,
        triage: &TriageReport,
    ) -> Result<Option<Profile>, JobError> {
        let name = match &options.profile {
            Some(explicit) => explicit.clone(),
            None => {
                let selection = auto_select(triage.kind);
                if !selection.execute {
                    return Ok(None);
                }
                selection.profile.to_string()
            }
        };
        Ok(Some(Profile::load_named(&self.profiles_dir, &name)?))
    }

    pub fn gateway_for(
        &self,
        profile: &Profile,
        options: &RunOptions,
    ) -> Result<Gateway, JobError> {
        let mode = options.net.unwrap_or(profile.network.mode);
        let services = profile
            .network
            .services
            .iter()
            .filter_map(|s| vivarium_net::ServiceKind::parse(s))
            .collect();
        let config = GatewayConfig {
            mode,
            services,
            allow: if options.allow.is_empty() {
                profile.network.allow.clone()
            } else {
                options.allow.clone()
            },
            tls_intercept: profile.network.tls_intercept,
            capture_to: self
                .config
                .network
                .capture
                .then(|| self.paths.workdir.join("capture.pcapng")),
            passthrough_acknowledged: options.passthrough_acknowledged,
            passthrough_allowed_by_config: self.config.safety.allow_passthrough,
            ..Default::default()
        };
        Ok(Gateway::new(config)?)
    }

    pub fn effective_timeout(&self, profile: Option<&Profile>, options: &RunOptions) -> u32 {
        let asked = options.timeout_s.or_else(|| profile.map(|p| p.timeouts.run_s)).unwrap_or(300);
        asked.min(self.config.safety.max_run_seconds)
    }

    pub fn run(&self, options: RunOptions) -> Result<Report, JobError> {
        self.paths.ensure()?;
        let mut job = Job::new(options.sample.to_string_lossy().to_string());
        job.advance(JobState::Triaging);

        let triage = self.triage(&options)?;
        job.sample = triage.sample_id();

        let profile =
            if options.triage_only { None } else { self.resolve_profile(&options, &triage)? };

        let Some(profile) = profile else {
            job.advance(JobState::StaticDone);
            job.advance(JobState::Reporting);
            let report = self.static_report(&job, triage);
            job.advance(JobState::Done);
            return Ok(report);
        };

        job.profile = Some(profile.name.clone());
        let _gateway = self.gateway_for(&profile, &options)?;
        let _timeout = self.effective_timeout(Some(&profile), &options);

        job.advance(JobState::LabCreating);
        let backend = profile.effective_backend(cfg!(windows));
        let driver = vivarium_backends::driver_for(backend)?;
        let spec = vivarium_backends::LabSpec {
            profile: profile.clone(),
            workdir: self.paths.workdir.clone(),
            snapshot: profile.snapshot.clone(),
            bridge: "vivarium-br0".into(),
        };
        let lab = driver.create(&spec)?;
        job.lab = Some(lab.id.clone());
        Ok(self.static_report(&job, triage))
    }

    fn static_report(&self, job: &Job, triage: TriageReport) -> Report {
        Report {
            job: job.id.clone(),
            lab: job.lab.clone().unwrap_or_default(),
            profile: job.profile.clone().unwrap_or_else(|| "triage".into()),
            started_at: job.created_at.clone(),
            finished_at: job.updated_at.clone(),
            verdict: verdict_from(&triage),
            event_count: 0,
            indicators: Vec::new(),
            intel: Vec::new(),
            artifacts: Vec::new(),
            evasion_suspected: Vec::new(),
            attack: Vec::new(),
            triage,
        }
    }

    pub fn default_network_mode(&self) -> NetworkMode {
        match self.config.network.default_mode.as_str() {
            "controlled" => NetworkMode::Controlled,
            "passthrough" => NetworkMode::Passthrough,
            _ => NetworkMode::Isolated,
        }
    }
}

fn verdict_from(triage: &TriageReport) -> Verdict {
    if !triage.yara_hits.is_empty() {
        Verdict::Suspicious
    } else {
        Verdict::Inconclusive
    }
}
