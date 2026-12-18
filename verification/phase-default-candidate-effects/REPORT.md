# T-2925: phase-default assignment provenance

## Revisions

- Reproduced current public main `5cf41ea36c70c20f1af4de2e80ce788845ff7aed` in default scratch container `6abb7754-77be-4491-9b3b-ecd907c91378`; actual SHA saved in before/revision.txt.
- Production repair: `6bf25b81adbb687d4b250753fd26628abe3e7a24`. Follow-up `a0bfb85079aed8061b127135b5413b569a075343` clears this provenance in three temporary declaration-only chain views; these views must not inherit the original action indices. Other changes refine extension regression assertions, retain evidence and add documentation.
- Full workspace pass after extension refinement: `b1048569e00de50840252983082de401926d732e`.

## Configuration and reference provenance

Same physical complete configuration supplied to native `loadFromUri` and Rust
`load_with_source`; ordered fresh GET/POST/GET transactions reuse each ruleset.
Loopback connection facts, HTTP/1.1, form POST body appended as `note=` then
`juniper`, text/plain response when reached. Host calls stop request/response
phases on intervention but always call logging. No traffic or redirect following.
The ten original configurations are unchanged copies of T2920 artifacts
bdb3050c-1859-4b20-8c7c-5d1dcc2e656f and
5dadcf44-7907-4aab-b6d8-5473413e2c3d. Replay changes only the local audit-file path
in both copies; the source path is identical between engines.

Native pkg-config/runtime identify v3.0.17, installed library SHA256
`e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`.
Official archive SHA256
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Fresh archive/source comparison: 5,582 identical regular files, no missing files,
14 differences limited to generated `.deps/*.Plo`. No reference source changes,
instrumentation or rebuild. Installed configured optional components/library
reused, not claimed independently reproducibly rebuilt. environment.txt and
pristine-source.json preserve current checks; original optional inventory is in
the raw archive's T2920 directory.

## Root cause and general repair

Native `rule_with_operator.cc` calls
`executeActionsIndependentOfChainedRuleResult` per successful candidate, while
`rule_with_actions.cc::executeActionsAfterFullMatch` executes phase defaults once.
Our compiler inserted default assignments adjacent to declared assignments and
lost their execution provenance. Both the candidate-major TX scheduler and its
fallback collection replay then duplicated defaults. Matching/capture truth and
redirect retention were not the cause.

The immutable compiled rule now records its inserted default segment. It splits
adjacent candidate-local runs and prevents fallback candidate replay for defaults;
round dispatch commits that segment only on the final successful round. Explicit
assignments, action updates, capture snapshots, selector order, metadata and
disruptive placement remain independent. No input, ID, name or fixture recognition.
No manifest, lockfile, dependency, public API or unsafe-source changes.

## Commands (configuration separate from outcome)

Inherited Cargo settings preserved, offline locked builds, no RUSTFLAGS override,
no target removal. Routine caches reused unless specified.

1. Baseline: restore original raw archive in the default scratch at the fixed main
   SHA, then `bash /tmp/T2920/run.sh`.
2. Fixed paired: `bash verification/phase-default-candidate-effects/replay.sh /tmp/T2925-replay`.
3. Focused: `CARGO_NET_OFFLINE=true cargo test -p modsec --test request_fields --locked`;
   `cargo test -p modsec --test request_count --test target_update --test message_logging --locked`.
4. Broad: `CARGO_NET_OFFLINE=true cargo test --workspace --locked`.
5. Quality: `cargo +nightly fmt --all -- --check`;
   `CARGO_NET_OFFLINE=true cargo clippy --workspace --all-targets --locked -- -D warnings`.
6. Clean build: clean=true scratch `b120ac26-9325-4925-b909-28a7b36c4e70`, apply exact
   baseline-to-b104 patch, then `CARGO_NET_OFFLINE=true cargo build -p modsec --lib --locked`.
   Initial offline registry miss was environmental; copied the existing public
   Cargo registry (not build artifacts), reran uncached with shared sccache disabled.

## Outcomes and scope

Baseline exactly reproduces native `TX.steps=3/4/3`, Rust `4/5/4`; retained POST
redirect ends `steps=4` versus `steps=5`. All seven original collision compositions
differ; original single-query and omitted-counter controls agree. Fixed all ten
configs agree across **30 transaction pairs and 115 successful phase-call pairs**
in the structured compared scope. Repeated phase snapshots are not independent
cases. Raw integer native returns and Rust Result are preserved separately;
intervention, status/path, ordered callbacks, retained messages/tags/revision/
version/severity/disruptive/noaudit flags and TX readback are compared without
sorting or collapsing occurrences. Normalizer self-equality and deliberate metadata
mutation controls pass. Normalization decodes these ASCII hex fields and preserves
missing TX versus empty bytes; nondeterministic audit IDs/times are not compared.

Eight supplemental configurations each execute three ordered transactions and
12 phase calls: seven ordinary controls (GET literal, bare, pattern, names,
identical explicit/default assignment bytes, body phase, single header) agree.
The multiMatch collision control improves from 135 to 120 repeated-snapshot
field differences: default counters agree, but candidate-order/capture/message
association remains discrepant, not counted compatible. See variants/summary-after.json.
This control is public synthetic evidence, not a formal random campaign.

