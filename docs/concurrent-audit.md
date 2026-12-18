# Opt-in concurrent audit storage

`modsec::concurrent_audit::ConcurrentAuditStore` is a synchronous host adapter for
`Transaction::dispatch_audit_record`. Rules still never open audit paths. The host
explicitly creates a store in a **nonexistent child of its own isolated private
scratch directory**, binds a Concurrent `AuditDestination`, and borrows a sink per
transaction. The rule destination path is only an opaque routing token.

See the runnable, self-cleaning synthetic example:

```sh
cargo run -p modsec --example concurrent_audit_garden --locked
```

The normal sequence is: load once, share the immutable rules/store, process each
transaction through logging, serialize its eligible record, call
`store.sink(id, "20261218-120000")`, then dispatch that record to the sink. For the
currently supported ordinary Native sections, `serialize_audit_serial` can produce
the bytes even when routing is Concurrent. Existing Serial delivery and custom
sinks are unchanged. Before finalization, with auditing off, or without a configured
destination, dispatch still returns `None`; no store write occurs.

## Storage contract

- The host supplies matching record identity/time and sink metadata. IDs are 1–128
  ASCII alphanumeric, underscore or hyphen characters. Timestamp labels have exactly
  the structural form `YYYYMMDD-HHMMSS`; the adapter does not validate calendar dates
  or consult a clock/timezone. It never parses or rewrites supplied record bytes.
- Layout: `YYYYMMDD/YYYYMMDD-HHMM/YYYYMMDD-HHMMSS-ID`. Files use exclusive creation;
  repeated ID/time pairs return an error, never append or overwrite. Independent
  IDs may share the same timestamp. An empty record is allowed.
- `index.tsv` has one row per successful write:
  `id<TAB>relative_path<TAB>byte_length<TAB>md5:lowercase_hex<LF>`. MD5 is correlation
  metadata, not an integrity/security guarantee. The index associates exact stored
  bytes, length, path and ID. **It is not the native HTTP-metadata index format.**
- Unix roots/subdirectories request mode 0700 and files 0600 (subject to umask).
  On other platforms host directory/access controls apply. There is no permission
  directive emulation. The host must exclusively control the parent and tree, with
  no concurrent external mutation; this is not an arbitrary-path storage service.
- `ConcurrentAuditStore` is Send + Sync. A per-store mutex synchronizes complete
  record/index writes and directory creation for bounded synchronous threads.
  There is no process-global lock or background runtime. Shared-store writes are
  serialized, not parallel disk I/O. Use one store per root; no cross-process use.
- Files and index are flushed to the OS, not fsynced. Successful return means both
  writes completed, not crash durability or a multi-file atomic commit. No rotation,
  quotas, reopen/restart, distributed coordination or asynchronous I/O is supplied.
- Creation fails if the root exists. File/directory errors retain their underlying
  `io::Error` in `ConcurrentAuditError`. A record-write failure attempts to remove
  its partial file. An index-write failure retains the completed record, may leave
  a partial index row, and disables subsequent writes on that store. Recover by
  inspecting the host-owned tree after dropping all users; do not blindly retry.
- Dropping the store closes handles but retains files. The host deletes only its
  owned scratch tree after all transactions/sinks/store users finish. No implicit
  cleanup or external command hooks run.

## Compatibility boundary

Native v3.0.17 produces per-transaction files in the same date/minute/second-ID
hierarchy and indexes their paths, lengths and MD5. This partial adapter delivers
that meaningful storage capability but uses a deliberately smaller index schema,
explicit host timestamps/IDs, fresh-root ownership and exclusive creation. Native
repeated-ID append behavior, native full HTTP index fields, automatic configured storage,
secondary indexes and storage permission directives remain unsupported. Record
serialization retains its existing section/format limitations. Do not infer full
native Concurrent compatibility from typed routing or from this adapter.

The evidence and fresh ordinary apple/pear public-API comparison are in
`verification/concurrent-audit-storage/REPORT.md`; independent confirmation remains
pending. Regression tests cover host opt-in, selection/lifecycle, bounded eight-thread
use, exact bytes/index metadata, boundary IDs, duplicate creation and index errors.


`SecAuditLogStorageDir` is accepted with native ordinary path validation and
retained by `RuleSet::audit_storage_dir()` (last value wins, None if absent).
It does not open/create any path, alter the opaque destination token, or bind the
store automatically. The host still explicitly chooses a private root in
`ConcurrentAuditStore::create`; accepting configuration is not authorization.
Runtime and HTTP-index differences are tracked in AUDIT-STORAGE-DIRECTIVE-001 and
AUDIT-HTTP-INDEX-001; see `verification/audit-storage-residuals/REPORT.md`.
