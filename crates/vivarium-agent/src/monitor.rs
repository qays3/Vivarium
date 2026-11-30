use crate::channel::{ChannelError, Link};

pub fn available() -> Vec<&'static str> {
    let mut sources = Vec::new();
    if cfg!(windows) {
        sources.push("etw-process");
        sources.push("etw-file");
        sources.push("etw-registry");
        sources.push("etw-network");
    }
    if cfg!(target_os = "linux") {
        sources.push("ebpf-exec");
        sources.push("ebpf-file");
        sources.push("ebpf-connect");
    }
    sources.push("persistence-diff");
    sources
}

pub fn start(link: &mut Link) -> Result<(), ChannelError> {
    let _ = link;
    Ok(())
}
