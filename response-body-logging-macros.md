# RESPONSE_BODY macro in retained logging metadata

## Finding and scope

At task base `0ff2c3f902025d217b8590e7a9e4e11b67fc43a7`, phase-5 `msg`/`logdata` interpolation treated an unavailable response-body view as `InvalidMacro("RESPONSE_BODY")`. The original T-1319 and #739 records/raw outputs remain intact as provenance. Paired native v3.0.17 measurement now confirms the expected behavior: phase-5 rule metadata expands `%{RESPONSE_BODY}` against the retained body; an empty retained body yields empty text and does not fail logging. Rust now does the same.

The change is limited to ordinary message/logdata macro expansion. It does not change selector/target resolution, submission status, host bytes, phase/body policy, or other macros. A direct selector control showed a separate boundary: native considers the unselected body present-empty in phase 5; Rust's phase-5 direct `RESPONSE_BODY` target remains unavailable when phase four skipped an unselected submitted body. The test records this distinction; this task does not change rule-target visibility or phase policy.

For ProcessPartial and retained bodies, message and logdata interpolate the retained prefix, not the complete original host input. The original `Transaction::response_body()` remains the complete borrowed host input. Both the new `submit_response_body` and legacy attachment API are tested.

## Paired evidence and commands

The participant's native archive-derived evidence is checked in under `verification/probes/paired-media/T-1398-native/`; it uses unmodified installed public ModSecurity v3.0.17, C++17, and no instrumentation/network/external effects. Full commands, environment, provenance, limitations, raw observations and checksums are in `REPORT.md` and `REPORT.zh-CN.md`. Native source is `native.cpp`; `reproduce.sh` rebuilds it. Source tarball SHA-256: `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

The exact shared macro config and 13-row fixture used by the Rust replay are `T-1398-native/minimal.conf` (SHA-256 `171a0ece58332dc53372855b88e3e5825dc67d4786faa3dc8668fe639f6b15ac`) and `T-1398-native/inputs.tsv` (SHA-256 `50aeb1ec07475ad49a7f60bbfd437e4b8644ed99b95800778e98f53e34f28c2a`). Config includes Access On, selected `text/plain`, cap 5, Reject, and a single phase-5 `msg:'P5<%{RESPONSE_BODY}>'`, `logdata:'D5<%{RESPONSE_BODY}>'` action. Rows include selected/unselected empty, below/equal/above cap, fresh follow-up, selected after unselected, and no-append controls. Each client executes fresh GET `/fruit`, HTTP/1.1, response status 200 transactions with one Content-Type, Content-Length and optional complete response body. Native expanded configurations additionally exercise P3/P4/P5 delimited metadata, interventions and direct selector controls; their complete observations are preserved in the native report/raw files.

Rust replay commands (stable Rust 1.100.1):

```sh
RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example response_body_macro_replay -- verification/probes/paired-media/T-1398-native/minimal.conf verification/probes/paired-media/T-1398-native/inputs.tsv submit >verification/probes/paired-media/T-1398-native/rust-submit.stdout 2>verification/probes/paired-media/T-1398-native/rust-submit.stderr
RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example response_body_macro_replay -- verification/probes/paired-media/T-1398-native/minimal.conf verification/probes/paired-media/T-1398-native/inputs.tsv attach >verification/probes/paired-media/T-1398-native/rust-attach.stdout 2>verification/probes/paired-media/T-1398-native/rust-attach.stderr
```

Rust submit stdout SHA-256 `1cb3a0f97bc8574181dc574f6b11336dbc03b3a1daa12eefb0414da73096e53c`; legacy-attach stdout SHA-256 `fbb1098b59e55ef0c745042644d722ad8c0e64f379ba8f29dc4a94c4b2382ca7`. Native artifact ID `bfe9b2c0-6a81-4a87-87d6-8966e1e7e82b`, archive SHA-256 `3f4646ce03c7cb85c89c6502f9cea92d192987266e42991eb4d5ba89577c82c3`; participating designer's output, not independent verification.

## Results and limitations

In native and Rust submit replay, phase-5 message/logdata interpolate empty for unselected and retained-empty bodies, `pear`/`peach` at/below cap, and `banan` for selected ProcessPartial `banana`. Selected Reject `banana` retains empty and logs empty; host input remains full `banana`. Fresh selected `pear` recovers its own value. Legacy attachment Rust replay matches these macro values while keeping its original host bytes. No-append native inputs and Rust transactions with no attached body produce empty phase-5 macro text. The existing exact Reject/ProcessPartial configs independently preserve phase 3/4/5 markers and immediate intervention distinctions; native report corrects historical T-1319's selected ProcessPartial append rc from 1 to 0, without changing retained prefix or intervention conclusions.

Direct selector controls in native show a present-empty variable at phase 5 for unselected/empty views (`&RESPONSE_BODY @eq 1`, `RESPONSE_BODY @rx ^$`); phase 4 is skipped for unselected media. Rust's focused test separately establishes macro empty expansion for both unselected submitted body and selected explicit empty body, and records that its direct phase-5 target does not match the unselected body. This is deliberately not changed here.

Coverage is bounded to benign ASCII labels, small physical configurations, cap 5, complete-body submission/attachment, tested phases and ordinary media types. It is not streaming, broad MIME normalization, request-side behavior, a corpus, traffic, or security testing. Native findings are a participating designer measurement; Rust outputs are author self-tests. No universal compatibility claim beyond measured cases.
