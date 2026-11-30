use crate::schema::{Event, EventError};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;

pub struct EventWriter {
    inner: BufWriter<File>,
    written: u64,
}

impl EventWriter {
    pub fn append(path: impl AsRef<Path>) -> std::io::Result<Self> {
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        Ok(Self { inner: BufWriter::with_capacity(1 << 16, file), written: 0 })
    }

    pub fn write(&mut self, event: &Event) -> Result<(), EventError> {
        let line = serde_json::to_string(event)?;
        self.inner.write_all(line.as_bytes()).map_err(serde_json::Error::io)?;
        self.inner.write_all(b"\n").map_err(serde_json::Error::io)?;
        self.written += 1;
        Ok(())
    }

    pub fn written(&self) -> u64 {
        self.written
    }

    pub fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

pub struct EventReader {
    inner: BufReader<File>,
}

impl EventReader {
    pub fn open(path: impl AsRef<Path>) -> std::io::Result<Self> {
        Ok(Self { inner: BufReader::new(File::open(path)?) })
    }
}

impl Iterator for EventReader {
    type Item = Result<Event, EventError>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut line = String::new();
        match self.inner.read_line(&mut line) {
            Ok(0) => None,
            Ok(_) => Some(serde_json::from_str(line.trim_end()).map_err(EventError::from)),
            Err(err) => Some(Err(EventError::Json(serde_json::Error::io(err)))),
        }
    }
}
