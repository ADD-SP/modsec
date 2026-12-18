# Ordinary concurrent HTTP audit index (T-2710)

Implementation PR: https://github.com/ADD-SP/modsec/pull/1308.

Author investigation, **not independent confirmation**. Baseline:
`4b2983b6abd299c994b16e61fbe87220d420b42a`.
Production-code verification revision:
`45af537fdfdd49a3bdb3f9d19a2a9c707de81c86` (subsequent changes are
regression/evidence/documentation only). Gap: AUDIT-HTTP-INDEX-001.

## Reproduction and root cause

In a scratch checkout of baseline, run:

```sh
cargo run -p modsec --locked --example concurrent_audit_garden
```

`rust-baseline.txt` retains the exact output: two ordinary public-API Concurrent
On AZ transactions serialize genuine records, but their index contains only
ID/relative-path/length/MD5 TSV. `native-baseline.txt` is the unchanged existing
`verification/concurrent-audit-storage/reference.cc` consumer on unmodified
v3.0.17: equivalent GET /garden transactions produce HTTP metadata index rows.
The original finding and prior archived evidence remain linked in the Gap.

Root cause: an arbitrary-record byte sink cannot recover HTTP facts omitted from
AZ; its ID/compact-time factory also lacks the UTC offset. No serializer repair
or parsing AZ can supply the missing metadata. The existing TSV reader contract
must remain available.

The fix adds `Transaction::http_audit_index`, an eligible-finalization snapshot
independent of part selection, and `ConcurrentAuditStore::http_sink`, an opt-in
formatter sharing the existing storage/locking/error path. It uses retained
HTTP bytes, first matching request-header values, strict case-sensitive Basic
auth user decoding, local civil time with explicit signed offset, and the actual
written record's absolute filename, byte count and digest. Body length models
the native appended stream's media/limit policy, including access Off; it is
not Content-Length or inspected response length. Existing `sink` still emits
unchanged TSV. No configured path is opened automatically and no native library
is linked into production. No dependencies, FFI contracts or custom unsafe code
are added or changed. The new methods call safe Rust snapshot/transformation,
MD5 and existing std filesystem/mutex APIs only.

## Native evidence

```sh
c++ -std=c++17 -Wall -Wextra -Werror verification/concurrent-audit-storage/reference.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2710-reference
/tmp/t2710-reference
c++ -std=c++17 -Wall -Wextra -Werror verification/audit-http-index/reference.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2710-http
TZ=America/St_Johns /tmp/t2710-http
c++ -std=c++17 -Wall -Wextra -Werror verification/audit-http-index/variants.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2710-variants
TZ=Asia/Kathmandu /tmp/t2710-variants
```

Raw receipts are `native-baseline.txt`, `native-http.txt`, and
`native-variants.txt` (the latter deliberately contains a non-UTF-8 username).
All consumers use private mkdtemp directories, synthetic connections and public
native APIs, then remove the tree after native owners drop. No network traffic,
instrumentation or source modifications. pkg-config: 3.0.17; runtime:
ModSecurity v3.0.17 (Linux). The Appendix A archive hashes to
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
`src/transaction.cc` compares byte-identical to its archive entry.

The 12 focused variants cover present/absent Host/Referer/User-Agent, decoded
user, method/URI/version, status 207/209, body 4/2/0, response access On/Off,
ProcessPartial/Reject, selected/unselected/cleared media, empty/invalid/lowercase
Basic auth, non-UTF-8 decoded username, and negative/positive fractional-hour
offsets. Raw native rows agree with the permanent Rust expectations for all
these fields. Compare semantic fields preserving order and both Referer
occurrences. Normalize only run-dependent civil timestamp, generated framing
boundary, private root, and consistently map the synthetic transaction IDs.
Native size/digest are associated with its own raw retained record, not compared
literally with a differently framed Rust record. Rust's known 97-byte genuine AZ
record has independently fixed MD5 `41dd920feb483737a4cae6e02e26b521`.
No complete-format or all-input compatibility proof is claimed.

## Permanent regressions and checks

Selectable cases live in the existing shared `audit_harness` binary:

- `concurrent::http_index_az_snapshot_fields_and_absent_headers`: genuine AZ
  serialization/delivery, exact HTTP prefix, local date/offset, filename, length,
  fixed digest, record readback and pre-finalization absence.
- `concurrent::http_index_response_stream_and_auth_variants`: the ten public
  native variant inputs above, with byte-preserving username checks.
- `concurrent::http_index_errors_and_parallel_identity_association`: missing
  identity, invalid calendar/offset, eight bounded parallel transactions, row,
  URI, ID and file association. Existing TSV, empty/boundary, duplicate-file,
  destination and index-failure tests are retained.

Commands (all pass; inherited GNU `-D warnings`, no RUSTFLAGS replacement):

