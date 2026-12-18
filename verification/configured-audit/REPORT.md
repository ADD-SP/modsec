# Configured concurrent audit persistence (T-2722)

Baseline d2672995639f1db0fa05c2ce44bb4bb8aa9081f6, post PR #1308.
Fresh ordinary public API apple/pear pair: native creates index.log and records
on processLogging, Rust accepts the same directives but creates neither on
process_logging. Inputs are embedded in reference.cc and the permanent
configured_audit_garden example. Raw baseline observations and environment are
adjacent. No native source changes or instrumentation, network, hooks or
non-private storage were used.

Commands:
```
c++ -std=c++17 verification/configured-audit/reference.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2722-native
/tmp/t2722-native > verification/configured-audit/native-baseline.txt
cargo run -p modsec --example configured_audit_garden --locked > verification/configured-audit/rust-baseline.txt
```

Design: preserve no-I/O configuration loading and the safe default TSV host
adapter. Add explicit host authorization of a private storage parent to RuleSet,
resolving the actual configured paths within it once. Its transactions then
serialize and persist selected records automatically at logging, using native HTTP
indexes, record append/reopen behavior and transaction-creation civil time.
No caller-created per-transaction sink or independent record root is needed.
Authorization is a Rust API integration boundary, not inferred from rule text.
Unsupported serialization must fail explicitly, not silently drop selected logs.
This task does not claim full serializer parity or close unrelated gaps.

## Implementation and fresh AFTER matrix

`RuleSet::with_configured_audit(private_parent)` authorizes the configuration's
actual storage/index paths once, after parsing. Relative paths bind to that parent;
absolute paths must be descendants. Existing symlinks and parent components are
rejected. Hosts exclusively own the private tree; no rule alone grants file access.
The returned ruleset shares a synchronous writer across clones, without a runtime
or global lock. Its transactions automatically serialize, append and index eligible
ordinary Native records on process_logging. Timestamps come from transaction
creation; IDs omitted by the host get existing process-local correlation labels.

The default host-created ConcurrentAuditStore remains fresh-root/exclusive-create,
0700/0600, TSV. Only the separately authorized configured mode appends/reopens
records, requests native 0750/0640 (or ordinary configured octal modes), opens
indexes with native fopen-like 0666 creation mode subject to umask, and emits native
HTTP rows. Both configured indexes initialize, but native directs rows only to the
secondary when both exist. Index-free storage also writes records. Initially Off
initializes no writer; RelevantOnly initializes but does not write unselected
transactions. Clones share a writer; a fresh sequential authorization reopens it.

Sources: current reference.cc and crates/modsec/examples/configured_audit_garden.rs.
Baseline source is preserved in commit f9113cf961829095ed007eb6c401c1079d951b6d;
use that commit's clients to reproduce raw baseline, not the updated AFTER clients.
The AFTER clients use the same eight indexed/selection variants plus storage-only:
plain, repeat ID, drop/reopen, secondary with primary, secondary-only, storage-only,
explicit 0600/0700, Off, RelevantOnly. Each case loads once (reopen loads twice),
processes two inert GET /garden transactions using public documentation endpoints,
and lists only its private tree before self-cleanup. No source instrumentation or
reference modifications were made. The reference client's empty-file printing was
corrected to avoid ostream rdbuf setting failbit and truncating subsequent receipts;
no official engine/data was modified.

```
c++ -std=c++17 verification/configured-audit/reference.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2722-native
/tmp/t2722-native > verification/configured-audit/native-after.txt
cargo run -p modsec --example configured_audit_garden --locked > verification/configured-audit/rust-after.txt
python3 verification/configured-audit/compare.py
```

`comparison.txt`: nine cases, 14 stored transactions, 12 index rows agree within the
bounded range. The checker validates complete case manifest, all indexed path/
length/MD5 associations, full consumption of concatenated records after repeated
ID append, secondary selection, Off/RelevantOnly, and ordinary mode bits. It
compares AZ bytes and full HTTP prefixes after normalizing generated boundaries and
civil clock labels. Private root names and date directories are not compared;
actual row paths must still resolve to the printed records. Record byte lengths
and MD5 are validated independently on each side, not compared across generated
boundary lengths. IDs, HTTP method/URI/protocol/status/body length and endpoints
are retained. No rule matches, captures, messages or interventions occur in this
matrix. Native phase success integers correspond to successful Rust Results;
phase-failure diagnostic parity is not claimed.

Checker self-tests include an exact normalization known-answer, distinct-ID
control, and three broken-receipt rejection controls (manifest, digest, terminator).
This is a bounded receipt checker, not a general differential verification tool.
Permanent normal/boundary/error regressions cover default lifecycle idempotency,
configured roots, relative paths, generated IDs, punctuation IDs, index-free output,
retained modes, fixed-instant append across reopen, incomplete facts, unsupported
sections, private-parent mismatch, missing index parent, sticky index failure and
retention. Private fault fixtures are internal safe-Rust tests only.

