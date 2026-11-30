use crate::args::Args;
use crate::exit;
use crate::manual;
use crate::run;
use anyhow::Result;
use is_terminal::IsTerminal;
use std::process::ExitCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Cli,
    Web,
    Help,
}

pub fn decide(args: &Args, interactive_terminal: bool) -> Mode {
    if args.web {
        return Mode::Web;
    }
    if args.has_action() {
        return Mode::Cli;
    }
    if args.any_flag_given() {
        return Mode::Cli;
    }
    if interactive_terminal {
        Mode::Help
    } else {
        Mode::Web
    }
}

pub fn dispatch(args: Args) -> Result<ExitCode> {
    let interactive = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
    match decide(&args, interactive) {
        Mode::Help => {
            print_short_help();
            Ok(exit::SUCCESS)
        }
        Mode::Web => run::web(args),
        Mode::Cli => run::cli(args),
    }
}

fn print_short_help() {
    println!("vivarium --sample=<path>            analyze a sample end to end");
    println!("vivarium --sample=<path> --triage   static analysis only");
    println!("vivarium --doctor                   check this host");
    println!("vivarium --web                      start the local web interface");
    println!("vivarium --help-all                 every flag");
    println!("vivarium --man=list                 manual topics");
    println!();
    println!("Double clicking this binary starts the web interface.");
    println!();
    print!("{}", manual::list());
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn parse(argv: &[&str]) -> Args {
        Args::parse_from(argv)
    }

    #[test]
    fn a_double_click_opens_the_web_interface() {
        let args = parse(&["vivarium"]);
        assert_eq!(decide(&args, false), Mode::Web);
    }

    #[test]
    fn a_bare_run_in_a_terminal_prints_help() {
        let args = parse(&["vivarium"]);
        assert_eq!(decide(&args, true), Mode::Help);
    }

    #[test]
    fn an_action_flag_always_wins() {
        let args = parse(&["vivarium", "--doctor"]);
        assert_eq!(decide(&args, false), Mode::Cli);
    }

    #[test]
    fn two_action_flags_are_rejected() {
        assert!(Args::try_parse_from(["vivarium", "--doctor", "--list-labs"]).is_err());
    }
}
