# Ordinary multipart text-field comparison (T-2537)

## Result and design decision

Tested Rust engine revision: `0f389ba454d4e71585332ee991936ebd42269c55`.
This is author-run functional QA, not independent verification.

Six transactions agree: garden (four fields including a repeated name and an empty value), the same garden with a quoted boundary, a single empty mint field, a single sage field, fresh GET, and a repeated fresh garden transaction. Rules are loaded once and reused. Direct named `MULTIPART_NAME` and `ARGS_POST` selectors, exact literal matches, collection counts and scalar `ARGS_POST:rose` logdata agree before body processing and in phases 2, 3 and 5. Both red and pink occurrences match; the scalar macro yields the last value, pink. The present empty field matches `^$` and has count one, unlike absent fields. No state leaks into fresh GET. All applicable public stage returns are success/Continue with no intervention. Phase 4 is not evaluated because response-body access is off on both sides; no phase-4 claim.

One separate trailing-charset extension case differs; see [MULTIPART-TEXT-PARAMETER-001](../MULTIPART-TEXT-PARAMETER-001.md). Native source comments describe a charset parameter after boundary as noncompliant. Its standards applicability is not settled here, and it is **not** counted as a strictly standard accepted control. No engine correction is made: ordinary boundary-only behavior already works, and changing shared body/error semantics based on this isolated extension difference would exceed the established observations. The gap is explicitly open. No new malformed native trials or further parameter exploration were performed.

Existing Git records reviewed: MULTIPART-NAME-ORDINARY-001, MULTIPART-KEYED-SELECTOR-001, MULTIPART-UNMATCHED-DEFAULT-001 and MULTIPART-TYPED-ERROR-001. Existing grouped `request_body_contracts::multipart_names` covers normal names/repeats/empty values, later direct readback and isolation. Existing body contracts cover lifecycle/error paths. No duplicate engine tests or behavior changes are warranted for the passing ordinary scope. Old reproduction commands naming the former separate `multipart_names` binary now select the module in `request_body_contracts` instead.

## Reproduce

From a clean checkout in `kon-modsec:swarm-v2`:

```sh
bash verification/gaps/T2537-multipart-text/run.sh
cargo test -p modsec --test request_body_contracts multipart_names --locked
cargo test -p modsec --test request_body_contracts --locked
cargo test -p modsec --test phase1 --locked
cargo build -p modsec --locked
cargo +nightly fmt --all -- --check
rustfmt +nightly --edition 2024 --check verification/gaps/T2537-multipart-text/rust.rs
cargo clippy -p modsec --all-targets --locked -- -D warnings
```

The local script generates fixed fixtures, compiles a C++ public-API client against `/usr/local` unmodified v3.0.17, temporarily copies the Rust public-API client to a Cargo example, runs it with the inherited Cargo settings/lockfile, removes that example, and runs the literal checker. It does not make network requests, install dependencies, edit native code, instrument either engine, register hooks or write audit/debug sinks. Native's original default server-log stderr is retained. Only generated local fixtures are read. Temporary binaries go under `/tmp`; the warmed target directory is preserved.

`native.out`, `native.stderr`, `rust.out`, `rust.stderr` are original outputs. `*.normalized` retain case identity and ordered rule ID/message/data only; host results are checked separately. Time, transaction IDs, addresses and source offsets in native stderr are not compared or erased. The checker checks exact expected phase labels, rule IDs, literal values/counts, transaction sequence and host success, not just agreement. It explicitly checks the one known difference rather than silently filtering it. Rules use only ordinary pass/log observations; no policy, security-field, upload or malformed-body tests.

The initial harness had invalid count-macro/empty-streq configuration syntax, rejected during loading, then was corrected before comparison. Artifact `d8d4e226-cf80-407e-9e91-326e0f686d49` records this adapter fault; these attempts are not engine counterexamples or compatible cases.

## Provenance and checks

`environment.txt` records the exact engine SHA, archive/library/lockfile hashes, compiler and Cargo versions, inherited flags, native version and dynamic linkage. `source-identity.txt` records byte equality of the released C/C++ source/header files against the provided archive. No native sources or installed libraries were modified.

`targeted.log` is the one selected existing multipart-name test; `build.log` is the affected locked build. Additional checks are recorded separately in the PR and supplied check logs. Documentation/evidence only: no dependency or lockfile changes. No production, FFI, unsafe block, unsafe function or unsafe impl change; indirect §6.4 objects are unaffected because no production execution path, contract, dependency or invariant is changed. Exercising existing safe public APIs in an evidence client does not itself change those objects. This is not a Safety result or safety proof.

Limits: no claim of complete multipart compatibility, strict-error/status flags, malformed bodies, file parts, encoding, source ranges, byte ownership, concurrency, audit serialization, native/Rust error equivalence, official suites or independent verification. No security work, external traffic, official inputs or scenario use. The open parameter-extension gap and older typed-error gap are not closed by this report.
