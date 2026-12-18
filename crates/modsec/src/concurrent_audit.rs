//! Opt-in, synchronous storage for caller-produced concurrent audit records.
//!
//! This adapter never interprets rule-configured paths as filesystem paths. The host
//! supplies a fresh root inside its exclusively controlled private scratch directory.
//! See `docs/concurrent-audit.md` for the bounded storage and recovery contract.

use crate::{AuditDestination, AuditLogType, AuditSink};
use md5::Digest;
use std::fs::{DirBuilder, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// A typed configuration, routing, or storage failure.
#[derive(Debug)]
pub enum ConcurrentAuditError {
    /// The identifier or compact timestamp is outside the documented ordinary subset.
    InvalidMetadata,
    /// Only the exact concurrent destination bound at creation may be used.
    DestinationMismatch,
    /// An earlier index write failed, or another writer panicked while holding the lock.
    IndexUnavailable,
    /// Filesystem failure. An index failure retains the completed record for recovery.
    Io {
        /// Operation that failed.
        operation: &'static str,
        /// Underlying filesystem error.
        source: io::Error,
    },
}
impl std::fmt::Display for ConcurrentAuditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidMetadata => f.write_str("invalid ordinary audit identifier or timestamp"),
            Self::DestinationMismatch => f.write_str("concurrent audit destination mismatch"),
            Self::IndexUnavailable => f.write_str("concurrent audit index unavailable"),
            Self::Io { operation, source } => write!(f, "concurrent audit {operation}: {source}"),
        }
    }
}
impl std::error::Error for ConcurrentAuditError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
fn failure(operation: &'static str, source: io::Error) -> ConcurrentAuditError {
    ConcurrentAuditError::Io { operation, source }
}
fn directory(path: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)
}
fn new_file(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}
struct Index {
    file: File,
    failed: bool,
}

/// Host-owned, opt-in concurrent storage. `Send + Sync`; no background workers.
///
/// Creation requires a nonexistent root in a caller-owned private directory. The
/// caller must not mutate its tree while this object or its sinks are alive. Drop
/// closes files but deliberately does not delete retained records. The host owns
/// cleanup after all users have finished. Rules alone cannot create this adapter.
/// No cross-process coordination, restart/reopen, crash atomicity or fsync is offered.
pub struct ConcurrentAuditStore {
    root: PathBuf,
    destination: AuditDestination,
    index: Mutex<Index>,
}
impl ConcurrentAuditStore {
    /// Create a new private root and `index.tsv`, binding the exact destination.
    /// The destination path is an opaque routing token, never opened. If index
    /// creation fails, the newly created empty root is removed on a best-effort basis.
    pub fn create(
        root: impl AsRef<Path>,
        destination: AuditDestination,
    ) -> Result<Self, ConcurrentAuditError> {
        if destination.log_type != AuditLogType::Concurrent {
            return Err(ConcurrentAuditError::DestinationMismatch);
        }
        let root = root.as_ref().to_path_buf();
        directory(&root).map_err(|e| failure("create root", e))?;
        let file = match new_file(&root.join("index.tsv")) {
            Ok(file) => file,
            Err(error) => {
                let _ = std::fs::remove_dir(&root);
                return Err(failure("create index", error));
            }
        };
        Ok(Self {
            root,
            destination,
            index: Mutex::new(Index {
                file,
                failed: false,
            }),
        })
    }

    /// Borrow a per-transaction sink. IDs contain 1–128 ASCII letters, digits,
    /// `_` or `-`. Timestamp is a caller-selected local `YYYYMMDD-HHMMSS` label;
    /// its digits are checked structurally, not as a calendar date. The caller
    /// supplies the same identity/time used in its serialized audit record.
    /// A repeated ID/time pair fails rather than appending or overwriting.
    pub fn sink(
        &self,
        id: &str,
        timestamp: &str,
    ) -> Result<ConcurrentAuditSink<'_>, ConcurrentAuditError> {
        if id.is_empty()
            || id.len() > 128
            || !id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
            || timestamp.len() != 15
            || !timestamp.bytes().enumerate().all(|(i, c)| {
                if i == 8 {
                    c == b'-'
                } else {
                    c.is_ascii_digit()
                }
            })
        {
            return Err(ConcurrentAuditError::InvalidMetadata);
        }
        Ok(ConcurrentAuditSink {
            store: self,
            id: id.to_owned(),
            timestamp: timestamp.to_owned(),
        })
    }
}

