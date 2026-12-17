# Ordinary in-memory multipart filename metadata

T-2509 covers only synthetic public metadata from ordinary multipart text:
`fruit`, `apricot.txt` (a label, never a path), and `plum`/empty values.
The pass/log rules compare `FILES:fruit` and read metadata in phase 3.
There are no actual uploaded files, external requests, persistence, saved uploads,
extraction, official cases, or instrumentation. All body bytes are trusted test
literals held in memory. This is functional compatibility QA, not detection.

## Evidence and reproduction

Found on `e9ec6c860894045d3c6b35faa2c56e82604de12c`:
`before.txt` preserves the phase-2 mismatch. `intermediate-missing-macro.txt`
preserves the subsequently exposed FILES macro error; the final regression
retains both assertions. `after.txt` records two passing focused tests during
implementation; exact published-head checks are separately recorded on the PR.
`native.out` and `native.stderr` are unnormalized original public observations;
timestamps/unique IDs are not compared, and messages remain transaction-local.
Native phase return 1 corresponds to successful processing, not Rust's enum
representation. Both sides continue without disruptive actions, match at phases
2 and 3, and expose filename `apricot.txt`, missing-key empty, name `fruit`, and
size 4/0. The regression also asserts fresh-transaction empty readback and an
ordinary text-only field control.

```sh
sha256sum /opt/modsecurity-v3.0.17.tar.gz
pkg-config --modversion modsecurity
c++ -std=c++17 verification/T2509/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/T2509-native
/tmp/T2509-native > /tmp/T2509-native.out 2> /tmp/T2509-native.stderr
cargo test -p modsec --test request_body_contracts --locked multipart_file_metadata -- --nocapture
cargo test -p modsec --lib --locked multipart
cargo test -p modsec --test request_body_contracts --locked
cargo test -p modsec --test phase1 --locked
cargo build -p modsec --locked
cargo clippy -p modsec --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

`provenance.txt` records archive hash, source hash equality with the archive,
installed pkg-config/runtime library path, and tool versions. Before running,
released `multipart.cc` was inspected: lines 590–621 gate temporary extraction
on keep/save flags; neither is enabled by the fixture. The harness verifies both
flags and zero temporary-file objects. `rules_set_properties.h` constructor
initializes both flags as unset. No configured log files or audit processing
are used; public warning output is captured as stderr. The temporary executable
has a program-chosen path in disposable `/tmp`, unrelated to input labels.

## Design and remaining scope

The parser retains borrowed filename/field labels separately from ARGS. Request
snapshots expose them from body processing onward; FILES_NAMES derives field
labels from the same entries. FILES_SIZES snapshots now survive later phases.
Ordinary FILES/FILES_SIZES keyed macros (dot/colon) and unkeyed metadata macros
use the existing byte resolver, projecting first value or empty. No broad macro
fallback or new file-opening interface is introduced. Explicit host metadata
keeps its existing phase-1 availability; parsed labels are appended to its
rule-facing view and never mutate the caller's request.

No dependencies changed. No unsafe/FFI objects, contracts, generic bounds,
threading guarantees, ownership, or native layouts changed, directly or
indirectly. The added data consists of lifetime-checked borrowed slices in safe
vectors. Existing operator consumers already accept arbitrary byte slices;
their legal input domain and invariants are unchanged. Header-index FFI receives
exactly the same headers. No new or affected §6.4 object was identified.

This is not complete multipart support. Complex disposition syntax, filename*,
empty filename semantics, duplicate labels, keyed FILES_NAMES, and all file
contents/storage variables are outside the measured claim. The gap remains
pending independent verification; see `../gaps/FILES-PLAIN-METADATA-001.md`.
