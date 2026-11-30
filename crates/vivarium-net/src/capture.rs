use std::path::PathBuf;

pub trait CaptureSink: Send {
    fn write_packet(&mut self, bytes: &[u8]) -> std::io::Result<()>;
    fn finish(&mut self) -> std::io::Result<()>;
}

pub struct CaptureHandle {
    path: PathBuf,
    packets: u64,
}

impl CaptureHandle {
    pub fn start(path: PathBuf) -> std::io::Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        Ok(Self { path, packets: 0 })
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn packets(&self) -> u64 {
        self.packets
    }

    pub fn stop(self) -> std::io::Result<()> {
        Ok(())
    }
}