Focused tests: request_fields 173, request_count 214 (includes 108 existing selected
combined snapshots), target_update 154, message_logging 305 passed. The first
workspace run found one old extension fixture asserting four combined provider
calls, which encoded this bug. The refined test separately asserts two declared
update provider calls and one default provider call, retaining both final TX
assertions; it cannot hide an extra call in one path with a missing call elsewhere.
Extension regressions 156 then passed; full workspace rerun passed. Additional
permanent typed-failure coverage checks prior candidate writes remain, default
failure is returned structurally and later actions do not run. Quality and clean
build commands above passed; final publication checks are reported separately.

## Evidence and residual limits

Immutable raw artifact **29085cf1-7071-47ee-99e2-a1e53265e7f5**, SHA256
`7446bf51d19bbc78191e7f1fd1cb48d4faebcfbac2b77da67f040d34193a6350`, contains
original inputs/clients, current-main baseline archive, fixed original and
supplemental observations, and initial/fixed check logs. Raw text retains empty
trailing TSV fields byte-for-byte; Git stores source, fixtures and summaries.

#1415 publicly identifies five pre-existing selected query/body collision-order
residuals. This default-provenance cause is separable: current supplemental
multiMatch ordering/capture differences survive after every counter field agrees.
Exact five-case deduplication remains unconfirmed until their fixtures are
accessible; the referenced #1415 raw artifact returned `artifact unavailable` to
this author and another task checkout is not granted. Requested public fixture
shapes from its author and access from Driver. No claim that those five are fixed,
new regressions, or identical to this supplemental case.

Existing native audit after early request-header intervention differs from Rust
serializer availability; body-active can return MissingSectionFacts(F) when
response phases were not supplied. Canceled/detection rendered H semantic fields
now agree where serialization exists; full native formatting/reference explanation,
file writer, debug/audit equivalence and transaction ID/time identity are not
claimed. Complete JSON/chain/multiMatch ordering, arbitrary cross-features,
persistence, official/CRS, random counts and final coverage thresholds are untested.
Rapid iteration; §2.2 NOT met. Gap remains open pending independent confirmation.

## Section 6.4 inventory

No directly changed project unsafe function/block/impl, FFI declaration or native
bridge. Collection ordering on this base is safe Rust, not the historical header
CXX bridge. Detector safe wrappers `modsec::detector::{detect_sqli,detect_xss}`
and GEO `modsec::geo::GeoDatabase::{open,lookup,drop}` plus its unsafe Send/Sync
impls remain reachable in generic rule evaluation; predicates precede the changed
action schedule and their arguments/lifetimes are unchanged. Rule stores only an
owned integer range. Independent Safety must confirm the indirect affected-object
scope and provide current-head per-object evidence wherever applicable. Ordinary
tests/clean build do not constitute Safety approval. Independent review and merger
are required; author does not close the Gap or approve/merge this PR.

Supplemental immutable artifact **887afeed-67c6-45a6-a1da-d7931e592b4d**, SHA256
`792b6623646f1035b01a478714d6f90f4d57802b35a15b69e9619d94270c9da9`, adds
baseline supplemental variant raw observations, clean-build log, typed-error and
identical-byte/late-default focused checks, replay-script runs and coverage logs.
`bash verification/phase-default-candidate-effects/replay-variants.sh /tmp/T2925-replay`
reproduces seven ordinary matches and explicitly reports the retained multiMatch
residual; its success means that bounded assertion, not full compatibility.

Coverage was measured separately with cargo-llvm-cov 0.9.2:
`CARGO_NET_OFFLINE=true cargo llvm-cov -p modsec --test request_count --locked --summary-only -- phase_default_candidates`.
Two then-existing focused tests ran, no files excluded; whole-library line
coverage **24.69%** in this deliberately tiny test scope. This is not complete
project coverage or a final threshold pass. An initial misplaced filter argument
was rejected by the tool (not an engine failure); corrected invocation passed.
A third focused regression subsequently adds identical assignment bytes and late
default declaration ordering; focused normal tests execute all three.

## Final follow-up verification

Immutable artifact **2eccd492-4def-4a0c-a5f4-0a95aecadf85**, SHA256
`97f2dd1067b4cd1b38649f2cb7cac47ebbdf4860aa160067ed5c849f7548f71d`,
contains exact initial-publication and follow-up workspace, Clippy, formatting,
chain and clean-build logs plus the follow-up production patch. The follow-up
was originally tested as local commit `31367081107a432cb525410d9ef5a9a74d52388d`;
publication locking prevented checkpointing that local commit. It was restored
byte-for-byte as `a0bfb85079aed8061b127135b5413b569a075343` (patch comparison
passed). No other source changes separate these tested source trees.

Configuration: inherited Cargo flags, locked offline dependencies; nightly fmt,
workspace/all-target Clippy with `-D warnings`; clean build uses the clean scratch
above, no shared sccache, and includes the follow-up patch.
Scope/outcome: full workspace tests, Clippy, fmt and uncached library build all
passed; chained_rules ran 123 tests, 122 passed and one pre-existing ignored.
These checks do not claim to resolve the explicitly retained paired residuals.
