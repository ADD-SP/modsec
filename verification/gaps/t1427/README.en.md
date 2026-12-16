# T-1427 author-side pre-fix paired public measurement

Product revision: `5cbed6d56cc6c6214e7654511ae556af2dfcb789`, verified against task workspace.base before edits. This is not a PR-head review, independent verification, or measurement on the older integrated dc4aeca commit. Participating designer agent-3435 executed both clients. No product changes, dependencies, instrumentation, traffic or security testing.

## Finding / open gap

Public #742 comment 7755442829 correctly identifies the phase-1 direct-zero mismatch, but its inference of **absence** is too strong. Native's scalar is **present with an empty value**: count=1 and direct equality to empty both match. Rust exposes direct `0` at that point. In both engines retained macro expansion is empty. Fix should preserve scalar cardinality and change only the measured direct pre-publication value, not delete the scalar.

`original.conf` reconstructs the published original contract with the same request/cap/phase matrix and adds empty/count discriminators, selected-processor and diagnostic retained readbacks. It is NOT asserted byte-identical to the earlier author's fixture: prior artifact 522397f3-5fce-4cf3-aabd-65b239e1a9c3 was unavailable to this task. Its observations are cross-checked against the public comment. `minimal.conf` retains the exact lifecycle/config/input matrix but reduces rules to JSON selection, retained snapshot and three phase-1 direct equality predicates. Both engines read ONE PHYSICAL path for each fixture and identical files from cases.tsv. Fresh transactions reuse one loaded ruleset per fixture. Body bytes have no newline.

| Stage / cases | Native | Rust pre-fix |
|---|---|---|
| Phase 1, all five | body direct empty; count1; retained empty | body direct0; count1; retained empty |
| Phase 1, all five | processor direct empty; count1; retained empty | same |
| Phase 2/5, fig15, pear16, fresh_fig15, berry15 | body and processor direct0, count1, retained0 | same |
| Phase 2/5, grape17 | body direct1/retained1; processor direct empty/retained empty; count1 each | same |

No other ordered retained message difference appears. The original fixture also observes selected=[JSON] throughout and diagnostic empty except grape phase2/5, where both retain `Request body excluding files is bigger than the maximum expected.`. Native all 70 host calls (35 per fixture) return1, no intervention, status200, no pause/url/log; Rust all headers/body/logging results are Ok(Continue), attachment Ok(()). Public APIs differ: Rust constructs URI/headers instead of returning native URI/header-add codes. No response or connection calls.

## Empty discriminator and failed attempt

Native rejects a literal `"@streq "` at loading, before any transaction. That failed fixture and raw error are retained under initial-empty-operand-rejected/. Final fixtures use direct `REQBODY_ERROR "@streq %{TX.t1427_absent}"`, and likewise processor: TX.t1427_absent is never assigned, so its empty expansion is the operator target. This is ordinary public SecLang macro use, not source instrumentation. Native phase1 matches that comparison and count1, proving present-empty rather than absent. Both engines' processor empty predicate and over-cap processor observations independently check the same empty-target comparator. Do not retain the invalid literal-empty form as a runnable regression.

## Commands and preserved sources

From archive restored as /tmp/t1427 on the stated revision:

```sh
cp /tmp/t1427/client.rs crates/modsec/examples/t1427_author.rs
bash /tmp/t1427/run.sh
python3 /tmp/t1427/compare.py
```

run.sh has exact g++ C++17 flags/pkg-config and two `cargo run --locked -p modsec --example t1427_author -- ...` commands, no offline resolution or test filters. Its successful final run returned0 for BOTH native and BOTH Rust clients. A subsequent display-only `tail -2 /tmp/t1427/*.cargo.log` invocation failed on this platform; that did not invalidate the completed client runs. Final compare.py independently validates all five ordered message streams per fixture, every native/Rust host result, and the exactly expected pre-fix difference. comparison.txt records 10 cases and passes mismatch detection, NOT compatibility. normalized.json is semantic ordered extraction; raw output remains unmodified.

The early source artifact 26c3951e-925c-4b69-9874-22ce7b77e570 preserved both clients before compilation (including subsequently rejected literal-empty attempt). Updated source artifact 5286ab8e-3052-4adb-87b5-88c18855e4ab preserves corrected empty-macro fixtures. Final archive contains client.rs, native.cpp, generator, both configs, all shared inputs, case order, commands, build logs, raw outputs, comparison, environment, hashes and this bilingual report. No binary needs retention; clients rebuild against installed library. The temporary Rust example is removed after evidence capture; author should install client.rs temporarily to reuse it.

## Environment / source / published notices

See environment.txt and license-sources.txt: Rust/Cargo/compiler, flags, kernel, relevant env, pkg-config, linked shared objects, upstream tarball hash and Cargo.lock hash. Native runtime reports ModSecurity v3.0.17 (Linux), pkg-config reports3.0.17, installed /usr/local library unchanged. Official source path /opt/modsecurity-3.0.17; LICENSE Apache2.0. Manifest workspace license/source metadata retained; no new Rust dependency or lock changes, hence no release-age admission changes.

