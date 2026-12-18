//! Opt-in, synchronous storage for caller-produced concurrent audit records.
//!
//! This adapter never interprets rule-configured paths as filesystem paths. The host
//! supplies a fresh root inside its exclusively controlled private scratch directory.
//! See `docs/concurrent-audit.md` for the bounded storage and recovery contract.

use crate::{AuditDestination, AuditLogType, AuditSerialContext, AuditSink, Transaction};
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
        let root = std::path::absolute(root.as_ref()).map_err(|e| failure("resolve root", e))?;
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
            http: None,
        })
    }
    /// Borrow a native HTTP-index sink, independently of selected audit sections.
    /// The finalized snapshot supplies HTTP facts and transaction identity; the
    /// host supplies civil local time and offset, as for the Serial serializer.
    /// This opt-in schema uses the same index file and storage failure contract.
    /// Do not mix schemas in one store if its reader expects a uniform schema.
    pub fn http_sink(
        &self,
        metadata: HttpAuditIndex<'_>,
        context: AuditSerialContext<'_>,
    ) -> Result<ConcurrentAuditSink<'_>, ConcurrentAuditError> {
        let compact = crate::audit_timestamp_to_iso(context.timestamp)
            .filter(|_| (-1439..=1439).contains(&context.utc_offset_minutes))
            .ok_or(ConcurrentAuditError::InvalidMetadata)?;
        let id =
            std::str::from_utf8(metadata.id).map_err(|_| ConcurrentAuditError::InvalidMetadata)?;
        let mut sink = self.sink(id, &compact)?;
        let offset = context.utc_offset_minutes;
        let local = format!(
            "[{} {}{:02}{:02}]",
            context.timestamp,
            if offset < 0 { "-" } else { "+" },
            offset.unsigned_abs() / 60,
            offset.unsigned_abs() % 60
        );
        let mut prefix = Vec::new();
        fn field(out: &mut Vec<u8>, value: &[u8]) {
            out.extend_from_slice(if value.is_empty() { b"-" } else { value });
        }
        for value in [metadata.host, metadata.client, metadata.user.as_slice()] {
            field(&mut prefix, value);
            prefix.push(b' ');
        }
        prefix.extend_from_slice(local.as_bytes());
        prefix.extend_from_slice(b" \"");
        field(&mut prefix, metadata.method);
        prefix.push(b' ');
        prefix.extend_from_slice(metadata.uri);
        prefix.extend_from_slice(b" HTTP/");
        prefix.extend_from_slice(metadata.version);
        prefix
            .extend_from_slice(format!("\" {} {} ", metadata.status, metadata.body_len).as_bytes());
        field(&mut prefix, metadata.referer);
        prefix.extend_from_slice(b" \"");
        field(&mut prefix, metadata.agent);
        prefix.extend_from_slice(b"\" ");
        prefix.extend_from_slice(metadata.id);
        prefix.push(b' ');
        field(&mut prefix, metadata.referer);
        prefix.push(b' ');
        sink.http = Some(prefix);
        Ok(sink)
    }
}

