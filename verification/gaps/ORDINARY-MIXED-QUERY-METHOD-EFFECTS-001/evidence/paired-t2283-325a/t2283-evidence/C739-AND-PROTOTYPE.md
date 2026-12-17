# Requested exact checkpoint and participating design prototype

This supplement supersedes ambiguous continuity language in inherited REPORT.md. Agent-5395 measured this as participating author evidence, NOT independent verification. Primary product checkout /workspace was not edited; no commits. No native or BEFORE measurements repeated. No instrumentation, interventions, traffic, corpus, credentials, or security research.

## Provenance and continuity

Inherited bundle `5ba6ce56-7e99-4cd6-907c-ffbe06f1ab8c`, SHA256 `4242a595c7281b7a3c8f2ca6ff068ca51f23b137c3e8f2d32faf11b42a364d43`, contains original measured BEFORE b89c4ee1e33350d22af48f2ccbdb6458f06709fb, reference v3.0.17 and first-checkpoint AFTER44b137f46b166767570656da2eac45f6fe15dc0e. Original public provenance extraction, clients, allowlisted environment, rules, TSVs and all raw records are retained without rerunning their commands.

Physical /tmp files did NOT survive turn boundary. They were restored from that immutable bundle. Current runs read those restored exact rules and TSVs without modifying them; byte hashes match the earlier files. The same physical restored files are used for current Rust checkpoint and scratch prototype. There is NO cross-turn inode continuity or new simultaneous native physical-file comparison claim. Native observations are reused from the original paired measurement, not copied or fabricated results. `current-input-integrity.json` verifies all 23 rule/input file hashes against inherited native manifest. Current Rust physical manifests record actual restored inode/device values.

## Actual requested production checkpoint

Clean disposable local shared clone `/tmp/t2283-after-src` checked out **c739e56922a884d39811bafe5f7c66bf42912a10** exactly before compiling the public client from rust.rs. Endpoint and separate build log are `after-c739-endpoint.txt` and `after-c739-build.log`.

Result: 19 invocations exit 0; **533/755** normalized ordered snapshots equal preserved reference, 222 differ. Both exact public counterexamples remain different:

- Public GET missing extra: native n=2, msg fruit=Guava;name=REQUEST_METHOD; Rust n=1, msg fruit=Lychee;name=ARGS_GET:basket.
- Public GET present extra: native n=3, msg fruit=Guava;name=ARGS_GET:extra; Rust n=1, msg fruit=Lychee;name=ARGS_GET:basket.
- Public POST repeated basket: native n=2; Rust n=1 (same retained fruit=Guava/name=ARGS_POST:basket).

Expanded method/multiple-key and mixed POST effects, metadata and later witnesses also differ; complete per-phase evidence in after-c739-differences.json and raw/after-c739-* files. 3015/3015 structural/control assertions pass; these do NOT assert whole compatibility. This is not a production checkpoint pass.

## Driver-requested tested disposable prototype

Fresh disposable `/tmp/t2283-prototype` at **44b137f46b166767570656da2eac45f6fe15dc0e**, plus `prototype.patch` (production evaluate.rs + two tests within existing multi_match binary). Not a production commit or final PR evidence. Patch SHA256: `2183337dd17e4d6c47135d615e53e6394aff410564599508056916ca0950d183`.

Root demonstrated by progressively changed scratch code: widening the recognizer or reversal gate alone does not admit outer action replay; outer replay scheduling and retained metadata still had pair-only GET checks. A global reversal across all GET occurrences also interchanges distinct named selectors; POST occurrences need the same within-key reverse order. Capture contexts must move with each candidate, not be reconstructed from the final capture.

Prototype keeps the existing ordinary_query_effects semantic gate (nonchain, non-multiMatch, supported keyed GET/POST + method, ordinary positive/allowed string condition), carries that gate to outer replay scheduling, reverses each matching argument-identity group while preserving selector positions, and chooses the final ordered successful candidate for retained message/logdata. Legacy metadata/replay behavior remains fallback outside the scoped gate. No new target count cap or fruit literal recognition. New tests reproduce the original no-capture rules first, assert n, message identity, one retained occurrence, and later phase state. Existing capture and ordinary GET pair tests remain unchanged.

**Final prototype: 755/755 ordered snapshots equal preserved native; 19 runs exit0; 3015/3015 structural/control assertions.** Both exact public reductions and all 16 expanded capture/noncapture controls match in this measured scope. Raw/normalized/reference records preserved. Initial intermediate prototype outputs were overwritten during scratch iteration; only final prototype claims are supplied as deliverable evidence.

## Separate checks and reproduction

For actual production endpoint, extract bundle to /tmp/t2283-evidence, clone source into a disposable directory, checkout c739e56922a884d39811bafe5f7c66bf42912a10, then `sh /tmp/t2283-evidence/reproduce-rust-only.sh ABSOLUTE_CHECKOUT after-c739-reproduced`.

For prototype: checkout44b137f46b166767570656da2eac45f6fe15dc0e in another clean disposable checkout; `git apply /tmp/t2283-evidence/prototype.patch`; run same Rust-only script with label prototype-reproduced. The source patch excludes the temporary public example client; the script places it from rust.rs. Existing reproduce.sh also rebuilds and reruns native; it was NOT used this turn.

Actual commands, source configuration, outcomes:

- Build c739: `cargo build --locked --manifest-path /tmp/t2283-after-src/Cargo.toml -p modsec --example t2283_paired`: PASS (separate log).
- Build prototype: `CARGO_TARGET_DIR=/tmp/t2283-after-src/target cargo build --locked --manifest-path /tmp/t2283-prototype/Cargo.toml -p modsec --example t2283_paired`: PASS. Target directory reuse is compilation-cache reuse; compiled sources are prototype path.
- Tests prototype: `CARGO_TARGET_DIR=/tmp/t2283-after-src/target cargo test --locked --manifest-path /tmp/t2283-prototype/Cargo.toml -p modsec --test multi_match`: PASS, 22 tests including both new named module tests (20 prior).
- Related tests prototype same configuration: `cargo test ... -p modsec --test arguments --test standalone_argument_candidate_setvar --test chained_rules`: PASS, respectively 39 / 3 / 37 tests (logs retain execution order).
- Formatting scoped scratch files: `rustfmt +nightly --edition 2024 --check .../src/evaluate.rs .../tests/multi_match.rs`: PASS. Not a whole-workspace formatting claim.
- Clippy, workspace tests, clean-cache build, coverage, and Safety work: NOT RUN by this participating Designer; author owns production checks. No changed dependencies. Not acceptance evidence.

Scope limitations: finite ordinary pass/log synthetic inputs only; no random count, broad compatibility proof, negative-operator generalization, chain/multiMatch changes, scalar TX/ByMsg, NAMES, header syntax/host override change or duplicate selector/case-variant key coverage. Grouping is by matched argument identity; repeated identical selector declarations and differently cased keys are not demonstrated. Author should assess this implementation detail before adoption and retain relevant existing regressions. No independent review or merge decision implied. No new unsafe or FFI in patch; author/reviewer must assess indirect affected objects.
