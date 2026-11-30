#![allow(dead_code)]

use std::process::ExitCode;

pub const SUCCESS: ExitCode = ExitCode::SUCCESS;
pub const GENERIC: ExitCode = ExitCode::FAILURE;

pub fn usage() -> ExitCode {
    ExitCode::from(2)
}

pub fn prerequisites() -> ExitCode {
    ExitCode::from(3)
}

pub fn lab_failure() -> ExitCode {
    ExitCode::from(4)
}

pub fn sample_timeout() -> ExitCode {
    ExitCode::from(5)
}

pub fn isolation_failed() -> ExitCode {
    ExitCode::from(6)
}

pub fn web_bind_failed() -> ExitCode {
    ExitCode::from(7)
}

pub fn explain(code: &str) -> Option<&'static str> {
    Some(match code {
        "0" => "success",
        "1" => "generic error",
        "2" => "usage error, including two action flags in one invocation",
        "3" => "host prerequisites missing, run --doctor",
        "4" => "lab failure during create, boot or revert",
        "5" => "the sample timeout was reached with the run incomplete",
        "6" => "the isolation check failed, the guest could reach the LAN or the internet",
        "7" => "the web interface could not bind the requested address or port",
        _ => return None,
    })
}