/// A transaction-specific adapter for [`crate::Transaction::dispatch_audit_record`].
/// Records remain caller-produced bytes, including format and transaction identity.
/// Each successful call creates one file and one associated TSV index row:
/// `id<TAB>relative_path<TAB>byte_length<TAB>md5:hex<LF>`.
/// This is not the native HTTP-metadata index format.
pub struct ConcurrentAuditSink<'a> {
    store: &'a ConcurrentAuditStore,
    id: String,
    timestamp: String,
}
impl AuditSink for ConcurrentAuditSink<'_> {
    type Error = ConcurrentAuditError;

    fn write_record(
        &mut self,
        destination: &AuditDestination,
        record: &[u8],
    ) -> Result<(), Self::Error> {
        if destination != &self.store.destination {
            return Err(ConcurrentAuditError::DestinationMismatch);
        }
        // The lock belongs only to this store. It orders file/index commits and
        // directory creation across independent ordinary synchronous transactions.
        let mut index = self
            .store
            .index
            .lock()
            .map_err(|_| ConcurrentAuditError::IndexUnavailable)?;
        if index.failed {
            return Err(ConcurrentAuditError::IndexUnavailable);
        }
        let day = &self.timestamp[..8];
        let minute = &self.timestamp[..13];
        for path in [
            self.store.root.join(day),
            self.store.root.join(day).join(minute),
        ] {
            match directory(&path) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(failure("create record directory", e)),
            }
        }
        let relative = format!("{day}/{minute}/{}-{}", self.timestamp, self.id);
        let path = self.store.root.join(&relative);
        let mut file = new_file(&path).map_err(|e| failure("create record", e))?;
        if let Err(e) = file.write_all(record).and_then(|()| file.flush()) {
            drop(file);
            let _ = std::fs::remove_file(&path);
            return Err(failure("write record", e));
        }
        let digest: String = md5::Md5::digest(record)
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 15])
            .map(|nibble| char::from(b"0123456789abcdef"[usize::from(nibble)]))
            .collect();
        let row = format!("{}\t{relative}\t{}\tmd5:{digest}\n", self.id, record.len());
        if let Err(e) = index
            .file
            .write_all(row.as_bytes())
            .and_then(|()| index.file.flush())
        {
            index.failed = true;
            return Err(failure("write index (record retained)", e));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn index_failure_retains_record_and_stops_later_writes() {
        let parent =
            std::env::temp_dir().join(format!("modsec-garden-index-{}", std::process::id()));
        directory(&parent).unwrap();
        let root = parent.join("records");
        let destination = AuditDestination {
            log_type: AuditLogType::Concurrent,
            format: crate::AuditLogFormat::Native,
            path: "garden-route".into(),
        };
        let store = ConcurrentAuditStore::create(&root, destination.clone()).unwrap();
        // Controlled local failure: only this test's freshly created index is opened.
        store.index.lock().unwrap().file = File::open(root.join("index.tsv")).unwrap();
        let mut sink = store.sink("apple", "20261218-120000").unwrap();
        assert!(matches!(
            sink.write_record(&destination, b"garden"),
            Err(ConcurrentAuditError::Io {
                operation: "write index (record retained)",
                ..
            })
        ));
        assert_eq!(
            std::fs::read(root.join("20261218/20261218-1200/20261218-120000-apple")).unwrap(),
            b"garden"
        );
        assert!(std::fs::read(root.join("index.tsv")).unwrap().is_empty());
        let mut next = store.sink("pear", "20261218-120000").unwrap();
        assert!(matches!(
            next.write_record(&destination, b"pear"),
            Err(ConcurrentAuditError::IndexUnavailable)
        ));
        assert!(
            !root
                .join("20261218/20261218-1200/20261218-120000-pear")
                .exists()
        );
        drop(store);
        std::fs::remove_dir_all(parent).unwrap();
    }
}
