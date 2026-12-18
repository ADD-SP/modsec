//! Opt-in, synchronous storage for caller-produced concurrent audit records.
//!
//! The default adapter never interprets configured paths: the host supplies a fresh
//! root. `RuleSet::with_configured_audit` separately authorizes configured paths
//! beneath a host-owned private parent and enables automatic logging persistence.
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
    directory_with_mode(path, 0o700)
}
fn directory_with_mode(path: &Path, mode: u32) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(mode);
    }
    #[cfg(not(unix))]
    let _ = mode;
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
#[derive(Debug)]
pub(crate) struct Index {
    file: Option<File>,
    failed: bool,
}

/// Host-owned, opt-in concurrent storage. `Send + Sync`; no background workers.
///
/// Creation requires a nonexistent root in a caller-owned private directory. The
/// caller must not mutate its tree while this object or its sinks are alive. Drop
/// closes files but deliberately does not delete retained records. The host owns
/// cleanup after all users have finished. Rules alone cannot create this adapter.
/// No cross-process coordination, restart/reopen, crash atomicity or fsync is offered.
#[derive(Debug)]
pub struct ConcurrentAuditStore {
    root: PathBuf,
    destination: AuditDestination,
    index: Mutex<Index>,
    append: bool,
    directory_mode: u32,
    file_mode: u32,
    _primary_index: Option<File>,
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
            append: false,
            directory_mode: 0o700,
            file_mode: 0o600,
            _primary_index: None,
            index: Mutex::new(Index {
                file: Some(file),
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
        let valid_id = if self.append {
            // Configured native filenames permit ordinary punctuation, but the
            // host authorization never grants an ID the ability to select a path.
            !id.is_empty()
                && id
                    .bytes()
                    .all(|c| c.is_ascii_graphic() && c != b'/' && c != b'\\')
        } else {
            !id.is_empty()
                && id.len() <= 128
                && id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
        };
        if !valid_id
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
            match directory_with_mode(&path, self.store.directory_mode) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(failure("create record directory", e)),
            }
        }
        let relative = format!("{day}/{minute}/{}-{}", self.timestamp, self.id);
        let path = self.store.root.join(&relative);
        let mut file = if self.store.append {
            append_file(&path, self.store.file_mode)
        } else {
            new_file(&path)
        }
        .map_err(|e| failure("create record", e))?;
        if let Err(e) = file.write_all(record).and_then(|()| file.flush()) {
            drop(file);
            if !self.store.append {
                let _ = std::fs::remove_file(&path);
            }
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
        if let Some(file) = &mut index.file
            && let Err(e) = file.write_all(&row).and_then(|()| file.flush())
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
        store.index.lock().unwrap().file = Some(File::open(root.join("index.tsv")).unwrap());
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
                // Response configuration always resolves an action; Unspecified
                // is request-only and has no retained oversized prefix.
                crate::request_body::BodyLimitAction::Reject
                | crate::request_body::BodyLimitAction::Unspecified => 0,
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

/// Failure to authorize or automatically persist configured audit output.
#[derive(Debug)]
pub enum ConfiguredAuditError {
    /// Configuration is missing a storage path, or requests an unsupported route.
    Configuration,
    /// A prior logging call failed after delivery was attempted; automatic retries are disabled.
    PreviousFailure,
    /// The process-local transaction identity counter was exhausted.
    Identity(crate::EffectiveUniqueIdError),
    /// A configured path is outside the host-authorized private parent.
    OutsideRoot,
    /// File or directory initialization or persistence failed.
    Storage(ConcurrentAuditError),
    /// The selected record cannot be represented by the existing serializer.
    Serialization(crate::AuditTextError),
    /// The transaction's creation instant could not be projected to local time.
    Clock(crate::clock::ClockError),
    /// A selected transaction has no serializable finalized ordinary record.
    UnavailableRecord,
}
impl std::fmt::Display for ConfiguredAuditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PreviousFailure => {
                f.write_str("configured audit delivery previously failed; retry disabled")
            }
            Self::Identity(error) => error.fmt(f),
            Self::Configuration => f.write_str(
                "configured audit requires a Serial log path or Concurrent storage path",
            ),
            Self::OutsideRoot => {
                f.write_str("configured audit path is outside the authorized private parent")
            }
            Self::Storage(error) => error.fmt(f),
            Self::Serialization(error) => error.fmt(f),
            Self::Clock(error) => error.fmt(f),
            Self::UnavailableRecord => {
                f.write_str("selected configured audit record is unavailable")
            }
        }
    }
}
impl std::error::Error for ConfiguredAuditError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Identity(error) => Some(error),
            Self::Storage(error) => Some(error),
            Self::Serialization(error) => Some(error),
            Self::Clock(error) => Some(error),
            _ => None,
        }
    }
}
fn configured_io(operation: &'static str, error: io::Error) -> ConfiguredAuditError {
    ConfiguredAuditError::Storage(failure(operation, error))
}
fn append_file(path: &Path, mode: u32) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.append(true).create(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(mode);
    }
    #[cfg(not(unix))]
    let _ = mode;
    options.open(path)
}

