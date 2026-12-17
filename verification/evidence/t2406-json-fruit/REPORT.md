# T-2406 participating-author JSON BEFORE

This is author-team design/measurement, NOT independent verification.

Verified Rust endpoint: `499c38247b7d8630c73548439b1f9694ecc49d76` (printed before and after measurement). Current checkout remains unmodified. Installed reference runtime reports `ModSecurity v3.0.17 (Linux)` and pkg-config `3.0.17`. Archive SHA-256 is the mission-required `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. All three retained reference sources were extracted from that original archive and byte-compared equal to installed source: transaction.cc, audit_log.cc, serial.cc. No instrumentation or reference source edits.

## Scope and outcome

Shared physical `fixtures/cases.tsv`, body files and `AZ.conf`/`ACEZ.conf` are read by the native client and the Rust baseline loader. Configurations differ only by selected parts and corresponding disposable destination; all policy-free settings/body-access flags are explicit. There are no rules, so no rule messages. Native creates one immutable ruleset per selection and executes the ordered apple/pear/plum/lime/mango/kiwi sequence in one process. Inputs use inert labels and documentation-only addresses; no network is used.

Each native transaction executes connection, URI, request headers, optional append, request body, response headers, optional append, response body, logging. Every called public phase/append returned 1. Records are actual `processLogging()` Serial JSON file output, not a separately generated `toJSON()` surrogate. Destinations are restricted to this newly created mode-0700 disposable directory. No destination exists in production Rust.

Six actual records pass exact key-set/type and parsed-value assertions: mandatory A/Z envelope, selected C/E ordinary quoted/backslash literal text, selected explicit-empty body, selected absent body attachment, unselected populated body, and a fresh later distinct body. Selected empty and absent both emit empty strings (not absent/null); unselected bodies have no key. Every unique_id and URI retains its own fruit association, and no body leaks into another transaction. Host port/client port/http_code are JSON numbers, is_interrupted is boolean, other scalar fields are strings; no messages/producer/header keys occur without their sections.

Native server_id is equal across all six records; timestamp is also equal in this bounded same-second run. `normalize.py` preserves these equality classes with first-occurrence tokens, retains raw values in `.audit`, and never rewrites unique_id, addresses, URI, body or other deterministic values. It does not normalize JSON spelling: it parses values and rejects duplicate keys. The native source calls UniqueId::uniqueId() inside toJSON; observed equality is disclosed, not inferred to be guaranteed forever. Future reruns may produce more than one timestamp/server-id class; retained classes are not collapsed.

Rust baseline accepts neither shared JSON configuration: both return typed `LoadErrorKind::Unsupported` at format configuration. Therefore no Rust transaction or JSON path exists to compare BEFORE; no Native substitution or fabricated record is used. This repeats only the necessary baseline for this new six-record structural/association paired matrix; earlier repository simple format and empty-body support evidence was inspected, not rerun separately.

## Build/check inventory

* `g++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2406-json-fruit-native`: passed.
* `/tmp/t2406-json-fruit-native /tmp/t2406-json-fruit`: passed, six records.
* `cargo build -p modsec --locked` at the verified Rust endpoint: passed; inherited Cargo configuration retained.
* Initial direct `rustc --extern ...` client link failed because target/debug/deps was unavailable. Failure retained in `raw/rust-before-build.log`; no engine failure asserted.
* Recovery: temporary external Cargo client with path dependency, copied repo lock, offline resolve then `cargo build --offline --locked --manifest-path /tmp/t2406-json-fruit-client/Cargo.toml`: passed. Exact resulting client lock retained as `client.Cargo.lock`. No repository or dependency edits.
* Temporary Rust baseline client: passed, two explicit typed rejections.
* `python3 normalize.py before`: passed native structure/type/value/association assertions and Rust rejection assertions.
* No Rust unit/integration regressions, Clippy, formatting or clean-build checks are claimed by this measurements-only assignment.

## Reproduction

Use a checkout at the exact SHA above. Copy this evidence directory into a newly created private temporary directory, remove **only copied** `raw/native-AZ.audit` and `raw/native-ACEZ.audit`, and run `bash reproduce.sh CHECKOUT 499c38247b7d8630c73548439b1f9694ecc49d76`. The generator regenerates identical synthetic content and adapts only absolute temporary destination paths. The original `fixtures.sha256` covers the actually measured physical inputs, not the future relocated path config. Use the retained original copy for original hashes. Native original source archive and installed original are required by Appendix A. No compiled object or executable is retained in this evidence directory.

## Limits and handoff

This intentionally excludes H, B/F, unsafe-specific tests, byte encodings outside ordinary ASCII text, body truncation/limits, lifecycle shortcuts, actual policies, interventions, destinations beyond private native reference files, and production libmodsecurity. It is not a complete compatibility claim. AFTER awaits a concrete author-saved checkpoint/API message and will adapt only Rust client glue; native/BEFORE will not be repeated merely due to source edits. Author owns preserving this evidence in Git and full applicable regression/check evidence including actual §2.1. New serialization must reconcile indirect §6.4 reachability: ordinary body processing can reach pre-existing optional FFI-backed operators/transformations through Engine phases; introducing serialization does not itself establish an unsafe change, but author/reviewer must inspect actual changed call graph and identify affected objects rather than assume safe-only changes automatically exempt all indirect paths.
