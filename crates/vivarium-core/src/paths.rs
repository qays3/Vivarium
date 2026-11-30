use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Paths {
    pub workdir: PathBuf,
}

impl Paths {
    pub fn new(workdir: impl Into<PathBuf>) -> Self {
        Self { workdir: workdir.into() }
    }

    pub fn default_workdir() -> PathBuf {
        if cfg!(windows) {
            std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join("vivarium")
        } else {
            std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
                .unwrap_or_else(|| PathBuf::from("."))
                .join("vivarium")
        }
    }

    pub fn default_config_file() -> PathBuf {
        if cfg!(windows) {
            std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join("vivarium")
                .join("config.toml")
        } else {
            std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
                .unwrap_or_else(|| PathBuf::from("."))
                .join("vivarium")
                .join("config.toml")
        }
    }

    pub fn jobs(&self) -> PathBuf {
        self.workdir.join("jobs")
    }

    pub fn job(&self, id: &str) -> PathBuf {
        self.jobs().join(id)
    }

    pub fn events(&self, job: &str) -> PathBuf {
        self.job(job).join("events.ndjson")
    }

    pub fn artifacts(&self, job: &str) -> PathBuf {
        self.job(job).join("artifacts")
    }

    pub fn blobs(&self) -> PathBuf {
        self.workdir.join("blobs")
    }

    pub fn state_db(&self) -> PathBuf {
        self.workdir.join("state.sqlite")
    }

    pub fn profiles(&self) -> PathBuf {
        self.workdir.join("profiles")
    }

    pub fn rules(&self) -> PathBuf {
        self.workdir.join("rules")
    }

    pub fn ensure(&self) -> std::io::Result<()> {
        for dir in [self.workdir.clone(), self.jobs(), self.blobs(), self.profiles(), self.rules()]
        {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }
}