// The host owns this tree exclusively while any writer/transaction is alive.
// Reject lexical escapes and existing symlinks rather than following rule text
// outside that authorization. This is not a defense against concurrent mutation.
fn authorized_path(parent: &Path, configured: &str) -> Result<PathBuf, ConfiguredAuditError> {
    let path = Path::new(configured);
    let relative = if path.is_absolute() {
        path.strip_prefix(parent)
            .map_err(|_| ConfiguredAuditError::OutsideRoot)?
    } else {
        path
    };
    let mut result = parent.to_path_buf();
    let mut components = 0;
    for part in relative.components() {
        match part {
            std::path::Component::Normal(name) => {
                result.push(name);
                components += 1;
                match std::fs::symlink_metadata(&result) {
                    Ok(metadata) if metadata.file_type().is_symlink() => {
                        return Err(ConfiguredAuditError::OutsideRoot);
                    }
                    Ok(_) => {}
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                        ) => {}
                    Err(error) => return Err(configured_io("inspect authorized path", error)),
                }
            }
            _ => return Err(ConfiguredAuditError::OutsideRoot),
        }
    }
    if components == 0 {
        return Err(ConfiguredAuditError::OutsideRoot);
    }
    Ok(result)
}
/// A nonfatal configured-writer initialization diagnostic.
///
/// Parsing alone does not perform I/O. After explicit authorization, Serial log-open,
/// index-open and storage-directory initialization failures disable this writer, as in native,
/// without rejecting the rules. Authorization failures remain fatal.
#[derive(Debug, Clone)]
pub struct ConfiguredAuditDiagnostic {
    /// Configured Serial log, index or storage directory that could not be initialized.
    pub path: PathBuf,
    /// Failed initialization operation (log/index open or storage directory creation).
    pub operation: &'static str,
    /// Original filesystem failure, retained without string parsing.
    pub source: std::sync::Arc<io::Error>,
}
impl std::fmt::Display for ConfiguredAuditDiagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = if self.operation == "create configured storage directory" {
            "Not able to create directory"
        } else {
            "Failed to open file"
        };
        write!(f, "{message}: {}: {}", self.path.display(), self.source)
    }
}
impl std::error::Error for ConfiguredAuditDiagnostic {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}
/// One explicitly authorized, process-local configured writer.
#[derive(Debug)]
pub(crate) enum ConfiguredAuditWriter {
    Concurrent(ConcurrentAuditStore),
    Serial(Mutex<Index>),
}

impl ConfiguredAuditWriter {
    pub(crate) fn persist(&self, tx: &Transaction<'_, '_>) -> Result<(), ConfiguredAuditError> {
        match self {
            Self::Concurrent(store) => store.persist(tx),
            Self::Serial(state) => {
                let record = configured_record(tx)?;
                let mut state = state.lock().map_err(|_| {
                    ConfiguredAuditError::Storage(ConcurrentAuditError::IndexUnavailable)
                })?;
                if state.failed {
                    return Err(ConfiguredAuditError::Storage(
                        ConcurrentAuditError::IndexUnavailable,
                    ));
                }
                if let Some(file) = &mut state.file
                    && let Err(error) = file.write_all(&record).and_then(|()| file.flush())
                {
                    state.failed = true;
                    return Err(configured_io("write serial record", error));
                }
                Ok(())
            }
        }
    }
}

fn configured_record(tx: &Transaction<'_, '_>) -> Result<Vec<u8>, ConfiguredAuditError> {
    if let Some(error) = tx.configured_audit_identity_failure {
        return Err(ConfiguredAuditError::Identity(error));
    }
    let started = tx
        .configured_audit_started
        .ok_or(ConfiguredAuditError::Configuration)?;
    let (timestamp, utc_offset_minutes) =
        crate::clock::audit_stamp_at(started).map_err(ConfiguredAuditError::Clock)?;
    let boundary = format!("audit{:x}", tx.observer_transaction_id);
    let record = match tx.ruleset.audit_log_format {
        crate::AuditLogFormat::Native => tx.serialize_audit_serial(AuditSerialContext {
            boundary: &boundary,
            timestamp: &timestamp,
            utc_offset_minutes,
            time_provenance: crate::AuditTimeProvenance::HostClock,
        }),
        crate::AuditLogFormat::Json => {
            let timestamp =
                crate::clock::audit_json_stamp_at(started).map_err(ConfiguredAuditError::Clock)?;
            let id = tx
                .correlation_id()
                .and_then(|id| std::str::from_utf8(id).ok())
                .ok_or(ConfiguredAuditError::Serialization(
                    crate::AuditTextError::InvalidContext,
                ))?;
            // A stable process-scoped server label, separate from transaction
            // identity/boundary. Native's machine fingerprint is not reproduced.
            let server_id = format!("modsec-{}", std::process::id());
            tx.serialize_audit_json_with_protocol(
                crate::AuditTextContext {
                    transaction_id: id,
                    boundary: &server_id,
                    timestamp: &timestamp,
                },
                tx.protocol().map(|p| p.strip_prefix(b"HTTP/").unwrap_or(p)),
            )
        }
    };
    record
        .map_err(ConfiguredAuditError::Serialization)?
        .ok_or(ConfiguredAuditError::UnavailableRecord)
}

impl crate::RuleSet {
    /// Read nonfatal diagnostics from the latest authorized writer initialization.
    ///
    /// An empty slice means no nonfatal failure was observed. Fatal configuration
    /// and path-authorization errors still return from `with_configured_audit`.
    pub fn configured_audit_diagnostics(&self) -> &[ConfiguredAuditDiagnostic] {
        &self.configured_audit_diagnostics
    }