## Held scope and intentional boundaries

See AUDIT-CONFIGURED-RUNTIME-RESIDUALS-001 and bilingual docs/configured-audit.*.
Serial/JSON configured writers, general sections/default full serializers,
intervened/failed inspection, repeated logging/replay native effects, non-ordinary
ID/permission syntax, timezone/locale variants, multiwriter/cross-process locking,
rotation and crash durability are **held**, not passed or compatible. Existing
serializer failures become explicit ConfiguredAuditError/TransactionError at
logging. Failed attempts never automatically retry partial persistence; an index
failure retains its complete record and disables later writes on that store.
Initialization may retain partially initialized paths. Cleanup remains host-owned.
The new writer uses existing selection and serializers; no test-name, ID, expected
output or fixture-path recognition is present in production code.

## Unsafe / FFI and dependency inventory (§6.4)

No dependencies, Cargo.lock, build scripts, C sources, unsafe blocks, unsafe
functions/methods, unsafe impls or FFI contracts change. New production operations
are safe Rust: RuleSet::with_configured_audit,
concurrent_audit::{authorized_path,append_file,directory_with_mode,
ConcurrentAuditStore::persist,ConfiguredAuditError}, and clock::audit_stamp_at.
ConcurrentAuditStore/Index add ordinary append/optional-index state guarded by the
existing per-store Mutex; Send/Sync remain compiler-derived. RuleSet::transaction
samples SystemTime and optionally calls existing safe EffectiveUniqueId::prepare;
transaction_with_correlation preserves an already generated identity.
Transaction::process_logging_inner calls the safe serializer and writer after
existing audit selection, and new typed errors map to observation categories.
The statement PEG grammar admits the three new directive names; Engine's lowering
retains their values. No evaluation FFI input representations, ownership, lifetimes,
threading contracts, PCRE/native detector wrappers or process-clock wrappers change.
The local clock projects through the already-locked tz-rs safe API. No project-owned
unsafe object is directly or indirectly affected under this impact analysis.
Existing FFI-backed rule evaluation still executes unchanged before persistence;
this inventory is not an independent safety proof or clearance.

## Author validation ledger

Inherited Cargo target flags and shared warmed target were retained. All commands
below use the image's stable Rust unless explicitly nightly, local inert fixtures,
and no reference instrumentation. No dependency/lockfile changes.

- `a2ee3ed281f50411853a8ad944f17ef61321c71f`: targeted audit harness
  configured-runtime tests (8) and configured storage unit tests (3) passed.
- Same revision: `cargo test --workspace --locked --offline` passed all recorded
  test targets; `cargo run -p modsec --example three_transactions --locked --offline`
  passed GET/POST/GET with 403 only for POST; fresh nine-case native/Rust pair and
  checker passed. Nightly formatting passed. Background job
  `job-0000000000004779`, full raw log artifact
  `1cf4ab2d-0b76-4cc9-877e-d0b0640947a6`; fresh native receipt artifact
  `bcc0fdd6-dfd5-4dea-af58-2bbe5bfc04e0`, Rust receipt
  `d6789916-3af2-43a2-8a7d-540bd78de66a`.
- That job overall failed solely on Clippy's items-after-test-module lint.
  `ec607e9e154a281af5bbcb4fe946e8ffb7d12258` moves audit_stamp_at before the
  clock test module without semantic edits. `cargo clippy -p modsec --all-targets
  --locked --offline -- -D warnings` then passed, artifact
  `2ea9e673-4884-40c4-ad0e-0e3a342f6566`. `cargo test -p modsec --lib clock::
  --locked --offline` passed (8 parent tests, plus their child-process checks),
  and `cargo +nightly fmt --all -- --check` passed. These results are reused
  for subsequent report-only edits.
- Clean affected build: separate `clean=true` container, exact a2ee3ed checkout
  imported from a local Git bundle, `cargo build -p modsec --locked --offline`
  in a fresh isolated build directory passed. Log artifact
  `90d6c968-0734-46bc-9d90-0eefd082ce39`. The later code relocation is build-equivalent.
  **Environment incident:** the first clean `cargo build --locked` attempt
  unexpectedly contacted the package registry for missing cached crates. It is
  excluded from offline validation, disclosed to Driver, and followed by the
  explicit offline fresh-directory build above. No external target traffic,
  probes, credentials or official data changes were involved.

Independent reviews/merger and their chosen native cases remain pending at author
publication; author tests are not substitutes. Held compatibility scope remains
as registered above, not passed by the broad regression run.
