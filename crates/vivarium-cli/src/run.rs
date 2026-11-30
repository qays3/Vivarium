use crate::args::{Args, NetMode};
use crate::exit;
use crate::manual;
use anyhow::{anyhow, Result};
use std::net::IpAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use vivarium_core::{doctor, Config, Orchestrator, Paths, RunOptions};
use vivarium_profile::{NetworkMode, Profile};
use vivarium_web::{WebOptions, WebServer};

fn load(args: &Args) -> Result<(Config, Paths, PathBuf)> {
    let config_path = args.config.clone().unwrap_or_else(Paths::default_config_file);
    let config = Config::load(&config_path)?;
    let workdir = args
        .workdir
        .clone()
        .or_else(|| {
            (!config.general.workdir.is_empty()).then(|| PathBuf::from(&config.general.workdir))
        })
        .unwrap_or_else(Paths::default_workdir);
    let paths = Paths::new(workdir);
    let profiles = if PathBuf::from("profiles").is_dir() {
        PathBuf::from("profiles")
    } else {
        paths.profiles()
    };
    Ok((config, paths, profiles))
}

pub fn cli(args: Args) -> Result<ExitCode> {
    if let Some(code) = args.explain.as_deref() {
        return match exit::explain(code) {
            Some(text) => {
                println!("{code}: {text}");
                Ok(exit::SUCCESS)
            }
            None => {
                eprintln!("unknown exit code: {code}");
                Ok(exit::usage())
            }
        };
    }
    if args.examples {
        println!("{}", manual::examples());
        return Ok(exit::SUCCESS);
    }
    if let Some(topic) = args.man.as_deref() {
        if topic == "list" || topic == "all" {
            print!("{}", manual::list());
            return Ok(exit::SUCCESS);
        }
        return match manual::page(topic) {
            Some(page) => {
                print!("{page}");
                Ok(exit::SUCCESS)
            }
            None => {
                eprintln!("unknown topic: {topic}");
                print!("{}", manual::list());
                Ok(exit::usage())
            }
        };
    }

    let (config, paths, profiles_dir) = load(&args)?;

    if args.doctor {
        let report = doctor();
        if args.json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            for check in &report.checks {
                println!("{:<24} {:?}  {}", check.name, check.status, check.detail);
            }
        }
        return Ok(if report.ready() { exit::SUCCESS } else { exit::prerequisites() });
    }

    if args.rules_sources {
        for source in vivarium_rules::Catalog::all() {
            println!(
                "{:<18}{:<6}{}",
                source.id,
                format!("{:?}", source.kind).to_lowercase(),
                source.title
            );
            println!("{:<24}{}", "", source.home);
            println!("{:<24}{}", "", source.license_note);
        }
        return Ok(exit::SUCCESS);
    }

    if args.rules_list {
        let store = vivarium_rules::RuleStore::new(paths.rules());
        let packs = store.installed()?;
        if packs.is_empty() {
            println!("no rule packs installed, see --rules-sources");
        }
        for pack in packs {
            println!(
                "{:<18}{:<8}{:>7} files  {}",
                pack.id,
                format!("{:?}", pack.kind).to_lowercase(),
                pack.files,
                pack.installed_at
            );
        }
        return Ok(exit::SUCCESS);
    }

    if let Some(id) = args.rules_install.as_deref() {
        let store = vivarium_rules::RuleStore::new(paths.rules());
        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
        let outcome = runtime.block_on(vivarium_rules::install(&store, id))?;
        println!("installed {} with {} rule files", outcome.id, outcome.files);
        return Ok(exit::SUCCESS);
    }

    if args.rules_update {
        let store = vivarium_rules::RuleStore::new(paths.rules());
        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
        let outcomes = runtime.block_on(vivarium_rules::update_all(&store))?;
        if outcomes.is_empty() {
            println!("nothing installed to update");
        }
        for outcome in outcomes {
            println!("updated {} with {} rule files", outcome.id, outcome.files);
        }
        return Ok(exit::SUCCESS);
    }

    if let Some(id) = args.rules_remove.as_deref() {
        let store = vivarium_rules::RuleStore::new(paths.rules());
        store.forget(id)?;
        println!("removed {id}");
        return Ok(exit::SUCCESS);
    }

    if let Some(name) = args.new_profile.as_deref() {
        let path = vivarium_profile::write_template(&profiles_dir, name)?;
        println!("{}", path.display());
        return Ok(exit::SUCCESS);
    }

    if args.list_profiles {
        let installed = vivarium_core::list_profiles(&profiles_dir).unwrap_or_default();
        if installed.is_empty() {
            println!("no profiles yet, create one from a template with --new-profile=<name>");
            for template in vivarium_profile::templates() {
                println!("{:<16}{}", template.name, template.summary);
            }
        }
        for name in installed {
            println!("{name}");
        }
        return Ok(exit::SUCCESS);
    }

    if let Some(name) = args.show_profile.as_deref() {
        let profile = Profile::load_named(&profiles_dir, name)?;
        println!("{}", serde_json::to_string_pretty(&profile)?);
        return Ok(exit::SUCCESS);
    }

    if let Some(sample) = args.sample.clone() {
        let orchestrator = Orchestrator::new(config, paths, profiles_dir);
        let mut options = RunOptions::new(sample);
        options.profile = args.profile.clone();
        options.triage_only = args.triage;
        options.shell = args.shell;
        options.timeout_s = args.timeout;
        options.sample_args = args.sample_args.clone();
        options.entry = args.entry.clone();
        options.yara_dir = args.yara.clone();
        options.net = args.net.map(net_mode);
        options.allow = args.allow.clone();
        options.intel = if args.no_intel {
            Some(false)
        } else if args.intel {
            Some(true)
        } else {
            None
        };
        options.offline = args.offline;
        options.upload = args.upload;
        options.keep = args.keep;
        options.out = args.out.clone();
        options.lab = args.lab.clone();
        options.passthrough_acknowledged = args.i_understand_the_risk;
        if !args.report.is_empty() {
            options.reports = args.report.clone();
        }

        let report = orchestrator.run(options)?;
        if args.json {
            println!("{}", vivarium_report::render_json(&report)?);
        } else {
            print!("{}", vivarium_report::render_markdown(&report)?);
        }
        return Ok(exit::SUCCESS);
    }

    Err(anyhow!("no action flag was given, see --help"))
}