    /// Authorize automatic configured Serial or Concurrent audit persistence in a private tree.
    ///
    /// Loading rules alone still performs no audit filesystem I/O. This consuming
    /// opt-in opens the Serial log for append, or Concurrent indexes and StorageDir.
    /// With an initially Off audit engine no writer is initialized unless a loaded
    /// `ctl:auditEngine=on` or `relevantonly` action can enable it, as in native.
    /// Transactions then serialize and write their eligible record automatically in
    /// `process_logging`, once per transaction; callers need no sink/store dispatch.
    /// The default host-owned TSV adapter is unchanged. Native HTTP indexes are used
    /// here, and repeated ID/time records append. Drop/re-authorize reopens files.
    ///
    /// `parent` must be an existing exclusively host-controlled private directory.
    /// All configured paths must be beneath it (relative paths resolve against it),
    /// with no symlinks or parent components. The host must not mutate this tree
    /// while any ruleset clone or transaction uses it. Only one writer may own the
    /// tree; no cross-process coordination, rotation or crash recovery is promised.
    /// Serial log-open, index-open and storage-directory initialization failures accept the rules
    /// with a diagnostic accessible via `configured_audit_diagnostics`, but disable
    /// persistence for this ruleset. Later phases succeed without records; no
    /// implicit retry creates missing parents. Configuration and authorization
    /// failures remain errors. The host owns cleanup. No hooks run.
    ///
    /// Native and bounded JSON output are supported; unsupported selected sections fail
    /// at logging rather than silently discarding output. Supply complete connection
    /// and request protocol facts. Omitted identities are generated once at transaction
    /// creation (explicit host identities win). JSON requires Host/status facts and
    /// uses C-locale creation time, an HTTP-version suffix and a process-scoped
    /// server label (not native's machine fingerprint). Serial ignores secondary
    /// and storage paths. Ordinary serializer limits still apply.
    /// Initialization failures can leave already created files/directories behind.
    ///
    /// ```
    /// use modsec::{Engine, Request};
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # let parent = std::env::temp_dir().join(format!("modsec-configured-doc-{}-{}",
    /// #     std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos()));
    /// # let mut builder = std::fs::DirBuilder::new();
    /// # #[cfg(unix)] { use std::os::unix::fs::DirBuilderExt; builder.mode(0o700); }
    /// # builder.create(&parent)?;
    /// let rules = Engine.load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLog index.log\nSecAuditLogStorageDir records\nSecAuditLogParts AZ\n")?
    ///     .with_configured_audit(&parent)?;
    /// let request = Request::with_uri(b"GET", b"/garden").with_protocol(b"HTTP/1.1")
    ///     .with_remote_addr(b"192.0.2.1").with_remote_port(b"1234")
    ///     .with_server_addr(b"192.0.2.2").with_server_port(b"80");
    /// let mut tx = rules.transaction(request);
    /// tx.process_request_headers()?;
    /// tx.process_logging()?; // persists the record and HTTP index automatically
    /// assert!(!std::fs::read(parent.join("index.log"))?.is_empty());
    /// # drop(tx); drop(rules); std::fs::remove_dir_all(parent)?;
    /// # Ok(()) }
    /// ```
    pub fn with_configured_audit(
        mut self,
        parent: impl AsRef<Path>,
    ) -> Result<Self, ConfiguredAuditError> {
        if self.audit_engine == crate::AuditEngineMode::Off && !self.audit_control_active {
            return Ok(self);
        }
        let destination = self.audit_destination.clone().unwrap_or(AuditDestination {
            log_type: self.audit_log_type,
            format: self.audit_log_format,
            path: String::new(),
        });
        if destination.log_type == AuditLogType::Serial {
            if destination.path.is_empty() {
                return Err(ConfiguredAuditError::Configuration);
            }
            let parent = std::fs::canonicalize(parent.as_ref())
                .map_err(|error| configured_io("resolve authorized parent", error))?;
            if !parent.is_dir() {
                return Err(ConfiguredAuditError::Configuration);
            }
            // Serial ignores StorageDir and the secondary path, as native does.
            let path = authorized_path(&parent, &destination.path)?;
            self.configured_audit = None;
            self.configured_audit_diagnostics.clear();
            match append_file(&path, 0o666) {
                Ok(file) => {
                    self.configured_audit = Some(std::sync::Arc::new(
                        ConfiguredAuditWriter::Serial(Mutex::new(Index {
                            file: Some(file),
                            failed: false,
                        })),
                    ))
                }
                Err(source) => self
                    .configured_audit_diagnostics
                    .push(ConfiguredAuditDiagnostic {
                        path,
                        operation: "open configured serial log",
                        source: std::sync::Arc::new(source),
                    }),
            }
            return Ok(self);
        }
        let storage = self
            .audit_storage_dir
            .as_deref()
            .ok_or(ConfiguredAuditError::Configuration)?;
        let parent = std::fs::canonicalize(parent.as_ref())
            .map_err(|error| configured_io("resolve authorized parent", error))?;
        if !parent.is_dir() {
            return Err(ConfiguredAuditError::Configuration);
        }
        // Validate every path before any writer is opened.
        let root = authorized_path(&parent, storage)?;
        let primary = if destination.path.is_empty() {
            None
        } else {
            Some(authorized_path(&parent, &destination.path)?)
        };
        let secondary = self
            .audit_secondary_path
            .as_deref()
            .map(|path| authorized_path(&parent, path))
            .transpose()?;
        // Native initializes both indexes, but routes rows only to the secondary
        // when both were configured. Index mode comes from fopen, not FileMode.
        self.configured_audit = None;
        self.configured_audit_diagnostics.clear();
        let mut open_index = |path: &Path, operation| match append_file(path, 0o666) {
            Ok(file) => Some(file),
            Err(source) => {
                self.configured_audit_diagnostics
                    .push(ConfiguredAuditDiagnostic {
                        path: path.to_path_buf(),
                        operation,
                        source: std::sync::Arc::new(source),
                    });
                None
            }
        };
        let primary_file = if let Some(path) = primary {
            let Some(file) = open_index(&path, "open configured index") else {
                return Ok(self);
            };
            Some(file)
        } else {
            None
        };
        let (file, primary_file) = if let Some(path) = secondary {
            let Some(file) = open_index(&path, "open configured secondary index") else {
                return Ok(self);
            };
            (Some(file), primary_file)
        } else {
            (primary_file, None)
        };
        match directory_with_mode(&root, self.audit_directory_mode) {
            Ok(()) => {}
            // Native createDir accepts EEXIST even for an ordinary file. Keep
            // the writer: record creation then reports ENOTDIR per transaction.
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(source) => {
                self.configured_audit_diagnostics
                    .push(ConfiguredAuditDiagnostic {
                        path: root,
                        operation: "create configured storage directory",
                        source: std::sync::Arc::new(source),
                    });
                return Ok(self);
            }
        }
        self.configured_audit = Some(std::sync::Arc::new(ConfiguredAuditWriter::Concurrent(
            ConcurrentAuditStore {
                root,
                destination,
                index: Mutex::new(Index {
                    file,
                    failed: false,
                }),
                append: true,
                directory_mode: self.audit_directory_mode,
                file_mode: self.audit_file_mode,
                _primary_index: primary_file,
            },
        )));
        Ok(self)
    }
}
impl Transaction<'_, '_> {
    /// Read nonfatal configured audit record-creation failures for this transaction.
    ///
    /// After successful writer initialization, failures to create the record's
    /// directories or open its file do not fail `process_logging`, matching native.
    /// This slice retains the original typed I/O cause and operation. The failed
    /// transaction is not retried on repeated logging; subsequent transactions
    /// may still use the shared writer. No diagnostic means no such failure was
    /// observed, not proof that a record was selected or delivered.
    ///
    /// Serialization, authorization, record-write and index-write errors retain
    /// their existing error-return behavior. Host-owned explicit sinks are unchanged.
    ///
    /// Retention is independent of `SecDebugLogLevel`. Native's corresponding
    /// record-creation message is a level-1 debug event, not a parser error or a
    /// failed logging return. With no debug sink (or level 0) it is not printed;
    /// this typed host view still preserves the error. The library never prints
    /// these errors to stdout/stderr. A regular file at StorageDir itself is
    /// accepted during initialization and fails here, unlike a file blocking
    /// StorageDir's parent, which produces an initialization diagnostic.
    pub fn configured_audit_runtime_diagnostics(&self) -> &[ConcurrentAuditError] {
        &self.configured_audit_runtime_diagnostics
    }
}

