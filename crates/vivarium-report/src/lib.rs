mod model;
mod render;

pub use model::{Artifact, ArtifactKind, EvasionFinding, Report, ReportError, Verdict};
pub use render::{render_json, render_markdown, render_stix};