pub fn web(args: Args) -> Result<ExitCode> {
    let (config, paths, profiles_dir) = load(&args)?;
    let bind: IpAddr = match args.bind.as_deref() {
        Some(value) => value.parse()?,
        None => config.web.bind,
    };
    let options = WebOptions {
        bind,
        port: args.port.unwrap_or(config.web.port),
        open_browser: !args.no_browser && config.web.open_browser,
        read_only: args.read_only || config.web.read_only,
        expose_acknowledged: args.expose,
        expose_allowed_by_config: config.safety.allow_expose_web,
        token: args.token.clone(),
    };
    let orchestrator = Arc::new(Orchestrator::new(config, paths, profiles_dir));
    let server = match WebServer::new(orchestrator, options) {
        Ok(server) => server,
        Err(err) => {
            eprintln!("vivarium: {err}");
            return Ok(exit::web_bind_failed());
        }
    };
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
    match runtime.block_on(server.serve()) {
        Ok(()) => Ok(exit::SUCCESS),
        Err(err) => {
            eprintln!("vivarium: {err}");
            Ok(exit::web_bind_failed())
        }
    }
}

fn net_mode(mode: NetMode) -> NetworkMode {
    match mode {
        NetMode::Isolated => NetworkMode::Isolated,
        NetMode::Controlled => NetworkMode::Controlled,
        NetMode::Passthrough => NetworkMode::Passthrough,
    }
}
