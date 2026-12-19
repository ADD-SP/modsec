//! Explicit host-authorized synchronous serial audit file sink.
use crate::{AuditDestination, AuditLogType, AuditSink};
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Errors from opening or writing an explicitly selected serial audit file.
#[derive(Debug)]
pub enum SerialAuditError {
    /// The configured destination is not the one explicitly authorized at open.
    DestinationMismatch,
    /// Filesystem operation failed.
    Io {
        operation: &'static str,
        source: io::Error,
    },
}
impl std::fmt::Display for SerialAuditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DestinationMismatch => f.write_str("serial audit destination mismatch"),
            Self::Io { operation, source } => write!(f, "serial audit {operation}: {source}"),
        }
    }
}
impl std::error::Error for SerialAuditError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Append-only sink. Opening a path is an explicit host action; engine config alone
/// never opens it. Calls are synchronous and serialize through `&mut self`.
#[derive(Debug)]
pub struct SerialAuditSink {
    path: PathBuf,
    file: File,
}
impl SerialAuditSink {
    /// Open the host-authorized path for append/create. Parent creation is deliberately
    /// not performed; callers must provision and authorize the parent themselves.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, SerialAuditError> {
        let path = path.as_ref().to_path_buf();
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|source| SerialAuditError::Io {
                operation: "open",
                source,
            })?;
        Ok(Self { path, file })
    }

    /// Flush buffered filesystem state and close this sink when dropped.
    pub fn close(self) -> Result<(), SerialAuditError> {
        self.file.sync_all().map_err(|source| SerialAuditError::Io {
            operation: "close",
            source,
        })
    }
}
impl AuditSink for SerialAuditSink {
    type Error = SerialAuditError;
    fn write_record(
        &mut self,
        destination: &AuditDestination,
        record: &[u8],
    ) -> Result<(), Self::Error> {
        if destination.log_type != AuditLogType::Serial || Path::new(&destination.path) != self.path
        {
            return Err(SerialAuditError::DestinationMismatch);
        }
        self.file
            .write_all(record)
            .map_err(|source| SerialAuditError::Io {
                operation: "write",
                source,
            })?;
        self.file.flush().map_err(|source| SerialAuditError::Io {
            operation: "flush",
            source,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    fn path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "modsec-serial-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }
    fn destination(path: &Path) -> AuditDestination {
        AuditDestination {
            log_type: AuditLogType::Serial,
            format: crate::AuditLogFormat::Native,
            path: path.display().to_string(),
        }
    }
    #[test]
    fn appends_multiple_records_and_closes() {
        let path = path();
        let mut sink = SerialAuditSink::open(&path).unwrap();
        sink.write_record(&destination(&path), b"one\n").unwrap();
        sink.write_record(&destination(&path), b"two\n").unwrap();
        sink.close().unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"one\ntwo\n");
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn mismatched_destination_and_open_failure_are_typed() {
        let path = path();
        let mut sink = SerialAuditSink::open(&path).unwrap();
        let other = path.with_extension("other");
        assert!(matches!(
            sink.write_record(&destination(&other), b"x"),
            Err(SerialAuditError::DestinationMismatch)
        ));
        drop(sink);
        let error = SerialAuditSink::open(path.join("child")).unwrap_err();
        assert!(matches!(
            error,
            SerialAuditError::Io {
                operation: "open",
                ..
            }
        ));
        std::fs::remove_file(path).unwrap();
    }
}
