# T-1727 author-side paired early media-label evidence

## Subject and endpoints

This is participating-designer/author-side evidence, not independent verification or a product PR. No tracked repository files were changed. Temporary examples live only in scratch `git archive` trees.

* Genuine repaired main BEFORE: `dfacc32e2b0af527cafeffe9034b1b0fb4b475dc` (merge #883).
* AFTER: `74d1198e0efc60f70de90d7d597a4d59f6e03486`.
* AFTER's exact sole parent and merge-base equal BEFORE. No moving default-head metadata is used to identify either test subject. `endpoints.stdout` verifies the selected archived source/config/lock bytes against those Git objects. `after-delta.patch` preserves the production delta. Both Cargo.lock files are identical; no dependency changes.
* Native observations are my original public unchanged v3.0.17 results from artifact `8a5663c7-b9e2-4dba-8294-ab2e0c0e2f24` (archive SHA256 `f00a67644887036ea3a8faba5c958cdfcc9cffdf9ae11dd0871f0f9691adf971`). Those original source files and raw outputs are included under `t1727-native/`, but its compiled executable was deliberately omitted. No archived binary was executed. Original native reports describe the original archive, not the binary contents of this source-only bundle.

## Physical fixtures, configuration and sequence

Both actual Rust executions opened the SAME physical `/tmp/paired/t1727-native/shared.conf` and `inputs.tsv` that were restored unchanged from the native evidence. SHA256:

* shared.conf: `0ac23d7a7a4a846c8bea10e2626280e47e2419cf859b5eb76ec61992723e15fe`
* inputs.tsv: `37d6fd04e1f32f6b35e91d2d084558c9ee46d4060f40f9ade1d94e5d4993ce43`

The full rules are loaded once per executable; `SecRuleEngine On`, 40 harmless ordinary pass/log rules, exact RESPONSE_CONTENT_TYPE predicates, scalar/copy logdata, TX stage copies and pear witnesses, mango misses. No policies, disruptive actions, body-access directives, response-body calls, instrumentation, network or live traffic are used. Each file row creates a fresh transaction; order is preserved across 49 rows sharing the ruleset only. The fixtures include original saffron/indigo, pear/plum, empty/absent/unrelated, attached empty slice, parameters, case variants, spaces, leading semicolon, duplicate last/empty, fresh absent/pear reuse and no attachment.

Native order: `processConnection(127.0.0.1,1234,127.0.0.1,80)`, `processURI("/palette","GET","1.1")`, optional header attachment before phase 1, request headers, optional attachment between 1/2, request body with no appended bytes, optional attachment after 2, response headers `(200,"HTTP/1.1")`, logging. No phase 4.

Rust order: construct `Request::with_uri(b"GET",b"/palette")` with request protocol `HTTP/1.1`, full request line `GET /palette HTTP/1.1`, the same addresses/ports, no request headers/body. Native `processURI` prefixes its version with `HTTP/`; the Rust field is explicitly the resulting protocol, not bare `1.1`. Create transaction; initial snapshot; `attach_response_headers` at the physical timing indicated above; execute phases 1,2,3,5 in order, attaching status 200 and protocol HTTP/1.1 immediately before phase 3. Record every attachment/phase Result and ordered snapshots. This tests runtime header attachment, including before phase 1; it does not separately exercise the Request builder preloading variant.

Snapshots retain ordered IDs/message/logdata through `messages()`, plus byte-preserving accessors, TX p1/p2/p3/p5 via `tx_get`, optional scalar via `readback`, and ordered raw headers/count. No projection is used to replace a real phase return. Missing TX is distinguished from a present empty value. Rust message display and byte accessors agree for all these ASCII records. The client uses only public safe Rust APIs.

## Actual findings

Both builds and 49-case executions succeeded (exit 0). Native accepted all 40 rules; all native recorded API returns were 1. Both Rust loads accepted all rules; all 196 phase results per endpoint were `Ok(Continue)`. Every Rust attachment returned `Ok(())`.

| Comparison against retained native | BEFORE | AFTER |
|---|---:|---:|
| Cases with rule-message or TX differences | 20/49 | 0/49 |
| Differing message/TX snapshot fields | 140 | 0 |
| Retained-prefix mutation failures | 0 | 0 |
| Host null vs Rust present-empty observations (not parity claims) | 60 | 60 |

The 20 BEFORE counterexamples are the ten nonempty-token rows each under before1 and between1_2 (including fresh pear). BEFORE phase 1/2 rule scalar text was empty when attached early; matching IDs and TX witnesses followed that empty value. Later copied TX and retained earlier messages preserved those wrong stage-time bytes. AFTER equals native in all captured stage snapshots' ordered message IDs, exact messages/logdata, and TX presence/bytes, not merely final scalar text.

Example before1 pear: native and AFTER phase1/2/3/5 scalar logdata are `scalar=[text/pear]`; BEFORE phase1/2 are `scalar=[]`, phase3/5 are `scalar=[text/pear]`. Between1_2 pear: native and AFTER phase1 empty, phase2/3/5 pear; TX.p1 remains empty downstream. Late after2 pear: all engines phase1/2 empty, phase3/5 pear. A prior record is never retroactively rewritten.

All standard after2 cases, fresh-absent and no-attachment controls agree even BEFORE. Phase3/5 current scalar/matching/TX-witness records agree BEFORE and AFTER; BEFORE's later copy-log record differs only where it reads its earlier wrong TX snapshots. Therefore “later phase differences” in the table do not mean later scalar computation regressed. The exact per-case IDs/logdata and both raw phase streams are preserved in `summary.tsv`, `*.stdout`, `*.normalized.json` and `comparison.json`.

Parameterized values stop at the first semicolon without trimming. Value case and token whitespace are preserved; header-name case is insensitive; duplicate last wins, including an empty last value. Mango never matches. All 49 fresh transactions and ordered borrowed headers/counts were checked. No response-body conclusion is inferred.

## Host non-equivalence and scope limits

Native's public anchored `resolveFirst()` returns null for an empty scalar, including no Content-Type. Rust `readback` reports None before attachment, but Some(single empty value) once an empty/unrelated/missing-Content-Type header slice is attached. All 60 host differences are exactly native null/empty vs Rust present-empty/empty; all nonempty scalar bytes agree even BEFORE. These host APIs are not structurally equivalent and do not demonstrate early rule-text parity by themselves. Native has no atomic empty-slice attachment; zero ordered add calls are a no-op. Rust intentionally distinguishes an attached empty slice from no attachment. Status/protocol are supplied through different host APIs but at the same phase-3 boundary. No assertions on native/Rust host presence equivalence are weakened: those are reported separately rather than relabelled as equal.

No builder-preload, phase4/response-body, extension contexts, dynamic operators, counts in rule syntax, detector/collection projections, late mutation/re-attachment errors, typed-error paths, arbitrary bytes, or official/CRS/random corpus was executed. This temporary 49-case evidence cannot replace the author's permanent normal/edge/error/fresh regressions or the required independent review/verification. The historical native unsupported empty `@streq` fixture is retained separately and is not silently accepted or counted; shared.conf uses accepted `@rx ^$` for the empty predicate, exactly as in the original native run. No production changes or new unsafe/FFI scope originate in this evidence work; no §6.4 conclusion is claimed.

## Commands and check ledger

Initial source extraction: `git archive <exact endpoint> | tar xf - -C /tmp/paired/<before|after>`; copy `client.rs` as `crates/modsec/examples/t1727_paired.rs`. Production source and lock remain unmodified. Actual final commands per endpoint:

```
CARGO_TARGET_DIR=/tmp/paired/target-<side> RUSTFLAGS='-D warnings' cargo build -p modsec --example t1727_paired --locked --offline
/tmp/paired/target-<side>/debug/examples/t1727_paired /tmp/paired/t1727-native/shared.conf /tmp/paired/t1727-native/inputs.tsv
CARGO_TARGET_DIR=/tmp/paired/target-<side> RUSTFLAGS='-D warnings' cargo clippy -p modsec --example t1727_paired --locked --offline --no-deps -- -D warnings
rustfmt +nightly --edition 2024 --check /tmp/paired/client.rs
python3 /tmp/paired/compare.py
python3 /tmp/paired/selftest.py
python3 /tmp/paired/verify_endpoints.py
```

Build: both exit 0, locked offline, default dev profile, separate target directories. Execution/comparison: both 49-case programs, all comparator assertions, and 2 known-fruit-record comparator rejection controls pass (exit 0). Clippy: both exit 0, scoped to example and affected library, no-deps, -D warnings. Formatting: temporary consumer rustfmt check exit 0. These are separate successful steps; no workspace cargo test, product formatting, coverage or independent acceptance is claimed. Final formatted consumer was rebuilt and rerun on both endpoints. `*.stdout` and `*.stderr` preserve actual bounded-command logs; no full environment is collected.

Environment: rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1 (3acc79c0c 2026-11-05), nightly rustfmt version in provenance.txt, Linux x86_64. Declared RUSTFLAGS=-D warnings; CARGO_TARGET_DIR as above; no custom feature selection. Native optional features, sources, build settings, license/advisory-source metadata and original commands are in t1727-native/provenance.* and its reports. No new Rust dependencies were added; identical locked dependencies were reused, not reevaluated as a release change.

To reproduce from a source checkout with the two Git objects and image dependencies, extract this source-only bundle then run `bash reproduce.sh /workspace`. The script extracts new scratch trees, builds new binaries, and preserves scratch outputs; it never runs an archived executable or edits the checkout. To remeasure native instead of reusing its originals, rebuild public native.cpp using its original run.sh. `verify_endpoints.py` documents the exact original extraction verification and expects `/tmp/paired/before` and `after` as used in this run. This source-only bundle omits all compiled executables, target directories, .git and full environments.

Reproduction check: the source-only `reproduce.sh` sequence was actually executed successfully with fresh scratch source archives and separate new targets; stdout/stderr are retained. Its Rust raw results were byte-for-byte identical to the first executions. Endpoint byte checks were then rerun against that reproduced scratch tree, also exit 0. `reproduction/` contains its separate build/Clippy logs. The final script additionally invokes that already-tested endpoint verifier directly. Native was deliberately not rerun in this assignment: historical native fixture bytes are verified, not the identity of an inode across disposable workspaces; the two current Rust invocations used the very same extracted physical files.
