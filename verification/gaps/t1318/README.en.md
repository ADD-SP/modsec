# T-1318 native nominal JSON measurement — 2026-12-15

## Scope and provenance
Participating designer agent-3190; native measurement only, not independent verification and not a Rust comparison. No repository edits, engine changes, instrumentation, network traffic or security testing. All calls are offline public C++ API calls with valid synthetic fruit JSON. No production linkage is proposed.

Task context checkout: 0de2b4d3d8b0eecb1184a6a0af50513725fe5749. This is context only, not a Rust version tested. Author agent-3185 must integrate these files, its own Rust client/raw observations and exact tested SHA into verification/gaps before claiming paired evidence.

Native /usr/local public ModSecurity v3.0.17; archive SHA256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. Runtime whoAmI and pkg-config both identify 3.0.17. Installed and source-build shared-library SHA256 e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0. All 1453 archive C/C++ source/header files matched the local source tree, with none missing (source-identity.txt). No native source or library edits were made. environment.txt records Debian 13, compiler, linked libraries, enabled options and relevant environment. Library linkage includes YAJL and libxml2; no XML test was run.

## Physical rules and input
Use common.conf itself, not reconstructed rule text, for both clients. SHA256:
a7ef0533a39258a72c336882688039e1b2619bb24d1e52f8ed586dc732621bc7

The file explicitly enables request body access, sets total limit 1024, no-files limit 16 and Reject action, and selects JSON in phase 1 only for Content-Type application/json. Response body access and audit engine are explicitly Off. It logs public variable values and count probes in phases 1 through 5. Phase 4 markers do not execute with response body access Off; this is recorded, not treated as coverage.

Each transaction calls processURI("/fruit?q=plum", "POST", "1.1") (URI, method, version in that order). Content-Length is the exact body byte count, with no newline:
1. below.json: {"fruit":"fig"} — 15 bytes, application/json
2. equal.json: {"fruit":"pear"} — 16 bytes, application/json
3. over.json: {"fruit":"peach"} — 17 bytes, application/json
4. fresh_equal: equal.json again, new transaction, shared rules
5. plain_over: over.json, text/plain (no JSON selection)
6. fresh_below: below.json again, new transaction, shared rules

native.cpp is retained alongside the compiled executable native. It calls connection, URI, header addition, request-header processing, append body, body processing, response headers/status200, response body, logging. It queries intervention after each call and frees returned intervention strings. It reads retained public tx.m_rulesMessages through modsecurity/rule_message.h, printing m_rule.m_ruleId, phase, m_message and m_data. No private data access or instrumentation.

## Actual observations
The common configuration loaded 36 rules with empty parser error. Every one of the ten public calls per case returned 1; every intervention query returned false, status=200, disruptive=0, pause=0, empty URL/log. Exceeding this no-files cap did NOT cause an automatic host rejection in these cases, even with Reject explicitly configured.

For phases 2, 3 and 5:

| case | ARGS:json.fruit | &ARGS | &ARGS_POST | REQBODY_ERROR | REQBODY_PROCESSOR_ERROR | INBOUND_DATA_ERROR | ARGS_COMBINED_SIZE |
|---|---|---:|---:|---|---|---|---:|
| below/fresh_below | fig | 2 | 0 | 0 | 0 | 0 | 18 |
| equal/fresh_equal | pear | 2 | 0 | 0 | 0 | 0 | 19 |
| over | absent | 1 | 0 | 1 | present empty | 1 | 5 |
| plain_over | absent | 1 | 0 | 0 | 0 | 0 | 5 |

&REQBODY_ERROR and &REQBODY_PROCESSOR_ERROR are 1, including the present-empty value in the over case. &ARGS:json.fruit distinguishes absent (0) from a parsed value (1). REQBODY_PROCESSOR is JSON in selected cases and present-empty in the plain case (&REQBODY_PROCESSOR=1 in all cases). Query ARGS:q=plum remains available. Native JSON fields use the json. prefix and are in ARGS, not ARGS_POST. ARGS_NAMES macro expansion here gives the first value q, not a full name enumeration.

