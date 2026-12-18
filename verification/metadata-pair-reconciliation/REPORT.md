# Quoted metadata pair reconciliation (T-2768)

## Decision and exact scope

At main `58df8578be9d04e5203055ee8bf0db462bc88a54`, the disputed
`accuracy:'7',maturity:8` produces **accuracy 7 / maturity 8** in both
unmodified v3.0.17 and Rust public message APIs. The Gap's **7/0** claim for
these same bytes is stale/incorrect, not a second observable or an order variant.
The existing correction in `2d749a37a170f168b14ea2a712988983ceef3b3e`
(PR #1218, T-2531 / T2525-002) already changed the old regression's 7/0 to
7/8 and fixed independent-field lowering. This task makes no engine change.
Historical patches are preserved in `evidence/`; the mistaken Gap sentence
originated in `ee148637f66ffbbfa96fbb7d58dede2ea8e0a261` and was not updated
with the later correction.

Different bytes **do** have different results. Every row below was run for
both SecAction and SecRule, with comma separators and ASCII single quotes:

| Case prefix | Terminal metadata | Native and Rust |
|---|---|---|
| qf, original | `accuracy:'7',maturity:'8'` | accept, 7/8 |
| qr | `maturity:'8',accuracy:'7'` | accept, 7/8 |
| mo | `accuracy:'7',maturity:8` | accept, 7/8 |
| mr | `accuracy:7,maturity:'8'` | reject |
| ra | `accuracy:1,accuracy:2,maturity:3` | accept, 1/0 |
| rm | `maturity:8,accuracy:7,maturity:9` | accept, 0/8 |
| bare_forward | `accuracy:7,maturity:8` | accept, 7/0 |
| bare_reverse | `maturity:8,accuracy:7` | accept, 0/8 |
| mixed_space | `accuracy:'7', maturity:8` | accept, 7/8 |
| reverse_mixed | `maturity:'8',accuracy:7` | accept, 7/8 |

**22 executed configurations:** 20 accepted and 2 rejected on both sides.
Native callbacks and Rust retained RuleMessage records agree on ordered
message count, rule ID, text, accuracy and maturity in these cases. Accepted
requests complete headers without intervention. Native severity 0/empty data
and Rust absent severity/logdata are preserved raw, not claimed identical
optional API representations. No runtime exists for rejected rulesets.
The native scanner's `FREE_TEXT_QUOTE` permits commas but stops at an apostrophe;
quoted-first, bare-first and both-bare operands are therefore not interchangeable.
Read-only source inspection: `src/parser/seclang-scanner.ll:442,556–557,577–578`,
`src/actions/accuracy.cc:36–38`, `src/actions/maturity.cc:36–38`.
No instrumentation or modified reference source was used.

## Provenance and reproduction

Original T-612 report, PR #328 comment #7722931094, discovered Rust SHA
`54e9ac0329861d1dcb7b1e60dc9b9923069eae8f`, concerns **both quoted** fields:
native 7/8 versus then-Rust 7/0. It is a historical engine difference, not
invalidated by this report. `cases/original_*.conf` reconstruct exactly the
one-line inputs preserved in the Gap (no added engine directive or log action).
The fresh T2744 inputs add `SecRuleEngine On`, `log`, and different IDs; both
forms were run here and yield the same numeric fields. The regression also
places logdata/tag/rev/ver/severity *before* the terminal pair; those extra
metadata fields do not explain 7/0 versus 7/8.

T2744 original artifact `3781361e-8a55-4039-8b86-153730844f4b`, SHA-256
`12892e5f2564e6c2f88dac96bcaea7d970ce6d4f2c4cc45c1571991258a13543`,
records `4bff7b2dfb254bfbd2fd28c54f1949606c565c62`. Its public clients,
12 exact inputs, original raw results and README are retained unchanged under
`archive-t2744/`. Binaries/build directories and its standalone Cargo manifests
are deliberately not copied. Its original unlocked Cargo invocation refreshed
dependencies; this is **not** reused as locked-build evidence. This task did
not rerun that historical SHA. Fresh results use the workspace lockfile offline.
`SHA256SUMS` authenticates retained files; it does not authenticate inaccessible
historical artifacts.

```sh
bash verification/metadata-pair-reconciliation/reproduce.sh /tmp/t2768
(cd verification/metadata-pair-reconciliation && sha256sum -c SHA256SUMS)
cargo test --offline --locked -p modsec --test message_logging
cargo test --offline --locked -p modsec --test phase1
cargo +nightly fmt --all -- --check
cargo clippy --offline --locked -p modsec --all-targets -- -D warnings
```

`evidence/` contains raw current-main observations, allowlisted toolchain and
reference versions, archive hash, linkage and build log. The native client preserves T2744's public API operations, adding only runtime
version output and argument/file guards. The unchanged original is archived.
`evidence/runtime-identified/` repeats the same 22 cases at engine-equivalent
`6030feec5edeffdb1818cc13a636bfbe180a9ded` with that updated native client;
the primary `evidence/native/` and `evidence/rust/` remain the original main run.
The runtime identifies itself as `ModSecurity v3.0.17 (Linux)`. The fresh Rust client reads the *same files* rather
than regenerating parallel inputs. Both use GET `/x` in-memory only. No network,
external data, hooks, official expectations or reference changes. Production
Cargo flags are inherited. The script temporarily stages one example and removes
it on exit; invoke from a clean repository root. No automatic compatibility
classifier is introduced: the table is a bounded inspection of raw outputs,
with accepted/bare and rejected/mixed known-answer controls. Permanent test
`message_logging::rule_messages::quoted_accuracy_and_maturity_are_independent_metadata_fields`
already asserts both directives, all original controls and surrounding metadata;
this PR adds comma-space and reverse mixed controls. Related generic tests are
`message_logging::numeric_following_message` and
`message_logging::secaction_numeric_boundary`.

## Held, exclusions and closure

- **Held:** original source artifact `4c1467c7-3dad-4807-9d31-9cb9a2774015`,
  raw `1a6af2ca-e103-4d9b-861f-58eab34cbedf`, corrected SecRule source
  `d77eb551-c670-4324-b57a-d3397a1b7efa`, raw
  `6fdb07f3-324b-4599-8c10-5de475867282`. Download attempts for the latter
  two returned `artifact unavailable`. Exact older probe ordering or a historical
  raw-report transcription error cannot be determined without those files.
  We do not claim these originals have been re-executed or passed.
- Historical Rust behavior is sourced from Git/report provenance, not a fresh
  execution of the old engine. Current results do not prove original probes
  were identical. The contradictory *same-input current expectation* is resolved.
- Independent current-head review/integrated verification is pending. Gap stays
  open pending that decision; no full metadata parity or general closure claim.
- T2531-001 source framing, later actions after bare fields, escaped-quote
  completeness, default actions, Include, official suites, full CRS and random
  verification are **held/not executed here**, not counted compatible.
- No production/API/dependency/lockfile changes. Direct and indirectly affected
  project-written unsafe/FFI objects: **none**. Tests and offline capture clients
  do not change production memory contracts. No Safety clearance is asserted
  for unrelated objects. Rapid iteration §2.2 remains unmet.

## Author checks

- Clean container (`clean=true`, no preheat/shared sccache), baseline checkout
  `58df8578be9d04e5203055ee8bf0db462bc88a54`, with the exact final changed
  test file copied in (SHA-256
  `1051e0bcf54d51c88b53cffc05adbb0ba4d5d038e265d52474404e34176034f2`):
  locked offline `message_logging` **282 passed**, including the named paired
  regression. Production source and Cargo.lock are identical to this PR.
- Initial clean offline attempt was **held/environment failure**, missing cached
  `json-event-parser`; no test ran in that attempt. Resolved locally, without
  traffic, using `cargo vendor --offline --locked /tmp/t2768-vendor` in the
  warmed workspace and transferring the generated source directory/config.
  Clean retry command:
  `cargo --config /tmp/t2768-vendor-config.toml test --offline --locked -p modsec --test message_logging`.
  No compiler/linker flags were overridden; this changed only local dependency
  source resolution. Raw clean build/test log is separately archived.
- Shell syntax and SHA256SUMS checks pass. Native missing-argument and nonexistent
  input-file controls return exit 2; success and load-error controls are the raw
  paired cases. Additional phase1/fmt/all-target Clippy results are reported in
  the PR against their exact checked revision.