/// A transaction-specific adapter for [`crate::Transaction::dispatch_audit_record`].
/// Records remain caller-produced bytes, including format and transaction identity.
/// Each successful call creates one file and one associated index row. With
/// [`ConcurrentAuditStore::sink`], the unchanged TSV schema is:
/// `id<TAB>relative_path<TAB>byte_length<TAB>md5:hex<LF>`.
/// [`ConcurrentAuditStore::http_sink`] instead selects the native HTTP schema.
pub struct ConcurrentAuditSink<'a> {
    store: &'a ConcurrentAuditStore,
    id: String,
    timestamp: String,
    http: Option<Vec<u8>>,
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
        let row = if let Some(prefix) = &self.http {
            let mut row = prefix.clone();
            // Preserve filesystem bytes rather than lossy UTF-8 conversion.
            row.extend_from_slice(path.as_os_str().as_encoded_bytes());
            row.extend_from_slice(format!(" 0 {}.000000 md5:{digest}\n", record.len()).as_bytes());
            row
        } else {
            format!("{}\t{relative}\t{}\tmd5:{digest}\n", self.id, record.len()).into_bytes()
        };
        if let Err(e) = index.file.write_all(&row).and_then(|()| index.file.flush()) {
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

/// Finalized ordinary HTTP-index snapshot, independent of audit part selection.
/// Constructed only by [`Transaction::http_audit_index`]; original HTTP bytes
/// remain borrowed, while a decoded Basic-auth user is owned. No I/O occurs.
#[derive(Debug)]
pub struct HttpAuditIndex<'a> {
    id: &'a [u8],
    host: &'a [u8],
    client: &'a [u8],
    user: Vec<u8>,
    method: &'a [u8],
    uri: &'a [u8],
    version: &'a [u8],
    status: u16,
    body_len: usize,
    referer: &'a [u8],
    agent: &'a [u8],
}

impl Transaction<'_, '_> {
    /// Snapshot native concurrent index facts after eligible logging finalization.
    /// Unlike selected A/Z bytes, this retains HTTP fields regardless of selected
    /// parts. A missing identity is an error; an ineligible transaction returns None.
    /// The host still owns serialization, storage opt-in, local time and routing.
    pub fn http_audit_index(&self) -> Result<Option<HttpAuditIndex<'_>>, crate::AuditTextError> {
        if self.audit_decision != Some(true) {
            return Ok(None);
        }
        let id = self
            .correlation_id()
            .ok_or(crate::AuditTextError::MissingTransactionIdentity)?;
        let header = |name: &[u8]| {
            self.request_headers()
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case(name))
                .map_or(&b""[..], |h| h.value)
        };
        let mut user = Vec::new();
        if let Some(encoded) = header(b"Authorization").strip_prefix(b"Basic ") {
            let decoded = crate::transformations::apply_transformations(
                encoded,
                &[crate::transformations::Transformation::Base64Decode],
            );
            if let std::borrow::Cow::Owned(decoded) = decoded
                && let Some(colon) = decoded.iter().position(|b| *b == b':')
            {
                user.extend_from_slice(&decoded[..colon]);
            }
        }
        // The native index reports the appended response stream length, not
        // Content-Length or the inspected body length (access can be Off).
        // Both submit_response_body APIs update self.request with the complete
        // host input; response_body_snapshot is only the inspection projection.
        let mut body_len = self.response_body().map_or(0, <[u8]>::len);
        let media = self
            .response_headers()
            .unwrap_or_default()
            .iter()
            .rev()
            .find(|h| h.name.eq_ignore_ascii_case(b"Content-Type"))
            .map(|h| h.value.split(|b| *b == b';').next().unwrap_or_default());
        if !self.ruleset.response_body_mime_types.is_empty()
            && !media.is_some_and(|media| {
                self.ruleset
                    .response_body_mime_types
                    .iter()
                    .any(|mime| mime.as_bytes().eq_ignore_ascii_case(media))
            })
        {
            body_len = 0;
        }
        if self.ruleset.response_body_limit > 0 && body_len > self.ruleset.response_body_limit {
            body_len = match self.ruleset.response_body_limit_action {
                crate::request_body::BodyLimitAction::ProcessPartial => {
                    self.ruleset.response_body_limit
                }
                crate::request_body::BodyLimitAction::Reject => 0,
            };
        }
        let protocol = self.protocol().unwrap_or_default();
        Ok(Some(HttpAuditIndex {
            id,
            host: header(b"Host"),
            client: self.remote_addr().unwrap_or_default(),
            user,
            method: self.method(),
            uri: self.uri(),
            version: protocol.strip_prefix(b"HTTP/").unwrap_or(protocol),
            status: self.response_status().unwrap_or(200),
            body_len,
            referer: header(b"Referer"),
            agent: header(b"User-Agent"),
        }))
    }
}