Over-cap REQBODY_ERROR_MSG is exactly:
Request body excluding files is bigger than the maximum expected.
REQBODY_PROCESSOR_ERROR_MSG stays empty. Other cases' error-message values are empty.

Phase 1 runs before body processing: JSON is already selected where applicable; no body fruit field yet; query count1/combined5; error, processor-error and inbound-error macro values are empty. Raw public count probes retain present/absent distinctions. Phase 3 and phase 5 confirm later visibility; phase 4 rules are not observed. Fresh transactions and a second fresh process reproduce reset behavior. Repeated common stdout is byte-identical; raw stderr is retained without normalizing transaction IDs or other metadata.

## No-files attribution and minimized reproduction
nofiles32-control.conf changes ONLY no-files16 to no-files32, keeping total1024. The same 17-byte peach JSON then parses, &ARGS=2, combined20, error=0, processor_error=0, inbound_error=0. This bounds the finding to the explicit no-files setting and avoids conflating it with the nonbinding total limit. This is not evidence for behavior when total limit binds.

minimal.conf preserves the settings, phase-1 selector and phase-2 observations only. It reproduces the same phase-2 result. It is a reduced witness, not a claim of globally smallest input. Original complete common.conf, raw inputs and all raw outputs are retained.

exploratory/ preserves the initial fixture/output, where ARGS:fruit incorrectly probed the unprefixed JSON name; corrected common.conf probes ARGS:json.fruit. It also preserves an initial minimization accidentally missing the phase-1 selector (not valid JSON-selection evidence), and a check failure caused by an incorrect assumption that phase 4 executed. These are measurement/check development records, not engine failures. environment.txt explicitly corrects an initial archive path typo that produced an empty-stream digest.

## Reproduce in clean scratch
Restore the bundle into /tmp/t1318 in the reference image; do not edit repository code or native library.
Run:
    cd /tmp/t1318
    sha256sum -c SHA256SUMS
    ./reproduce.sh
    cat reproduced/assertions.stdout

The script compiles the public client with:
    g++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native
and invokes:
    ./native /tmp/t1318/common.conf /tmp/t1318
    ./native /tmp/t1318/nofiles32-control.conf /tmp/t1318
    ./native /tmp/t1318/minimal.conf /tmp/t1318
It uses absolute resolved input/config paths and writes fresh outputs under reproduced/, preserving archived originals. Original build.stdout/build.stderr, native.stdout/native.stderr, repeat.*, nofiles32.*, minimal.*, assertions.* are actual captured outputs.

Checks tracked separately: C++ compile PASS (-Wall -Wextra -Werror); common run PASS; repeat run PASS and stdout equality PASS; nofiles32 control PASS; reduced fixture PASS; check.py six-case ten-call semantic assertions PASS. No Rust build, tests, Clippy or formatting was run by this native-only assignment. Rust results must be supplied separately by the author on its exact revision. Do not let a later check failure erase an earlier valid step; rerun only affected/unconfirmed steps.

## Sources, licenses, advisory check, limitations
Local archive and installed library were used; native LICENSE is Apache-2.0. Local CHANGES and SECURITY.md were read as bounded published release/advisory-source checks; the changelog lists historical CVE fixes (excerpt in environment.txt). No advisory payloads were used or tested. No new dependencies were added. No online advisory database refresh or current vulnerability-free claim is made; cargo audit/deny are optional and not applicable to this native-only change.

Only these six valid tiny ordinary transactions, one no-files32 control, a reduced phase-2 fixture, and a fresh repeat were measured. No assertions about omitted defaults, XML, multipart, form parsing, malformed data, total-binding behavior, argument-limit enforcement, DetectOnly, ProcessPartial, other body lengths, or independent compatibility acceptance. Combined argument count is observed, not a substitute for #678's argument-admission tests. This artifact is the native half only: it does not establish the presence or absence of a Rust discrepancy.

## Rust paired-client attempt and limitation

### Bounded paired reduced fixture (author-side)

