use crate::model::{Report, ReportError};
use std::fmt::Write;

pub fn render_json(report: &Report) -> Result<String, ReportError> {
    Ok(serde_json::to_string_pretty(report)?)
}

pub fn render_markdown(report: &Report) -> Result<String, ReportError> {
    let mut out = String::new();
    writeln!(out, "# Vivarium report {}", report.job).ok();
    writeln!(out).ok();
    writeln!(out, "| Field | Value |").ok();
    writeln!(out, "|---|---|").ok();
    writeln!(out, "| Sample | `{}` |", report.triage.name).ok();
    writeln!(out, "| SHA-256 | `{}` |", report.triage.hashes.sha256).ok();
    writeln!(out, "| Kind | {:?} |", report.triage.kind).ok();
    writeln!(out, "| Profile | {} |", report.profile).ok();
    writeln!(out, "| Lab | {} |", report.lab).ok();
    writeln!(out, "| Verdict | {:?} |", report.verdict).ok();
    writeln!(out, "| Events | {} |", report.event_count).ok();
    writeln!(out).ok();

    if !report.attack.is_empty() {
        writeln!(out, "## ATT&CK techniques").ok();
        writeln!(out).ok();
        for technique in &report.attack {
            writeln!(out, "- {technique}").ok();
        }
        writeln!(out).ok();
    }

    if !report.indicators.is_empty() {
        writeln!(out, "## Indicators").ok();
        writeln!(out).ok();
        for indicator in &report.indicators {
            writeln!(out, "- {:?}: `{}`", indicator.kind, indicator.defanged()).ok();
        }
        writeln!(out).ok();
    }

    if !report.evasion_suspected.is_empty() {
        writeln!(out, "## Evasion suspected").ok();
        writeln!(out).ok();
        for finding in &report.evasion_suspected {
            writeln!(out, "- {}: {}", finding.check, finding.evidence).ok();
        }
        writeln!(out).ok();
    }

    if !report.artifacts.is_empty() {
        writeln!(out, "## Artifacts").ok();
        writeln!(out).ok();
        writeln!(out, "| Kind | Name | Bytes |").ok();
        writeln!(out, "|---|---|---|").ok();
        for artifact in &report.artifacts {
            writeln!(out, "| {:?} | `{}` | {} |", artifact.kind, artifact.name, artifact.bytes)
                .ok();
        }
    }
    Ok(out)
}

pub fn render_stix(report: &Report) -> Result<String, ReportError> {
    let objects: Vec<serde_json::Value> = report
        .indicators
        .iter()
        .map(|indicator| {
            serde_json::json!({
                "type": "indicator",
                "spec_version": "2.1",
                "name": indicator.value,
                "pattern_type": "stix",
                "valid_from": report.started_at,
            })
        })
        .collect();
    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "type": "bundle",
        "id": format!("bundle--{}", report.job),
        "objects": objects,
    }))?)
}