Published advisory metadata was fetched read-only using `curl --max-time 25 -fsSL 'https://api.github.com/repos/owasp-modsecurity/ModSecurity/security-advisories?per_page=10'` and retained in published-advisories.json. This is a bounded first-page known-notice check, not exhaustive assurance. No advisory reproduction or testing performed. Neither cargo audit nor cargo deny was run or required. Source version/provenance checked by runtime/pkg-config/tarball/hash/installed headers, not independent rebuild.

## Boundaries / handoff

Five deterministic benign local cases, original-contract plus minimal; no corpus, XML, multipart, parser-failure, total-limit variants, audit sink coverage, production native linkage or global compatibility claim. No workspace tests, clean workspace build, Clippy, or formatting checks run/claimed; only actual example builds/runs and native build plus comparison are measured here. Author must keep build/test/Clippy/fmt evidence separate with revision/configuration/scope, preserve valid earlier checks, and rerun affected/unconfirmed checks only. Preserve existing #742/#736 later-phase regressions and alter only assertions contradicted by paired evidence. Maintain this counterexample and minimized fixture in a permanent §5.5 regression/gap record with EN/ZH text; gap stays open until independent fixed-version revalidation. This author-side evidence does not replace that review/verification.

## Implementation follow-up

The measured direct-variable lifecycle is implemented in the Rust transaction resolver: `REQBODY_ERROR` now resolves as a present scalar with empty bytes before body inspection, then `0`/`1` after the transaction state records body inspection. Retained macro projection remains independently empty before inspection. Processor error, diagnostics, host outcomes, and post-body visibility are unchanged. Permanent regression: `reqbody_error_direct_scalar_is_present_empty_before_body_inspection` in `crates/modsec/tests/request_fields.rs`; it asserts empty-target direct match and rejects premature direct zero. Original and minimized paired fixtures, clients, commands, raw outputs and hashes are preserved here. Independent fixed-revision native revalidation remains outstanding; this is an open §5.5 gap, not a compatibility closure.

Checks at this workspace revision based on `5cbed6d56cc6c6214e7654511ae556af2dfcb789`: `cargo test -p modsec --test request_fields --locked` passed (90 tests); `cargo clippy -p modsec --all-targets --locked -- -D warnings` passed; `cargo +nightly fmt --all -- --check` passed. Separate check results; no clean-environment build claim.

## Distinguish the two retained observables (review follow-up)

The original request was for literal-framed **scalar expansions**, for example `body=[%{REQBODY_ERROR}];proc=[%{REQBODY_PROCESSOR_ERROR}]`. The committed Rust regression now asserts these exact frames at phases 1, 2, and 5 for each of the five cases: phase 1 is `body=[];proc=[];selected=[JSON]`; phases 2/5 are exactly `body=[0];proc=[0];selected=[JSON]` for the three within-cap cases, and `body=[1];proc=[];selected=[JSON]` for the 17-byte case. These are the #742 requested observables and do not use count macros.

Separately, reviewer comment #6363417074 asked about the new `%{&REQBODY_ERROR}` spelling. A tiny public SecLang probe is preserved in `delimited-flag-probe.conf` with both client outputs. On installed native v3.0.17 this rule is rejected at load (raw diagnostic: “Expecting a variable, got: &REQBODY_ERROR”). Rust loads the rule, but `process_request_headers()` returns the explicit `InvalidMacro("&REQBODY_ERROR")` error; it is not an expansion/readback value. The Rust KAT `delimited_flag_reference_macro_expansion_is_not_the_scalar_readback` locks this behavior, and its native counterpart is a reproducible direct public C++17 client invocation using the preserved client and fixture. Thus `%{&...}` is unsupported as a retained expansion on both sides, at different stages. It is distinct from the supported SecRule selector `&REQBODY_ERROR` (cardinality) used in the original evidence. This records availability/behavior without changing macro policy or claiming parity.

These distinctions answer the successive review points #6363291751, #6363340467, and #6363417074; specifically, the latest expression question is documented as a separate probe rather than conflated with the original literal-framed scalar request.

## Count selectors in retained metadata text (engine follow-up)

The preserved `delimited-flag-probe.conf` is the paired public reproduction for `%{&REQBODY_ERROR}` and `%{&REQBODY_PROCESSOR_ERROR}` in `logdata`: the unchanged installed v3.0.17 C++17 client rejects the rule during load (`Expecting a variable`), while the Rust client loads it and fails during request-header processing with `InvalidMacro`. Rust now rejects count-selector syntax during retained `msg`/`logdata` admission, preserving the native load-stage attribution. The same validation covers the sibling count metadata reference `%{&ARGS}`. It does not alter the supported direct selector form (`SecRule &ARGS ...`), scalar references, or ordinary literal text. Permanent regression is `crates/modsec/tests/duration_text_admission.rs::count_references_fail_at_load_only_in_retained_text`. The paired pre-fix outputs and source remain unchanged above; this does not close the original direct scalar lifecycle gap.

Sibling count probe `count-sibling.conf` uses `%{&ARGS}` in `msg`; the same installed public C++17 client returns load error `Expecting a variable` (raw result in `count-sibling.native.out`/`.err`).