The shared full `common.conf` above still fails Rust load on `INBOUND_DATA_ERROR`; its original native evidence and failed Rust load are preserved unchanged. To measure transactions without conflating that parser gap with body-policy behavior, `minimal-rust.conf` is an additional reduced fixture, supplied byte-for-byte to both clients (SHA-256 `369c903b960cd3b40a613f42a6e5dc81ce5f3fe6ccea67f267396577b7f2d274`). It retains the explicit 1024 total / 16 no-files limits, phase-1 JSON selector, phase-2 snapshots/count probes, and all six original ordinary requests. Three unsupported snapshot interpolations are omitted from this paired reduced fixture: `INBOUND_DATA_ERROR`, `ARGS_NAMES`, and `REQBODY_PROCESSOR_ERROR_MSG`; no request or expected outcome was removed. The last is deliberately omitted because native empty macro output was observed only in the bounded fixture, while Rust does not implement that macro. No unconditional empty-value projection is asserted or implemented. It is distinct from and does not replace the full original fixture.

Run from repository root:

```sh
cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/minimal-rust.conf > /tmp/rust.out 2>/tmp/rust.err
sha256sum verification/gaps/t1318/minimal-rust.conf
# With supplied native v3.0.17 evidence bundle restored at /tmp/t1318-native/t1318:
/tmp/t1318-native/t1318/native "$PWD/verification/gaps/t1318/minimal-rust.conf" "$PWD/verification/gaps/t1318" > /tmp/native.out 2>/tmp/native.err
```

Captured author outputs are `minimal-rust-rust.{stdout,stderr}` and `minimal-rust-native.{stdout,stderr}`. Both clients load the same physical repository file; the native run uses the retained public C++ client and supplied native library/build provenance in the artifact. Rust reports phases 1–5 Continue for all six; host decision is `rejected=false`. Its phase-two-and-later body field is fig/pear/pear/fig below/equal/fresh, absent over and plain; over sets `inbound_error=true`, `inspected=0`, body_args=None, while plain-over has `inbound_error=false`, `inspected=17`. Native phase-2 logs show the same field visibility, query plum retained, combined sizes 18/19/19/5/18, errors 0 below/equal/fresh and 1 over, processor-error present-empty over, and no plain-over body error. Native host calls all return 1 with no intervention/status 200. Rust explicitly reports continuing with no rejection, but this client does not expose native-style per-host-call return/intervention data.

Thus the reduced ordinary JSON field suppression and non-rejection behavior agree within this bounded matrix. This does not close the full shared-fixture load gap: `INBOUND_DATA_ERROR` is not supported in the original config, and the three omitted snapshot interpolations are not measured in this paired run. No claim about defaults, other processors, total-limit binding, or argument admission follows.

The Rust client is `../../../../crates/modsec/examples/t1318_json_cap.rs`; it accepts a path and reads that rule file directly. The local common fixture is byte-identical to the native artifact (`common.conf` SHA-256 above). Invocation from repository root:

```sh
cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/common.conf
```

At author checkout `0de2b4d3d8b0eecb1184a6a0af50513725fe5749`, this initially stopped during loading at line 12 (`unsupported count target`). Rust work extended `&REQBODY_ERROR`, `&REQBODY_PROCESSOR`, and `&REQBODY_PROCESSOR_ERROR` count target recognition, with a targeted regression. After that, loading reached the shared phase snapshot macros but failed on `invalid macro INBOUND_DATA_ERROR`; no Rust transaction cases ran. The raw latest attempt is `rust-attempt.stdout` and `rust-attempt.stderr`. A native-only result is therefore not a paired compatibility claim. In particular, this report does not claim Rust phase-two/later field observations, a Rust host decision, or Rust error behavior for this exact fixture. Preserve this parser/macro limitation rather than changing the shared file or pretending the clients consumed identical rules.

The checked-in Rust client itself compiles. Its six-case loop has not executed against the full original fixture; it did execute against the paired reduced fixture described above. Existing Rust transaction coverage for selected JSON over the no-files limit is retained in `request_fields::explicit_json_processor_obeys_no_files_limit_and_is_transaction_local`. The native comparison remains bounded to v3.0.17, the exact explicit settings and ordinary synthetic JSON; it says nothing about omitted/default settings, XML, multipart/files, forms or other media types.

