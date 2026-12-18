# Configured audit persistence

Rule loading remains audit-filesystem-free. Hosts that trust an audit configuration
can explicitly authorize its storage paths with
`rules.with_configured_audit(private_parent)?`. The returned immutable ruleset owns
the synchronous writer; clones share it. `process_logging()` then serializes and
persists each eligible ordinary transaction automatically. No independent store
root, per-transaction sink, explicit serializer or dispatch call is required.

Run the self-cleaning public API example:

```sh
cargo run -p modsec --example configured_audit_garden --locked
```

The host must exclusively control an existing private parent and its descendants
until all ruleset clones and transactions have been dropped. Absolute configured
paths must be beneath the canonical parent; relative paths resolve against that
parent, not the process working directory. Parent components and existing symlinks
are rejected. This is not an arbitrary-path service or protection against concurrent
filesystem mutation. Cleanup is host-owned and only occurs after users are dropped.

## Configuration and behavior

- `SecAuditLogType Serial` (the default) appends Native records or newline-delimited
  JSON directly to `SecAuditLog`. No StorageDir is required; StorageDir and
  `SecAuditLog2` are ignored, including their unused paths. The primary log's parent
  must exist. File creation requests 0666 subject to umask, independently of FileMode.
- `SecAuditLogType Concurrent`, Native or JSON format and `SecAuditLogStorageDir` select the
  record destination. Indexes are optional. `SecAuditLog` and `SecAuditLog2` open for
  append at authorization; existing parent directories are required. When both are
  configured both initialize, but only the secondary receives rows, matching native.
- An initially Off audit engine initializes no writer or paths unless a loaded
  `ctl:auditEngine=on` or `relevantonly` action can enable auditing. Such controls
  prepare the writer at authorization, even in unmatched, chained or removed rules;
  they do not select transactions until executed. An `off` control alone does not
  prepare it. RelevantOnly opens the writer but only selected transactions produce
  records. Overrides remain transaction-local. Authorization and typed logging
  errors still apply; an empty/absent file is not evidence of successful logging.
- Concurrent records use `YYYYMMDD/YYYYMMDD-HHMM/YYYYMMDD-HHMMSS-ID`, using the transaction's
  creation instant projected through the existing local timezone policy. Missing
  IDs receive an engine-owned process-local correlation label; explicit IDs win.
  Ordinary printable basename IDs, including punctuation, are supported; path
  separators and whitespace are not authorized as IDs.
- HTTP index rows retain metadata even with AZ-only records. Each row links the
  exact path, record-segment byte length and MD5. Repeated ID/instant records append;
  each row describes its appended segment (native offset field remains zero).
- `SecAuditLogFileMode` and `SecAuditLogDirMode` accept ordinary octal permissions;
  defaults request 0640 and 0750. Modes are subject to umask and only apply at
  creation, never chmod retained entries. Index creation requests 0666, as native
  fopen does, independently of FileMode. The private parent remains host-controlled.
- Dropping/re-authorizing reopens retained records/indexes for append. One writer
  may own a tree at a time; clones can share the writer across synchronous threads.
  A writer-local Mutex orders complete record/index writes, with no global lock,
  worker or async runtime. No cross-process coordination or durability is promised.
- The default `process_logging` lifecycle stays idempotent: one automatic attempt
  per selected transaction. Record directory/file creation failures are nonfatal,
  retained in `Transaction::configured_audit_runtime_diagnostics()` and reported at
  debug level 1. Repeated logging succeeds without retry or duplicate diagnostics;
  later transactions can still use the writer. Other failed attempts are sticky
  and never blindly retried; subsequent calls return `PreviousFailure`. An index
  failure retains the completed record and disables that store. Drop all users and inspect the private
  tree before recovery. A Serial write failure also disables that writer; its
  operation and original I/O cause remain typed. Initializing multiple paths is not atomic.

## Limits and errors

