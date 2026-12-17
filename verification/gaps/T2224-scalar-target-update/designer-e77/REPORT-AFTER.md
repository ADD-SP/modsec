# T-2224 paired BEFORE/AFTER author-side evidence

Participating Designer evidence, **not independent verification**. No product edits or commits. BEFORE is actual task base `42f2c8a8056f3a69dced3375b68fd8c13b395bfe`; AFTER is exact requested production checkpoint `ee77aeabe07b6b1c9d720db7f6c83c806e323f0f`. Both Rust sources were clean detached disposable worktrees. Native reference remains the original installed unmodified v3.0.17 measurement, not repeated for packaging.

## Preservation correction
The prior report stated that physical files remained under /tmp across turns. That was true at the end of that turn, but this turn's execution workspace did not retain /tmp/t2224pairs. The original source-only artifact `ac5d45b9-8937-4dbb-a53e-03b217d0eba1` was downloaded (archive SHA256 `86529984a0058129d64d6643f48dbffb3dc44476b6016f39fd9e0d0934c6a934`) and extracted intact. Every fixture passes its original physical-fixtures.sha256 manifest. Inputs and clients were restored directly, **not regenerated or reconstructed again**. AFTER consumed the restored identical byte files at the original physical paths. Inode continuity across turns cannot be claimed. Native and BEFORE are preserved prior observations on these same bytes, not reruns. This explicit persistence limitation does not turn a byte-identical replay into a new fixture variant.

Public provenance remains as in REPORT.md: original scalar-update-unsupported.conf was absent from the cited public #938 comment; all supplied cases are disclosed-label reconstructions. No original fixture claim.

## Commands and environment
`worktree-after.log` records `git worktree add --detach /tmp/t2224pairs/after ee77aeabe07b6b1c9d720db7f6c83c806e323f0f`. `versions-after.txt` records that endpoint and the same Rust/compiler/pkg-config versions and Appendix A tar digest as BEFORE. Empty `git -C after status --porcelain` confirmed clean source before execution. Product primary checkout also remained untouched.

The source client-after is the original client with only dependency path ../before/crates/modsec changed to ../after/crates/modsec. Build:
```
cargo build --locked --offline --manifest-path /tmp/t2224pairs/client-after/Cargo.toml
/tmp/t2224pairs/run-after.sh
```
Build succeeded (dev profile, 16.77s; rust-build-after.log). Script asserts the exact checkout endpoint and verifies original fixture hashes, then executes all 13 configs on the shared fixtures/*.conf and inputs.tsv, saving raw-after and comparison outputs. No native measurement was repeated. Both clients use public APIs specified in REPORT.md. No instrumentation or intervention call. For a fresh recreation of the native observations, see the original report's C++ build/run commands; do not execute generate.py to replace supplied files.

No product regression/test-suite, Clippy, rustfmt or safety run is claimed here. This assignment only builds/runs the scratch public API measurement clients. Author owns product checks. Build and measurement outcomes are separate below.

## Actual observations and assertion results
| Endpoint | Native accepted | Rust accepted | Jointly executed transactions | Ordered message differences | Explicit assertions |
|---|---:|---:|---:|---:|---:|
| BEFORE | 13 | 6 | 48 | 0 | 152 / 152 passed |
| AFTER | 13 | 10 | 80 | 2 | 182 / 184 passed |

Rust AFTER newly accepts scalar-msg, scalar-dot-msg, scalar-allargs-msg and scalar-msg-multimatch. Ordinary scalar-msg, scalar-dot-msg and scalar-allargs-msg each agree in all eight transactions, including original-only, added-only, both, neither, multiple hits, changed key, absent key and duplicate addon. Existing argument-original ByMsg/ById/ByTag controls and changed/absent labels preserve all previously executable observations. Native calls remain recorded as 1; every accepted AFTER Rust phase returns Ok(Continue). Return values are not numerically compared across engines.

**Observed incompatibility: multiMatch does not preserve native ordered match messages.** In scalar-msg-multimatch, transformations are t:lowercase,t:uppercase and the positive operator is @contains quince. On `both`, native rule 87101 emits two messages with data `TX:fruit|quince|quince`, then `ARGS_GET:addon|quince|quince`; Rust emits only the addon message. On `multi-hit`, native emits original then addon twice; Rust again emits only addon once. All messages have msg quince-ledger, tag orchard-target, version orchard-v1 and revision 7. In both cases the following 87102 TX metadata readback agrees (`ARGS_GET:addon|quince|quince`), and 87103 unrelated counts agree (2 or 3). Thus final TX/logdata agreement alone would conceal lost ordered messages. Two explicit matched-message-count assertions fail: expected 2/3, observed 1/1. These are observable differences, not merely internal evaluation-order differences.

Rust still rejects scalar-count-msg, scalar-id and scalar-tag with explicit diagnostics retained in normalized-after.json. Native accepts these; they are bounded controls outside the narrow ordinary ByMsg addition slice. They are load differences, not treated as passing runtime cases. Changed/absent label bypass controls accept and agree.

## Evidence layout and limits
Original raw-native/raw-before remain byte-for-byte preserved; raw-after contains new measured ordered records and stderr. normalized-after.json preserves selected public message fields and phases and identifies differing transaction labels. assertions-after.json separates explicit per-engine count assertions from comparison. summary-after.txt lists all configs and differences. Original non-deterministic native stderr remains unnormalized; no claim of full audit/debug/source attribution parity. Nothing is inferred for untested multiMatch pipelines or broader selector syntax. Full limitations in REPORT.md still apply.

The production owner was informed of the two multiMatch mismatches before packaging. A fix requires a concrete request at a new exact checkpoint; the present artifact is evidence for ee77 only, not a prospective fixed revision. No repeat measurement solely for packaging.
