# T-2268 production-checkpoint AFTER: participating author evidence

Agent-5360 actually built and ran Rust at exact requested production checkpoint `ca2aadfda950608f7220fee9dd4c6fdcb2311811` in clean disposable `/tmp/t2268-pair/source`. Task workspace.base from get_task remains `08a954ffffbca112b11b8f9a093376cbdf48d0c5`. Primary product untouched. This is participating Designer evidence, NOT independent verification or approval.

## Provenance and reproduction

Combined archive retains original BEFORE, original native v3.0.17 observations, intermediate Rust AFTER endpoints and their reports. This report supersedes conclusions only for the newly measured endpoint. Source-only prior artifact `53bb9445-98e6-40ad-9688-5ac598037588` SHA256 `3ca748ae54cdcb479c3fd5e137f96ae26700d55a0d88608b8e9aa52364729d73` restored because physical files did not survive turn reset. Historical inode continuity is NOT claimed. No fixture regeneration. Rules/inputs have exactly original lengths and SHA256; current files remained unchanged around each consumer. See after-production/restoration.json and runs.json. Original native stdout/stderr reused byte-for-byte, NOT rerun. Both historical and current file identities are retained without conflation.

Extract archive into a directory containing evidence/. Create sibling source/ with a clean checkout of `ca2aadfda950608f7220fee9dd4c6fdcb2311811`. Execute `sh evidence/reproduce-after-production.sh`. It builds public client.rs against locked dependencies and runs Rust on the shared physical rule/input files. Original native public-interface source and baseline reproduction remain in REPORT.md and reproduce.sh; do not run prepare.py between stages. No archived executable is used. No instrumentation.

## Actual observations

12 configurations, 177 transactions: counts equal 177/177; full ordered streams equal 150/177 (previous endpoint 141/177); deliberately limited metadata-excluding projection equal 165/177 (NOT full compatibility). Native count/hit assertions 354/354 passed. Both sides' recorded load, phase return, known method/URI and final witness checks passed. Analysis exit success is not a blanket compatibility assertion.

All in-scope regex-name configurations now have exact ordered public observations: original public 12/12, lower/mixed 15/15 each, inline-reset lower/mixed 15/15 each, altered-label lower/mixed and inline-reset variants 15/15 each: total 132/132 exact. This includes nonmatching, singleton, repeated identical and distinct physical spellings, selection/count, later TX, order and multiplicity on the finite fixtures.

Original public singleton tx0, both sides:
- rule225503: `1|ARGS_GET_NAMES:regex(^hamper$)`
- rule225505: `HaMpEr|ARGS_GET_NAMES:HaMpEr`
- rule225506: `1|1|HaMpEr|ARGS_GET_NAMES:HaMpEr`

Extended lower/mixed tx12 `/market?HAMPER=PLUM&hamper=PEACH&HaMpEr=APRICOT`, both sides:
- rule225503 count3 (selector metadata regex differs only by the fixture's actual pattern casing).
- rule225505: `HaMpEr|ARGS_GET_NAMES:HaMpEr` (previous Rust HAMPER mismatch fixed).
- rule225506: `3|3|HaMpEr|ARGS_GET_NAMES:HaMpEr`.

Tx8 `/market?hamper=APRICOT&HAMPER=APRICOT` now fruit and later HAMPER on both. Altered basket tx12 now fruit and later BaSkEt on both. Raw ordered observations and normalized per-transaction records retained under after-production/.

Remaining out-of-scope controls are explicitly OPEN: literal name controls exact7/15 each, broader ARGS_GET values metadata exact4/15 (limited15/15). They account for all 27 remaining full-stream differences; no claim those families are fixed or globally compatible.

## Separate command results and limitations

- Build `cargo build --locked -p modsec --example t2268_pair`: PASS, stable default debug, exact endpoint; after-production-build.log.
- Execution `python3 run-after-production.py`: PASS, 12 Rust consumers, native explicitly reused.
- Analysis `python3 analyze.py after-production`: PASS assertions and recorded differences; after-production-run.log.
- Tests, Clippy, formatting and Safety: NOT run/claimed; author owns product checks.

Allowlisted source/lock/compiler/cargo/pkg-config versions in after-production-environment.txt; native original runtime/options in environment.txt. No full environment, credentials, binaries, databases, traffic, intervention calls, instrumentation, corpus or security testing. Finite benign local fruit pass/log observations only. No acceptance or exhaustive compatibility claim. Original public-source provenance and unspecified historic facts remain disclosed in earlier reports. Source-only evidence screened before packaging. Physical files retained under /tmp/t2268-pair this turn, with durable archive for byte restoration.

## Final request-specific coverage

Requested final checkpoint measured fresh after exact-head assertion, not inferred from earlier checkpoint. All normalized streams are unchanged from actually measured 25bf6f7620bc6de5a27dcb4b570e3b08533e911e. Public tx0 and lower/mixed distinct-name tx12 retain the above matching values and later TX readbacks. Every nonmatch and altered-label control in the preserved matrix remains equal in the in-scope configurations. Bare ARGS_GET_NAMES is NOT present in this original matrix and was NOT measured; the bare-selector exclusion is therefore not established by these observations. No native repeat was performed.

For this turn the immediately preceding combined artifact 3a8ef799-7636-44f5-8634-9810ac066f7d (SHA256 cd682581b80da452a6ebea2b7d5c13a6d42101ea0ab319293240134cd190a127) was restored without regenerating inputs. Physical files were again absent at turn start; current bytes are hash-verified against original BEFORE and unchanged during execution. No historical inode continuity claimed. Primary /workspace remains untouched.