```sh
cargo test -p modsec --locked --test audit_harness concurrent:: # 6 tests
cargo test -p modsec --locked --test audit_harness             # 58 tests
cargo test -p modsec --locked --lib                            # 321 tests
cargo run -p modsec --locked --example three_transactions      # GET/POST/GET: Continue/Deny403/Continue
cargo build -p modsec --locked                                # fresh clean container
cargo clippy -p modsec --locked --all-targets -- -D warnings
cargo +nightly fmt --all -- --check
```

Targeted tests ran first. Clean build artifact
`fb6ec7a8-e30a-484c-83a7-78754d2dd85f` includes full revision, environment,
compiler and output: a fresh `clean=true` container, no preheated target or
sccache, exact code revision checked out via local Git bundle, no inherited
workspace artifacts. rustc/cargo 1.100.1; rustfmt 1.12.0-nightly
(cb1dc3302d 2026-12-11). First Clippy found byte-char-slice and collapsible-if
style errors; these were fixed, then all affected checks rerun. The mistaken
`minimal` example invocation was replaced with the actual `three_transactions`
entry point; it passed. No unaffected workspace suite was rerun. Initial
combined successful logs: `4f364c29-6d6f-43a2-a8f0-c8207a1c6bf9`; final logs
are linked in the PR/task checks (artifact
`d85d8326-55b3-4904-81ba-b0ffc36ab3c7`).

## Boundaries and remaining work

Independent review/comparison is pending; the Gap is **not closed**. The native
schema is opt-in, with default TSV preserved intentionally. Storage permissions,
private host-owned tree, ID/timestamp bounds, no reopen/fsync/crash atomicity,
no cross-process lock and retained-record-on-index-error remain unchanged.
Host supplies consistent identity/time to its record serializer and sink.
No automatic rule-path persistence, arbitrary native filename layout or streaming
response append API is implemented. Raw control/NUL HTTP fields, exotic auth
layouts, interrupted/partial phase lifecycles and locale-specific month names
are not claimed as verified parity. These are bounded ordinary complete-host
transaction comparisons, not whole audit-storage gap closure.

## Review baseline correction

The original task started at `4b2983b6abd299c994b16e61fbe87220d420b42a`.
While it was implemented, main advanced through `97abd4667b0c302b341439b8d8e7a1315b66a609`
to `bf61480a6a58eea5d512fc8faf834f632f78112b`. A direct two-tree diff against
the newer base included absent main changes as apparent reversions. The
branch has now merged `bf61480a6a58eea5d512fc8faf834f632f78112b` without conflicts.
All main PCRE admission/zero-limit handling, query candidate ordering, tests,
and evidence are preserved. The actual diff against that main has only the
13 HTTP audit index implementation/test/documentation/evidence paths. No
regex, statement, evaluation or dependency files differ from that base.
Trailing blanks after the diagnostic `LOAD 0` lines in the three native
receipts were removed for whitespace hygiene; no HTTP row or record bytes
were modified. These diagnostic-only trims are the sole receipt normalization
added here. The §6.4 inventory is unchanged: no newly added, modified or
indirectly affected unsafe/FFI object in this audit-only delta.


## Incremental submission-lifecycle review

Reviewer 6531 raised a possible missing submitted-body path at head
`5ae3819097d884cd892e4f3d7482272f499cebae`. Inspection and a new executable
regression distinguish the appended host stream from the inspection snapshot:

- `submit_response_body` first assigns
  `self.request = self.request.with_response_body(body)` before selecting and
  retaining inspection bytes. `Transaction::response_body()` delegates to that
  updated request; the original Request supplied by the host is not the current
  transaction's immutable value after submission.
- `submit_response_body_segments` coalesces multiple pieces into caller-owned
  storage and delegates to the same method. The retained snapshot is not the
  native appended stream: access Off retains zero inspection bytes but native
  still reports four appended bytes in the existing `off` receipt.
- New selectable test
  `concurrent::http_index_submitted_response_bodies_and_segments_preserve_stream_length`
  starts without an attached body, submits `pear` either whole or as `pe`/`ar`,
  asserts the public input and retained projection separately, runs phase four
  and logging, and asserts the emitted HTTP row. It covers On, Off, ProcessPartial,
  Reject, unselected media and cleared MIME types (12 transactions).
- Native comparison basis is the ordinary `variants.cc` append of exactly
  `pear`, after response headers and before phase four. Its retained raw rows
  give lengths On=4, Off=4, ProcessPartial=2, Reject=0, unselected=0, cleared=4.
  Coalescing Rust segments changes no native configuration or effective input.
  No new native behavior or broader lifecycle parity is claimed here.

The new regression passes without any production behavior change. Replacing the
host input with `response_body_snapshot` would introduce an Off regression,
not fix this reported case. A production comment now makes the distinction
explicit. The prior coverage omission is corrected; the premise that submission
only updates the snapshot is not supported by the actual method or executable
result. No unsafe/FFI object or dependency change is introduced.