## Author-side Rust checks

At Rust checkpoint `cbdef071` (full SHA `cbdef071920e29a0b1bca1a826140b9d9d954bcc`), the following were run separately: `cargo test --workspace --locked` passed; `cargo clippy --workspace --all-targets --locked -- -D warnings` passed; `cargo +nightly fmt --all -- --check` passed; clean-target `CARGO_TARGET_DIR=/tmp/t1318-clean-final RUSTFLAGS='-D warnings' cargo build --workspace --locked` passed. Targeted `request_fields::explicit_json_processor_obeys_no_files_limit_and_is_transaction_local` and the added `request_body_marker_collection_counts_compile_and_match` passed on this revision (the latter was run before the workspace suite). The client invocation above is a separate failed compatibility observation: Engine.load returns the logged unsupported macro; this is not a test-suite failure. No dependencies, FFI, or unsafe changes were introduced.

After that recorded report commit, Rust checkpoint `90c86897771bb398662a2ab5d8f9ea9793c88620` added a focused host-decision regression: with total=100, no-files=13 and a 14-byte selected JSON body, phase 2 continues, the over-limit decision has `inbound_data_error=true` and `rejected=false`, JSON fields are unavailable, and the JSON-label rule does not match. On that checkpoint, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo +nightly fmt --all -- --check` passed. The earlier clean warnings build remains applicable: this increment changed only an integration test.

## Incremental follow-up after review finding #6361876147

The speculative unconditional empty projection for `%{REQBODY_PROCESSOR_ERROR_MSG}` has been removed: the macro is not supported by the Rust expander and should not silently return an empty string based on one bounded native observation. The reduced paired fixture therefore omits that snapshot interpolation while retaining the requests; it was rerun against the exact same physical `minimal-rust.conf` for both clients. New captured outputs replace the prior reduced-pair outputs, and the fixture SHA above is authoritative. Rust phase 1–5 all return `Continue` on these six cases; native outputs retain raw host return/intervention records. Full original fixture remains preserved and still fails Rust loading on `INBOUND_DATA_ERROR`; this does not establish a full-file pair. No claim is made about processor-error message behavior in Rust.

On the follow-up source revision, the Rust client command in the paired run was `cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/minimal-rust.conf`; it completed successfully after removing that unsupported macro from the reduced evidence rule. The targeted `cargo test -p modsec --test request_fields explicit_json_processor_obeys_no_files_limit_and_is_transaction_local -- --exact` passed on the in-progress source before commit. The preceding (pre-follow-up) clean locked workspace build, workspace tests, Clippy and nightly formatting results are recorded above and do not certify the follow-up revision; rerun applicable checks on its checkpoint.

Follow-up verification on `3791c6108cb8735ab3c1bc8d1a2a28570f6e430f` (same source tree as these pre-commit test runs): `cargo test -p modsec --test request_fields explicit_json_processor_obeys_no_files_limit_and_is_transaction_local -- --exact` passed; `cargo test --workspace --locked` passed (250 unit tests plus workspace integration tests and doctests); clean-target `CARGO_TARGET_DIR=/tmp/t1318-clean-followup RUSTFLAGS='-D warnings' cargo build --workspace --locked` passed; `cargo clippy --workspace --all-targets --locked -- -D warnings` passed; `cargo +nightly fmt --all -- --check` passed; `git diff --check` passed. The reduced Rust client and the native client on that exact fixture both exited 0; raw stdout/stderr are checked in. The full-fixture Rust load limitation remains as stated. No dependencies, FFI, or `unsafe` changed.

## Processor message readback follow-up (T-1367)

On the assigned primary checkout, `processor-readback.conf` is the separately named augmented fixture, with independently logged phase-1 (1318101) and phase-5 (1318105) observations; the original `minimal-rust.conf` remains unchanged. The Rust fixture client now prints each `RuleMessage.logdata` separately from `message`. The C++17 public client and Rust client each ran all six transactions against `processor-readback.conf` (SHA-256 `869cd8e8fdb4f01139048c1991807da7e7ad90630fe1d1ad798b1ee7193db101`). Raw paired observations: `processor-readback-{native,rust}.{stdout,stderr}`. Sources are this client and `../../../../crates/modsec/examples/t1318_json_cap.rs`; native source was not modified. Native library is unmodified ModSecurity 3.0.17, `/usr/local/lib/libmodsecurity.so` SHA-256 `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`; `pkg-config --modversion modsecurity` reports 3.0.17.

Commands from repository root: `cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/processor-readback.conf > /tmp/t1367-rust.stdout 2>/tmp/t1367-rust.stderr`; `g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/t1318/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1367-native`; `/tmp/t1367-native verification/gaps/t1318/processor-readback.conf verification/gaps/t1318 > /tmp/t1367-native.stdout 2>/tmp/t1367-native.stderr`. Each was run after compiling the changed client; both exit 0. Inputs are the six prior valid controls (15/16/17-byte fig/pear/peach JSON, fresh equal/below and text/plain), POST `/fruit?q=plum`, Content-Type before exact Content-Length, independent transactions, phase 1/2/5 observations. Native raw host calls/interventions and retained message data are captured; Rust reports phase results and retained `message` and `logdata` independently.

The substantive processor-error distinction now agrees: JSON below/equal/fresh cases emit literal `0`, over-cap emits empty (unset), and plain text emits `0`; phase 1 emits empty before body processing, and phase 5 displays the later result (including empty for over-cap). Native confirms the same distinctions in `data`. Rust previously parsed the zero-byte inspected prefix on an over-cap body as a JSON parser failure and emitted `1`; body-limit errors now skip JSON parsing and do not fabricate a processor error. `cargo test -p modsec --test request_fields explicit_json_processor_obeys_no_files_limit_and_is_transaction_local --locked -- --exact` passed after that correction. Processor variables are the only target; other snapshot fields, including REQBODY_ERROR and its message, have separate behavior and are not claimed equivalent here. This is a six-case local conformance observation, not general compatibility proof; no XML, multipart, other limits/defaults, external traffic, or corpus is covered. Full fixture remains independently blocked by unsupported `INBOUND_DATA_ERROR` macro; this bounded paired fixture is not the full shared fixture. No dependency/FFI/unsafe changes.


## Original-fixture provenance correction and control rerun

The canonical `minimal-rust.conf` has been restored byte-for-byte from public commit `7888255c353b237a6532f15b1fd715ad35e069ce`; its SHA-256 is `369c903b960cd3b40a613f42a6e5dc81ce5f3fe6ccea67f267396577b7f2d274`. It contains phase-2 snapshot 1318102 and original controls, but does not contain phase-1/phase-5 rules. The augmented fixture is separately named `processor-readback.conf` (SHA-256 `869cd8e8fdb4f01139048c1991807da7e7ad90630fe1d1ad798b1ee7193db101`) and is the only evidence source for dedicated 1318101/1318105 observations. Earlier paragraphs describing those phase-specific observations refer to this augmented fixture, not the canonical file.

Both clients were rerun on the restored canonical fixture from repository root: `cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/minimal-rust.conf > /tmp/t1367-original-rust.stdout 2>/tmp/t1367-original-rust.stderr`; `g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/t1318/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1367-original-native`; `/tmp/t1367-original-native verification/gaps/t1318/minimal-rust.conf verification/gaps/t1318 > /tmp/t1367-original-native.stdout 2>/tmp/t1367-original-native.stderr`. Each exited 0. Raw outputs are retained as `original-{rust,native}.{stdout,stderr}`. They confirm the six existing transactions/controls still execute with phase-2 snapshot 1318102 and subsequent phases run (Rust shows phase5 Continue), but the original fixture has no 1318105 logdata probe; do not claim it tests phase-5 expansion. Input remains valid synthetic 15/16/17-byte JSON, fresh equal/below and text/plain; POST `/fruit?q=plum`, Content-Type then exact Content-Length. The augmented fixture's phase-1 empty and phase-5 display/unset checks remain separately recorded above. No external effects, corpus or binaries retained.

Canonical rerun raw SHA-256: original-rust.stdout `b876fbbd832668fb62d15bfe811f4bfbcb5068585abe59807c0ac9294c3e5929`; original-rust.stderr `944f58000836e6c48493376303f1768a7a82e768330ae592d2e5fc679d2892f8`; original-native.stdout `693b876a773b88aa638046b4e602adf8be9be0b3f74b41bd7e0162453ccb1279`; original-native.stderr `334657498c312bdf8d52862170bcd769659952c71a082f72d982423a6fd11161`.

## T-1347 focused `INBOUND_DATA_ERROR` follow-up

The original fixture remains byte-for-byte `common.conf` (SHA-256 `a7ef0533a39258a72c336882688039e1b2619bb24d1e52f8ed586dc732621bc7`). A separate four-rule physical file, `inbound-error-common.conf` (SHA-256 `20c6345f861b8559e6da24e8d21e8403233ca9b479e9eed62e8505756e13df4b`), uses no-files limit 16, total limit 1024, `Reject`, phase-1 JSON selection, query `q=plum`, and delimited phase-1/2/5 `msg` and `logdata` projections. The exact benign files are below `fig` (15 bytes; SHA-256 `afb9eb78780e64cbd4ea2e749f19c9d2214ac801ced77d3adbb4bd8a514c843f`), equal `pear` (16 bytes; `0ba9588f485425dfc68c5c789e123859eb03da842ffd199e3e9d3c5c07fe614b`), and over `apricot` (19 bytes; `d54088d0e4b7960e2f3e223cda327f51388300e7dc48148d60c3e21fb9069139`). It also tests an unselected `text/plain` control and fresh transaction reuse.

Unmodified public ModSecurity v3.0.17 observations from agent-3257 are retained as `inbound-error-native.cpp` and `inbound-error-native.stdout` (SHA-256 `51d174cc0b10bc2f97238d0a55d055ca94958df7ee6eb2b66eb1aa8ed90477a8` and `f3d0a6aac618ecd991e6186f858e3124d8cf052e597c120999b21a89e5cdd28d`). Native messages show phase 1 `I<>`; phase 2/5 `I<0>` for below/equal and unselected text, and `I<1>` for over-cap selected JSON. The cap itself does not intervene (status 200, no intervention). A separate explicit deny-rule regression checks host intervention independently.

Rust command: `cargo run -p modsec --example t1318_json_cap --locked -- verification/gaps/t1318/inbound-error-common.conf`; raw outputs are `inbound-error-rust.stdout` and `.stderr`. Rust now expands the macro as empty before body inspection and as literal `0` or `1` afterward, with phase-5 macro retention and fresh transaction reset. The meaningful regression is `cargo test -p modsec --test inbound_data_error_macro --locked`; it covers exact delimited text, numeric markers, normal/over-limit/control cases, fresh reuse, and independent explicit host deny. Adjacent mismatches remain separate: Rust logdata's fruit value differs in phases 2/5, and the Rust phase-5 message's query expansion differs from native. Re-running the preserved original fixture advances beyond `INBOUND_DATA_ERROR` but fails loading its next unsupported interpolation, `REQBODY_PROCESSOR_ERROR_MSG`; exact stderr is `original-recheck-rust.stderr`. The original file was not reduced or replaced. No FFI, unsafe code, hooks, or external traffic.

Native reproduction environment and commands: `/usr/local` public ModSecurity v3.0.17; `PKG_CONFIG_PATH=/usr/local/lib/pkgconfig LD_LIBRARY_PATH=/usr/local/lib`; compile `g++ -std=c++17 -Wall -Wextra verification/gaps/t1318/inbound-error-native.cpp $(pkg-config --cflags --libs modsecurity) -o native`; run `./native verification/gaps/t1318/inbound-error-common.conf verification/gaps/t1318/inbound-error-inputs`. The checked-in stdout SHA-256 is `f3d0a6aac618ecd991e6186f858e3124d8cf052e597c120999b21a89e5cdd28d`; an independent local execution with those exact files reproduced it byte-for-byte. Rust stdout SHA-256 is `462138f7ad45dcdc38844c8900045c5f80f201d46c94ab0ae038bd0171614348`; Rust stderr is empty. Native stderr is retained separately as `inbound-error-native.stderr` and includes the library's unconfigured server-log callback messages.

Author verification on source SHA `b930ae6c139da25c3223e07523ddc74bbc4968b3`: `cargo test -p modsec --test inbound_data_error_macro --locked` passed (2 tests); `cargo test -p modsec --test request_fields --locked explicit_json_processor_obeys_no_files_limit_and_is_transaction_local -- --exact` passed (1 test; one earlier invocation placed `--locked` after `--` and was rejected by the harness, then corrected); `cargo test --workspace --locked` passed (250 unit tests, all integration targets and 42 doctests including the compile-fail test); clean target `CARGO_TARGET_DIR=/tmp/t1347-clean-target RUSTFLAGS='-D warnings' cargo build --workspace --locked` passed; `cargo clippy --workspace --all-targets --locked -- -D warnings` passed; `cargo +nightly fmt --all -- --check` passed; `git diff --check` passed. The original fixture's Rust recheck command was the same example with `verification/gaps/t1318/common.conf` and exited 1 at the next macro described above. Native recompilation and run reproduced the archived native stdout hash. No dependencies changed.

## Distinct processor diagnostic follow-up (T-1369)

A later bounded native observation resolves the earlier uncertainty about the JSON error variable; it does not invalidate the older transaction-capping matrix or claim unrelated fixture macros are supported. The complete reproducible evidence is retained under `native-processor-error/`: exact C++ client and script, both rule files, all four synthetic bodies, complete raw stdout/stderr captures for selected and unselected JSON, environment/source excerpts, and bilingual reports. Run `sh verification/gaps/t1318/native-processor-error/reproduce.sh` from the repository root (requires the installed public v3.0.17 development library and pkg-config). This used only offline `POST /fruit`, Content-Type followed by Content-Length, and phases 1, 2, and 5.

The native client first accepted the checked-in 5779-byte `common.conf` unchanged (36 rules), load-only; its SHA-256 is `a7ef0533a39258a72c336882688039e1b2619bb24d1e52f8ed586dc732621bc7`. The isolated plain interpolation file also loaded. Fresh selected-JSON transactions showed a real retained `REQBODY_PROCESSOR_ERROR_MSG` on an ordinary incomplete JSON body: `JSON parsing error: parse error: premature EOF\n`; both it and `REQBODY_ERROR_MSG` interpolated in retained message/logdata. Valid and empty JSON yielded empty message scalars with processor/body errors 0. Over-cap valid JSON yielded an empty processor message, the distinct no-files policy message in `REQBODY_ERROR_MSG`, processor error empty and body error 1. Unselected controls were empty/zero. Native source excerpts show that parse failures assign both messages, while successful JSON only assigns zero statuses; the no-files policy path skips JSON parsing. Empty output is therefore not evidence that a diagnostic state was unconditionally synthesized.

Rust now keeps a distinct optional processor message and populates it only on the supported JSON parser-error path; it does not alias the body-policy diagnostic or restore the prior unconditional empty shortcut. For the measured unexpected-EOF parser class, Rust translates its parser's generic EOF message to the observed native `parse error: premature EOF`; the permanent regression asserts both retained expanded variables exactly, including newline. Other JSON parser-error wording remains unmeasured. A present zero-byte body is treated as an empty JSON document (native status 0), rather than a parser failure. `json_argument_limit::processor_error_message_is_distinct_from_body_policy_diagnostic` covers malformed, valid, empty and no-files policy bodies, retaining both expanded fields and checking processor/body status separately. The original Rust `common.conf` load succeeds (also pinned by a load-only test); the client then reaches `InvalidMacro("ARGS_NAMES")` during phase execution, which remains the next runtime gap. The original native file result and this bounded variable observation are participating-design evidence, not independent acceptance verification.