This integration deliberately does not enable filesystem access merely by loading
rules. Native supports A/B/C/E/F/H/Z and the existing empty D/G/I/J/K placeholders.
JSON supports ordinary A/B/C/E/F/H/Z and inert D/G/I/J/K selections, including
default ABCFHZ and recommended ABIJDEFHZ. B/F preserve ordered duplicate header
members. Native selected F requires an explicit response-header slice (empty is valid)
and complete connection/protocol facts. Configured JSON instead uses v3.0.17's
initial values for absent connection members (empty addresses, zero ports) and an
empty F header object when response headers were not attached. Present facts are
never replaced: invalid UTF-8 or invalid/out-of-range ports still return typed
serialization errors. JSON still requires protocol, Host header and response status.
Configured JSON strips the HTTP/ prefix from the protocol, uses the transaction
creation clock in C-locale %c form, and supplies the effective transaction identity.
The explicit host-context serializer API is unchanged. JSON server_id is a stable
process-scoped label, not native's machine fingerprint; restart/machine identity
parity remains held. Hostname follows the Rust host-supplied Host projection; paired
native probes explicitly supply the same request hostname. Independent native
default-hostname projection remains held. Other serialization errors,
incomplete facts, clock projection and record/index write failures return structured
`ConfiguredAuditError` (wrapped in `TransactionError::ConfiguredAudit` at logging),
not silently dropped records. Error causes are preserved. Record creation failures
instead preserve the operation and original typed I/O cause as transaction-local
nonfatal diagnostics, matching native successful phase returns. Debug messages are
associated with that transaction; exact native wording is not promised. Partial
record writes and index failures remain outside diagnostic-only parity.
Initialization diagnostics are described below.

The existing clock policy restricts process timezone lookup; native arbitrary TZ
paths and locale-specific month names are not claimed. No parity claim covers
intervened/failed inspection, replay-driven repeated logging, unusual IDs, alternate
permission syntax, multiple independent writers, rotation, crash recovery, fsync
or cross-process locking. These are **held**, not passed. See
`verification/configured-audit/REPORT.md` and
`verification/gaps/AUDIT-CONFIGURED-RUNTIME-RESIDUALS-001.md`.

The older `ConcurrentAuditStore::create` remains unchanged by default: independently
chosen fresh root, exclusive files, 0700/0600 and safe TSV index. Its HTTP index
sink remains separately opt-in. See [concurrent-audit.md](concurrent-audit.md).

### Nonfatal writer initialization diagnostics

After explicit authorization, Serial log-open, index-open and storage-directory creation failures
are nonfatal native-compatible initialization failures. This includes missing
index/storage parents, directory-as-index destinations and a regular-file storage
parent. Authorization succeeds; inspect `RuleSet::configured_audit_diagnostics()`
for the path, operation and original `io::Error`. Display distinguishes
`Failed to open file` from `Not able to create directory`. Initialization does not
recursively create missing parents.

The writer remains disabled: all phases can run, but no records are stored, even
if the destination becomes available later. Explicit re-authorization retries
initialization. An already opened index can remain empty if secondary-index or
storage initialization fails. Parsing alone still performs no I/O. Configuration,
path-authorization and path-inspection failures remain fatal; an ordinary file
blocking an authorized descendant path is an initialization failure, not an escape.
Runtime record directory/file creation failures use the separate transaction-local
nonfatal diagnostic API above. Runtime record/index write failures retain their
existing typed/sticky behavior; partial writes, recovery and replay remain held.

Selected H support and limits: [audit-section-h.md](audit-section-h.md).

### Serial/JSON example configuration

After creating an exclusively owned private parent, load the following text and
call `with_configured_audit(parent)` before creating transactions:

```apache
SecAuditEngine On
SecAuditLogType Serial
SecAuditLogFormat JSON
SecAuditLogParts AZ
SecAuditLog audit.jsonl
```

See `verification/audit-configured-writers/REPORT.md` for finite paired evidence,
normalization, preserved differences and reproduction commands. No complete
configured-output or JSON compatibility claim follows.

### Storage file diagnostic visibility

A regular file **at** `SecAuditLogStorageDir` is accepted during writer
initialization (native accepts mkdir EEXIST). Each eligible transaction then
fails to create its day directory: logging succeeds, no record/index row is
written, and Rust retains the typed I/O cause in
`configured_audit_runtime_diagnostics()`. A file blocking a **parent** of that
path instead produces an initialization diagnostic and leaves the writer disabled.

Native reports record-creation failures only through a level-1 debug event.
With no debug destination or level 0, native has no printed runtime diagnostic;
its parser error stays empty. Rust's debug projection has the same gating, but
its structured host error view remains available regardless of debug settings
(§6.1). Printing that view in a verification client is not native log output.
Do not drop errors to make those unlike channels look identical. See
`verification/audit-storage-visibility/REPORT.md` for paired exclusion evidence.
