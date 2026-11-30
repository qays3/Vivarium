mod hashes;
mod kind;
mod report;

pub use hashes::Hashes;
pub use kind::{detect_kind, SampleKind};
pub use report::{triage_file, TriageError, TriageReport};
