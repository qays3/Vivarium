mod args;
mod exit;
mod launch;
mod manual;
mod run;

use clap::Parser;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = args::Args::parse();
    init_tracing(args.quiet);
    match launch::dispatch(args) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("vivarium: {err:#}");
            exit::GENERIC
        }
    }
}

fn init_tracing(quiet: bool) {
    let level = if quiet { "error" } else { "info" };
    let filter = std::env::var("VIVARIUM_LOG").unwrap_or_else(|_| level.to_string());
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .without_time()
        .try_init();
}