impl ConcurrentAuditStore {
    pub(crate) fn persist(&self, tx: &Transaction<'_, '_>) -> Result<(), ConfiguredAuditError> {
        if let Some(error) = tx.configured_audit_identity_failure {
            return Err(ConfiguredAuditError::Identity(error));
        }
        let started = tx
            .configured_audit_started
            .ok_or(ConfiguredAuditError::Configuration)?;
        let (timestamp, utc_offset_minutes) =
            crate::clock::audit_stamp_at(started).map_err(ConfiguredAuditError::Clock)?;
        let boundary = format!("audit{:x}", tx.observer_transaction_id);
        let context = AuditSerialContext {
            boundary: &boundary,
            timestamp: &timestamp,
            utc_offset_minutes,
            time_provenance: crate::AuditTimeProvenance::HostClock,
        };
        let record = configured_record(tx)?;
        let metadata = tx
            .http_audit_index()
            .map_err(ConfiguredAuditError::Serialization)?
            .ok_or(ConfiguredAuditError::UnavailableRecord)?;
        self.http_sink(metadata, context)
            .map_err(ConfiguredAuditError::Storage)?
            .write_record(&self.destination, &record)
            .map_err(ConfiguredAuditError::Storage)
    }
}

#[cfg(test)]
mod configured_tests {
    use super::*;
    use crate::{Engine, Request};
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    struct Scratch(PathBuf);
    impl Scratch {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "modsec-configured-unit-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            directory(&path).unwrap();
            Self(path)
        }
        fn rules(&self, extra: &str) -> crate::RuleSet {
            Engine.load(&format!("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLog index.log\nSecAuditLogStorageDir records\nSecAuditLogParts AZ\n{extra}")).unwrap().with_configured_audit(&self.0).unwrap()
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }
    fn request() -> Request<'static> {
        Request::with_uri(b"GET", b"/garden")
            .with_protocol(b"HTTP/1.1")
            .with_unique_id(b"apple")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
    }
    #[test]
    fn native_header_denial_writes_once_and_missing_connection_stays_typed() {
        for kind in ["Serial", "Concurrent"] {
            let scratch = Scratch::new();
            let rules = Engine.load(&format!("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType {kind}\nSecAuditLog index.log\nSecAuditLogStorageDir records\nSecAuditLogParts ABFHZ\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9871,phase:1,deny,status:418,msg:'garden'\"\n"))
                .unwrap().with_configured_audit(&scratch.0).unwrap();
            let headers = [crate::Header {
                name: b"Content-Length",
                value: b"0",
            }];
            let mut tx = rules.transaction(request());
            assert!(matches!(
                tx.process_request_headers().unwrap(),
                crate::Outcome::Deny { status: 418, .. }
            ));
            tx.attach_response_status(418).unwrap();
            tx.attach_response_headers(&headers).unwrap();
            tx.process_response_headers().unwrap();
            tx.process_logging().unwrap();
            assert_eq!(tx.audit_decision(), Some(true));
            let before = std::fs::read(scratch.0.join("index.log")).unwrap();
            assert!(!before.is_empty());
            let record = if kind == "Serial" {
                before.clone()
            } else {
                let index = std::str::from_utf8(&before).unwrap();
                let row: Vec<_> = index.trim_end().split(' ').collect();
                std::fs::read(row[row.len() - 4]).unwrap()
            };
            let text = std::str::from_utf8(&record).unwrap();
            assert!(text.contains("HTTP/1.1 418\nContent-Length: 0\n"));
            assert!(text.contains("Access denied with code 418 (phase 1)."));
            assert!(text.contains("[id \"9871\"]"));
            tx.process_logging().unwrap();
            assert_eq!(std::fs::read(scratch.0.join("index.log")).unwrap(), before);

            let mut missing = rules.transaction(Request::new("GET").with_protocol(b"HTTP/1.1"));
            missing.process_request_headers().unwrap();
            missing.attach_response_status(418).unwrap();
            missing.attach_response_headers(&headers).unwrap();
            let error = missing.process_logging().unwrap_err();
            assert!(matches!(
                error,
                crate::TransactionError::ConfiguredAudit(ConfiguredAuditError::Serialization(
                    crate::AuditTextError::IncompleteConnectionFacts
                ))
            ));
            assert!(matches!(
                missing.process_logging(),
                Err(crate::TransactionError::ConfiguredAudit(
                    ConfiguredAuditError::PreviousFailure
                ))
            ));
            assert_eq!(std::fs::read(scratch.0.join("index.log")).unwrap(), before);
        }
    }

    #[test]
    fn off_writer_is_prepared_for_loaded_enabling_controls() {
        for kind in ["Serial", "Concurrent"] {
            for mode in ["on", "relevantonly"] {
                for (rule, matched) in [
                    (
                        format!("SecAction \"id:9801,phase:1,pass,nolog,ctl:auditEngine={mode}\""),
                        true,
                    ),
                    (
                        format!(
                            "SecRule REQUEST_METHOD \"@streq POST\" \"id:9802,phase:2,pass,nolog,ctl:auditEngine={mode}\""
                        ),
                        false,
                    ),
                    (
                        format!(
                            "SecRule REQUEST_METHOD \"@streq GET\" \"id:9803,phase:1,pass,nolog,chain\"\nSecRule REQUEST_URI \"@streq /garden\" \"ctl:auditEngine={mode}\""
                        ),
                        true,
                    ),
                    (
                        format!(
                            "SecAction \"id:9804,phase:1,pass,nolog,ctl:auditEngine={mode}\"\nSecRuleRemoveById 9804"
                        ),
                        false,
                    ),
                ] {
                    let scratch = Scratch::new();
                    let rules = Engine.load(&format!("SecRuleEngine On\nSecAuditEngine Off\nSecAuditLogType {kind}\nSecAuditLog index.log\nSecAuditLogStorageDir records\nSecAuditLogParts AZ\nSecAuditLogRelevantStatus ^418$\n{rule}\n"))
                        .unwrap().with_configured_audit(&scratch.0).unwrap();
                    // Writer activation is a load-time property, not a match effect.
                    assert!(scratch.0.join("index.log").exists());
                    let mut tx = rules.transaction(request().with_response_status(418));
                    tx.process_request_headers().unwrap();
                    tx.process_request_body().unwrap();
                    tx.process_logging().unwrap();
                    assert_eq!(tx.audit_decision(), Some(matched));
                    assert_eq!(
                        !std::fs::read(scratch.0.join("index.log"))
                            .unwrap()
                            .is_empty(),
                        matched
                    );
                    let before = std::fs::read(scratch.0.join("index.log")).unwrap();
                    tx.process_logging().unwrap();
                    assert_eq!(std::fs::read(scratch.0.join("index.log")).unwrap(), before);
                }
            }
        }
    }

    #[test]
    fn off_control_alone_does_not_activate_writer_and_on_does_not_leak() {
        let scratch = Scratch::new();
        let rules = Engine.load("SecAuditEngine Off\nSecAuditLog ../unauthorized\nSecAction \"id:9810,phase:1,pass,ctl:auditEngine=off\"\n")
            .unwrap().with_configured_audit(&scratch.0).unwrap();
        assert!(rules.configured_audit.is_none());
        let rules = Engine.load("SecRuleEngine On\nSecAuditEngine Off\nSecAuditLog index.log\nSecAuditLogParts AZ\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9811,phase:1,pass,nolog,ctl:auditEngine=on\"\n")
            .unwrap().with_configured_audit(&scratch.0).unwrap();
        let mut tx = rules.transaction(request());
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        let before = std::fs::read(scratch.0.join("index.log")).unwrap();
        assert!(!before.is_empty());
        let mut tx = rules.transaction(Request::new("POST"));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(tx.audit_decision(), Some(false));
        assert_eq!(std::fs::read(scratch.0.join("index.log")).unwrap(), before);
    }

    #[test]
    fn enabling_control_keeps_authorization_and_missing_facts_typed() {
        let scratch = Scratch::new();
        let source = "SecRuleEngine On\nSecAuditEngine Off\nSecAuditLogParts AZ\nSecAction \"id:9820,phase:1,pass,nolog,ctl:auditEngine=on\"\n";
        assert!(matches!(
            Engine
                .load(&format!("{source}SecAuditLog ../outside\n"))
                .unwrap()
                .with_configured_audit(&scratch.0),
            Err(ConfiguredAuditError::OutsideRoot)
        ));
        let rules = Engine
            .load(&format!("{source}SecAuditLog index.log\n"))
            .unwrap()
            .with_configured_audit(&scratch.0)
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert!(matches!(
            tx.process_logging(),
            Err(crate::TransactionError::ConfiguredAudit(
                ConfiguredAuditError::Serialization(_)
            ))
        ));
        // A reliable existing empty file is distinct from absent output, selection,
        // and the typed logging error above.
        assert_eq!(tx.audit_decision(), Some(true));
        assert_eq!(std::fs::read(scratch.0.join("index.log")).unwrap(), b"");
    }

    #[test]
    fn same_creation_instant_and_id_append_across_reopen() {
        let scratch = Scratch::new();
        // Fixed inert instant removes wall-clock second-boundary races. No
        // production clock override or process-wide timezone mutation is used.
        let instant = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        for _ in 0..2 {
            let rules = scratch.rules("");
            let mut tx = rules.transaction(request());
            tx.configured_audit_started = Some(instant);
            tx.process_request_headers().unwrap();
            tx.process_logging().unwrap();
        }
        let index = std::fs::read_to_string(scratch.0.join("index.log")).unwrap();
        let rows: Vec<_> = index
            .lines()
            .map(|row| row.split(' ').collect::<Vec<_>>())
            .collect();
        assert_eq!(rows.len(), 2);
        let path = rows[0][rows[0].len() - 4];
        assert_eq!(path, rows[1][rows[1].len() - 4]);
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(
            bytes
                .windows(b"---Z--".len())
                .filter(|w| *w == b"---Z--")
                .count(),
            2
        );
        assert!(index.contains("[14/Nov/2023:") || index.contains("[15/Nov/2023:"));
    }
    #[test]
    fn index_failure_retains_record_and_sticky_failure_without_retry() {
        let scratch = Scratch::new();
        let rules = scratch.rules("");
        let store = rules.configured_audit.as_ref().unwrap();
        let ConfiguredAuditWriter::Concurrent(store) = store.as_ref() else {
            panic!("expected concurrent writer");
        };
        // Controlled local index failure, retaining only test-owned fixture data.
        store.index.lock().unwrap().file = Some(File::open(scratch.0.join("index.log")).unwrap());
        let mut tx = rules.transaction(request());
        tx.process_request_headers().unwrap();
        assert!(matches!(
            tx.process_logging(),
            Err(crate::TransactionError::ConfiguredAudit(
                ConfiguredAuditError::Storage(ConcurrentAuditError::Io {
                    operation: "write index (record retained)",
                    ..
                })
            ))
        ));
        assert!(matches!(
            tx.process_logging(),
            Err(crate::TransactionError::ConfiguredAudit(
                ConfiguredAuditError::PreviousFailure
            ))
        ));
        let mut next = rules.transaction(request());
        next.process_request_headers().unwrap();
        assert!(matches!(
            next.process_logging(),
            Err(crate::TransactionError::ConfiguredAudit(
                ConfiguredAuditError::Storage(ConcurrentAuditError::IndexUnavailable)
            ))
        ));
        assert!(
            std::fs::read(scratch.0.join("index.log"))
                .unwrap()
                .is_empty()
        );
        let (timestamp, _) =
            crate::clock::audit_stamp_at(tx.configured_audit_started.unwrap()).unwrap();
        let compact = crate::audit_timestamp_to_iso(&timestamp).unwrap();
        let path = scratch.0.join(format!(
            "records/{}/{}/{}-apple",
            &compact[..8],
            &compact[..13],
            compact
        ));
        assert!(std::fs::read(path).unwrap().ends_with(b"---Z--\n\n"));
    }
    #[test]
    fn configured_runtime_creation_failures_are_nonfatal_and_transaction_local() {
        let instant = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        let (stamp, _) = crate::clock::audit_stamp_at(instant).unwrap();
        let compact = crate::audit_timestamp_to_iso(&stamp).unwrap();
        for case in ["day", "minute", "record"] {
            let scratch = Scratch::new();
            let storage = scratch.0.join("records");
            directory(&storage).unwrap();
            let day = storage.join(&compact[..8]);
            let minute = day.join(&compact[..13]);
            let blocked = match case {
                "day" => day,
                "minute" => {
                    directory(&day).unwrap();
                    minute
                }
                _ => {
                    std::fs::create_dir_all(&minute).unwrap();
                    minute.join(format!("{compact}-apple"))
                }
            };
            if case == "record" {
                directory(&blocked).unwrap();
            } else {
                std::fs::write(&blocked, b"garden\n").unwrap();
            }
            // Preexisting ordinary fixtures do not interfere with initialization.
            // The host never mutates the authorized tree while a writer is alive.
            let rules = scratch.rules("");
            assert!(rules.configured_audit_diagnostics().is_empty());
            let mut tx = rules.transaction(request());
            tx.configured_audit_started = Some(instant);
            tx.process_request_headers().unwrap();
            tx.process_logging().unwrap();
            let diagnostics = tx.configured_audit_runtime_diagnostics();
            assert_eq!(diagnostics.len(), 1, "{case}");
            assert!(matches!(diagnostics[0], ConcurrentAuditError::Io { .. }));
            tx.process_logging().unwrap();
            assert_eq!(tx.configured_audit_runtime_diagnostics().len(), 1);
            assert!(
                std::fs::read(scratch.0.join("index.log"))
                    .unwrap()
                    .is_empty()
            );
            if case != "record" {
                assert_eq!(std::fs::read(&blocked).unwrap(), b"garden\n");
            } else {
                assert!(blocked.is_dir());
                assert_eq!(std::fs::read_dir(&blocked).unwrap().count(), 0);
            }
            // A different transaction still attempts persistence; an ordinary
            // record-open failure must not globally disable the shared writer.
            let mut next = rules.transaction(request().with_unique_id(b"pear"));
            next.configured_audit_started = Some(instant);
            next.process_request_headers().unwrap();
            next.process_logging().unwrap();
            assert_eq!(
                next.configured_audit_runtime_diagnostics().len(),
                usize::from(case != "record")
            );
            assert_eq!(
                std::fs::read_to_string(scratch.0.join("index.log"))
                    .unwrap()
                    .lines()
                    .count(),
                usize::from(case == "record")
            );
        }
    }

    #[test]
    fn missing_selected_section_facts_are_explicit_not_silently_discarded() {
        let scratch = Scratch::new();
        let rules = scratch.rules("SecAuditLogParts AFZ\n");
        let mut tx = rules.transaction(request());
        tx.process_request_headers().unwrap();
        assert!(matches!(
            tx.process_logging(),
            Err(crate::TransactionError::ConfiguredAudit(
                ConfiguredAuditError::Serialization(crate::AuditTextError::MissingSectionFacts(
                    crate::AuditLogPart::F
                ))
            ))
        ));
        assert!(
            std::fs::read(scratch.0.join("index.log"))
                .unwrap()
                .is_empty()
        );
    }
    #[test]
    fn configured_serial_and_json_bytes_reopen_selection_and_idempotency() {
        for kind in ["Serial", "Concurrent"] {
            for format in ["Native", "JSON"] {
                let scratch = Scratch::new();
                let config = format!(
                    "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType {kind}\nSecAuditLogFormat {format}\nSecAuditLog index.log\nSecAuditLogStorageDir records\nSecAuditLogParts AZ\n"
                );
                let mut expected = Vec::new();
                let headers = [crate::Header {
                    name: b"Host",
                    value: b"basket.invalid",
                }];
                for _ in 0..2 {
                    let rules = Engine
                        .load(&config)
                        .unwrap()
                        .with_configured_audit(&scratch.0)
                        .unwrap();
                    for id in [b"apple".as_slice(), b"pear"] {
                        let mut tx = rules.transaction(
                            request()
                                .with_unique_id(id)
                                .with_headers(&headers)
                                .with_response_status(200),
                        );
                        tx.process_request_headers().unwrap();
                        tx.process_logging().unwrap();
                        let record = configured_record(&tx).unwrap();
                        assert!(record.windows(id.len()).any(|w| w == id));
                        if format == "JSON" {
                            let text = std::str::from_utf8(&record).unwrap();
                            assert!(text.contains("\"http_version\":\"1.1\""));
                            assert!(text.contains("\"hostname\":\"basket.invalid\""));
                            assert!(text.ends_with("}}}\n"));
                        } else {
                            assert!(record.starts_with(b"--"));
                            assert!(record.ends_with(b"---Z--\n\n"));
                        }
                        expected.extend_from_slice(&record);
                        let before = std::fs::read(scratch.0.join("index.log")).unwrap();
                        tx.process_logging().unwrap();
                        assert_eq!(std::fs::read(scratch.0.join("index.log")).unwrap(), before);
                    }
                }
                if kind == "Serial" {
                    assert_eq!(
                        std::fs::read(scratch.0.join("index.log")).unwrap(),
                        expected
                    );
                    assert!(!scratch.0.join("records").exists());
                } else {
                    let index = std::fs::read_to_string(scratch.0.join("index.log")).unwrap();
                    assert_eq!(index.lines().count(), 4);
                    let mut actual = Vec::new();
                    // Group appended segments by path, retaining index row order
                    // and validating the recorded byte lengths and hashes.
                    let mut offsets = std::collections::HashMap::new();
                    for row in index.lines() {
                        let fields: Vec<_> = row.split_whitespace().collect();
                        let path = fields[fields.len() - 4];
                        let len: usize = fields[fields.len() - 2]
                            .trim_end_matches(".000000")
                            .parse()
                            .unwrap();
                        let offset = offsets.entry(path.to_owned()).or_insert(0);
                        let bytes = std::fs::read(path).unwrap();
                        let segment = &bytes[*offset..*offset + len];
                        assert_eq!(
                            format!(
                                "md5:{}",
                                md5::Md5::digest(segment)
                                    .iter()
                                    .map(|b| format!("{b:02x}"))
                                    .collect::<String>()
                            ),
                            fields[fields.len() - 1]
                        );
                        actual.extend_from_slice(segment);
                        *offset += len;
                    }
                    assert_eq!(actual, expected);
                }
            }
        }
        for mode in ["Off", "RelevantOnly"] {
            let scratch = Scratch::new();
            let rules = Engine
                .load(&format!(
                    "SecAuditEngine {mode}\nSecAuditLog index.log\nSecAuditLogParts AZ\n"
                ))
                .unwrap()
                .with_configured_audit(&scratch.0)
                .unwrap();
            let mut tx = rules.transaction(request());
            tx.process_request_headers().unwrap();
            tx.process_logging().unwrap();
            assert!(
                !scratch.0.join("index.log").exists()
                    || std::fs::read(scratch.0.join("index.log"))
                        .unwrap()
                        .is_empty()
            );
        }
    }

    #[test]
    fn configured_serial_typed_serialization_and_write_errors_are_sticky() {
        let scratch = Scratch::new();
        let rules = Engine
            .load("SecAuditEngine On\nSecAuditLog index.log\nSecAuditLogParts AZ\n")
            .unwrap()
            .with_configured_audit(&scratch.0)
            .unwrap();
        let mut incomplete = rules.transaction(Request::new("GET"));
        incomplete.process_request_headers().unwrap();
        assert!(matches!(
            incomplete.process_logging(),
            Err(crate::TransactionError::ConfiguredAudit(
                ConfiguredAuditError::Serialization(
                    crate::AuditTextError::IncompleteConnectionFacts
                )
            ))
        ));
        assert!(matches!(
            incomplete.process_logging(),
            Err(crate::TransactionError::ConfiguredAudit(
                ConfiguredAuditError::PreviousFailure
            ))
        ));
        assert!(
            std::fs::read(scratch.0.join("index.log"))
                .unwrap()
                .is_empty()
        );
        let ConfiguredAuditWriter::Serial(state) =
            rules.configured_audit.as_ref().unwrap().as_ref()
        else {
            panic!("expected Serial");
        };
        // A read-only handle deterministically exercises write failure without
        // special files, tree mutation during writing or permission tricks.
        state.lock().unwrap().file = Some(File::open(scratch.0.join("index.log")).unwrap());
        let mut tx = rules.transaction(request());
        tx.process_request_headers().unwrap();
        assert!(matches!(
            tx.process_logging(),
            Err(crate::TransactionError::ConfiguredAudit(
                ConfiguredAuditError::Storage(ConcurrentAuditError::Io {
                    operation: "write serial record",
                    ..
                })
            ))
        ));
        assert!(matches!(
            tx.process_logging(),
            Err(crate::TransactionError::ConfiguredAudit(
                ConfiguredAuditError::PreviousFailure
            ))
        ));
        let mut next = rules.transaction(request());
        next.process_request_headers().unwrap();
        assert!(matches!(
            next.process_logging(),
            Err(crate::TransactionError::ConfiguredAudit(
                ConfiguredAuditError::Storage(ConcurrentAuditError::IndexUnavailable)
            ))
        ));
    }
    #[test]
    fn configured_serial_initialization_authorization_and_json_errors() {
        for path in ["missing/audit.log", "directory"] {
            let scratch = Scratch::new();
            std::fs::create_dir(scratch.0.join("directory")).unwrap();
            let rules = Engine
                .load(&format!(
                    "SecAuditEngine On\nSecAuditLog {path}\nSecAuditLogParts AZ\n"
                ))
                .unwrap()
                .with_configured_audit(&scratch.0)
                .unwrap();
            assert!(rules.configured_audit.is_none());
            let diagnostics = rules.configured_audit_diagnostics();
            assert_eq!(diagnostics.len(), 1);
            assert_eq!(diagnostics[0].operation, "open configured serial log");
            assert!(std::error::Error::source(&diagnostics[0]).is_some());
            let mut tx = rules.transaction(request());
            tx.process_request_headers().unwrap();
            tx.process_logging().unwrap();
            tx.process_logging().unwrap();
            assert!(!scratch.0.join("missing").exists());
        }
        let scratch = Scratch::new();
        assert!(matches!(
            Engine
                .load("SecAuditEngine On\nSecAuditLog ../audit.log\n")
                .unwrap()
                .with_configured_audit(&scratch.0),
            Err(ConfiguredAuditError::OutsideRoot)
        ));
        let rules = Engine.load("SecAuditEngine On\nSecAuditLog audit.log\nSecAuditLogFormat JSON\nSecAuditLogParts ABZ\n")
            .unwrap().with_configured_audit(&scratch.0).unwrap();
        let mut tx = rules.transaction(request());
        tx.process_request_headers().unwrap();
        assert!(matches!(
            tx.process_logging(),
            Err(crate::TransactionError::ConfiguredAudit(
                ConfiguredAuditError::Serialization(crate::AuditTextError::MissingSectionFacts(
                    crate::AuditLogPart::A
                ))
            ))
        ));
        assert!(matches!(
            tx.process_logging(),
            Err(crate::TransactionError::ConfiguredAudit(
                ConfiguredAuditError::PreviousFailure
            ))
        ));
        assert!(
            std::fs::read(scratch.0.join("audit.log"))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn configured_json_default_and_recommended_sections_are_persisted() {
        for kind in ["Serial", "Concurrent"] {
            for selection in ["", "SecAuditLogParts ABIJDEFHZ\n"] {
                let scratch = Scratch::new();
                let config = format!(
                    "SecAuditEngine On\nSecAuditLogType {kind}\nSecAuditLogFormat JSON\nSecAuditLog index.log\nSecAuditLogStorageDir records\n{selection}"
                );
                let rules = Engine
                    .load(&config)
                    .unwrap()
                    .with_configured_audit(&scratch.0)
                    .unwrap();
                let headers = [crate::Header {
                    name: b"Host",
                    value: b"basket.invalid",
                }];
                let response = [crate::Header {
                    name: b"X-Fruit",
                    value: b"pear",
                }];
                for id in [b"apple".as_slice(), b"pear"] {
                    let mut tx = rules.transaction(
                        request()
                            .with_unique_id(id)
                            .with_headers(&headers)
                            .with_response_headers(&response)
                            .with_response_status(200)
                            .with_request_body(b"apple"),
                    );
                    tx.process_request_headers().unwrap();
                    tx.process_logging().unwrap();
                    let record = configured_record(&tx).unwrap();
                    let text = std::str::from_utf8(&record).unwrap();
                    assert!(text.contains("\"headers\":{\"Host\":\"basket.invalid\"}"));
                    assert!(text.contains("\"headers\":{\"X-Fruit\":\"pear\"}"));
                    assert_eq!(text.contains("\"body\":\"apple\""), selection.is_empty());
                    assert!(text.contains("\"producer\":{"));
                    assert!(text.contains("\"messages\":[]"));
                    assert!(text.contains(&format!(
                        "\"unique_id\":\"{}\"",
                        std::str::from_utf8(id).unwrap()
                    )));
                    let index = std::fs::read(scratch.0.join("index.log")).unwrap();
                    tx.process_logging().unwrap();
                    assert_eq!(index, std::fs::read(scratch.0.join("index.log")).unwrap());
                }
                let text = std::fs::read_to_string(scratch.0.join("index.log")).unwrap();
                assert_eq!(text.lines().count(), 2);
            }
        }
    }

    #[test]
    fn configured_serial_clones_share_complete_threaded_json_appends() {
        let scratch = Scratch::new();
        let rules = Engine.load("SecAuditEngine On\nSecAuditLog audit.log\nSecAuditLogFormat JSON\nSecAuditLogParts AZ\n")
            .unwrap().with_configured_audit(&scratch.0).unwrap();
        std::thread::scope(|scope| {
            for i in 0..8 {
                let rules = rules.clone();
                scope.spawn(move || {
                    let id = format!("fruit{i}");
                    let headers = [crate::Header {
                        name: b"Host",
                        value: b"basket.invalid",
                    }];
                    let mut tx = rules.transaction(
                        request()
                            .with_unique_id(id.as_bytes())
                            .with_headers(&headers)
                            .with_response_status(200),
                    );
                    tx.process_request_headers().unwrap();
                    tx.process_logging().unwrap();
                    tx.process_logging().unwrap();
                });
            }
        });
        let bytes = std::fs::read_to_string(scratch.0.join("audit.log")).unwrap();
        assert_eq!(bytes.lines().count(), 8);
        for i in 0..8 {
            assert_eq!(
                bytes
                    .matches(&format!("\"unique_id\":\"fruit{i}\""))
                    .count(),
                1
            );
        }
        assert!(
            bytes
                .lines()
                .all(|line| line.starts_with("{\"transaction\":{") && line.ends_with("}}}"))
        );
    }
}
