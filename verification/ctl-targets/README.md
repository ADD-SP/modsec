# Transaction-local target controls (T-2806)

## Scope and design

Ordinary nonempty `ctl:ruleRemoveTargetById=ID;TARGET` is compiled in both
SecAction and SecRule dispatch. ID and tag controls share transaction-owned
removal state. Compiled rules and host input remain unchanged. Controls become
effective only after the controlling rule's actions execute, persist across
later phases, and start empty in each new transaction.

Selection has two distinct gates, following pristine v3.0.17:
- Before resolution, remove a whole declared selector. ID selector comparisons
  are ASCII-caseless; tag selector comparisons are exact.
- Before transformations/operators, remove matching physical collection
  candidates using canonical family and exact member identity. This does not
  suppress siblings, other selector families or unrelated rules. It preserves
  selector position, duplicate multiplicity and surviving order.

Existing scalar targets, custom targets, ordinary TX literals/projections,
rule target unions and their action scheduling remain on their normal paths.
Six permanent tests in `tests/phase1/ctl_targets.rs` cover ordinary, boundary
and invalid inputs, ordering, unions, subsequent TX effects, phase lifetime,
failed controlling chains and reuse of an immutable ruleset.

This is a partial compatibility delivery: native permissive control-token
parsing (numeric prefixes, empty fields and extra semicolons), chained tag
ownership, dynamic tags, and complete observability are not claimed complete.
No target-list syntax rewrite or expression/regex interpretation of ctl member
text is introduced. No public Rust API or dependency changes. #1345's appended
target ordering/multiplicity changes are separate; this patch does not reorder
or deduplicate candidates. Modes and GEO owners were notified of shared regions.

## Baseline and native evidence

`evidence.tar.gz` retains programs, unchanged inputs, commands, manifests,
lossless raw hex native output, Rust output, source hashes and check logs.
Only isolated inert local public-API calls were used; no instrumentation,
network transactions, hooks, official-source changes or modified expectations.

Baseline Rust: `44ccd12406e7d321eedbd58e27714ca4a108b81d`, clean detached
worktree built using the locked replay package. The **before manifest's sha
is the orchestration checkout**, not its compiled Rust source; see
`baseline-source.txt` and binary hashes. Fixed production source:
`ef7f82041112dc4cb3e2b4c9afd58cc6502f7736`; subsequent changes add tests/docs
only. Native pkg-config/runtime both report 3.0.17, linked from /usr/local.
Appendix A archive SHA256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Build parameters, native linkage, tool versions and allowlisted environment
metadata are in the manifests/checks.

The two minimized T2791 originals are preserved verbatim as `minimized.json`.
Before: ID control rejected by Rust; tag member accepted but Rust returned 403
versus native 200. After: both accept, return 200 and agree on compared phase
interventions and ordinary retained messages.

Additional `variants.json`: 28 synthetic cases. All native assertions pass.
14 execute fully on both sides and agree on the compared observations;
14 Rust cases reach the correct phase-1 Deny(403), then the existing replay
host tries attaching a body too late. Those cases are **held**, not passed,
and remain in raw evidence. This separate host-continuation root was reported
to T-2809; engine phase-1 sibling/case/miss behavior has direct Rust tests.

Two original upstream files were copied byte-for-byte into a temporary root:
20 records retained; 8 paired attempts, 12 explicitly held by the existing
offline admission grammar. All 8 have matching compared observations; native
assertions pass 8/8, Rust passes 5/8 with 3 diagnostic assertion holds.
The adapter compares load acceptance, phase interventions, HTTP status and
ordinary retained message projection, not full debug/error/audit semantics,
all captures or undisclosed collections, disruptive metadata, or separate
connection/URI integer returns. No complete compatibility claim or Gap closure.

## Reproduction

```sh
git worktree add --detach /tmp/t2806-baseline 44ccd12406e7d321eedbd58e27714ca4a108b81d
cargo build --manifest-path /tmp/t2806-baseline/Cargo.toml -p modsec-reference-regression-replay --locked
# Use the baseline binary for before; current binary for after:
cargo build -p modsec-reference-regression-replay --locked
python3 verification/modsecurity-regression/paired.py verification/ctl-targets \
  --execute-file minimized.json --execute-file variants.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/t2806-rerun

mkdir /tmp/t2806-originals
cp /opt/modsecurity-3.0.17/test/test-cases/regression/action-ctl_rule_remove_target_by_{id,tag}.json /tmp/t2806-originals/
python3 verification/modsecurity-regression/paired.py /tmp/t2806-originals \
  --execute-file action-ctl_rule_remove_target_by_id.json \
  --execute-file action-ctl_rule_remove_target_by_tag.json \
  --rust target/debug/modsec-reference-regression-replay --output /tmp/t2806-original-rerun
```

Inspect per-case results, not only exit status: existing paired exit zero permits
held cases. Tests/programs are existing reviewed public-API clients, unchanged.

## Checks and inventory

- Clean locked affected build: `cargo build -p modsec --locked`, passed in
  clean=true scratch 0ecd9064-b79e-48c0-9c93-263bcb514d63, preheated_from=null;
  base plus exact checkpoint binary patch. No shared sccache/preheated artifacts.
- `cargo test -p modsec --lib --test phase1 --locked`: 329 library and 128
  phase1 tests passed; additional scalar/TX test subsequently passed (six new
  module tests total).
- `cargo run -p modsec --example three_transactions --locked`: GET Continue,
  POST Deny(403), GET Continue.
- `cargo +nightly fmt --all -- --check`: passed.
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`: passed.
- `cargo llvm-cov -p modsec --lib --test phase1 --locked --summary-only`:
  68.39% total line coverage in this partial target configuration; not a
  workspace or final-acceptance coverage claim. Uncovered modules/paths appear
  unexcluded in the report; no code is excluded to inflate coverage.

§6.2 complete direct/indirect inventory: no new/upgraded runtime, transitive,
build or dev dependency; Cargo.lock unchanged. Existing parser generators
(logos/peg), regex and transformation libraries are reused; native ModSecurity
is verification-only. No dependency admission/age/license/security change.

§6.4 complete direct/indirect inventory: no added or changed unsafe fn/method,
safe function containing unsafe, unsafe impl (including Send/Sync), FFI wrapper,
contract, resource lifecycle, concurrency guarantee or dependency invariant.
Changed compile dispatch, RuleAction representation, transaction initialization/
forwarding, evaluator candidate gates and helpers are safe Rust. Existing PCRE
and transform wrappers can be invoked fewer times, under identical preconditions
and ownership/lifetimes; no wrapper implementation, invariant, contract or
failure handling changes. No affected project-authored unsafe object identified.
