# Bounded ordinary chain status correction (T-2970)

The first red/green pair is `member_status::{fully_matched_status_only_member_contributes_437,unmatched_status_only_member_has_no_effect}`.
The baseline fails the former with 403 instead of 437 and passes the latter.
`red.log` and `green.log` retain that first run (baseline `dec73c2b93e33a1a92050b6922a83998cacdfb9a`; fix `6d63512b0623ac54428054b97357c503185361be`).

## Design

Pristine v3.0.17 `RuleWithOperator::evaluate` recurses into children before
`executeActionsAfterFullMatch`. `actions/data/status.cc` sets the intervention
status without being a disruptive action. Full-match actions unwind leaf to
starter, so the first explicit status in starter-to-leaf order wins. A literal
explicit phase-default status runs on the starter too, before its explicit
status, and supersedes descendants. The implicit 403 deny fallback is **not**
a runtime default status action.

The compiler retains explicit ordinary statuses by physical source-rule position,
not inherited rule ID. It folds the winning status into an existing starter Deny
when grouping a completed chain. It does not invent Deny on a continuation or
status-only/pass rule, execute a failed chain, or mutate transaction-wide status.
Private default metadata distinguishes explicit status from implicit fallback.
No public API, evaluator, dependency, FFI or unsafe contract changes. The new
metadata and grouping loops neither add nor alter an unsafe entry point or impl;
existing operator/FFI calls receive exactly the same conditions and lifetimes.
No project-authored unsafe object is directly or indirectly affected.

## Evidence and reproduction

- `original.json` is the byte-identical original issue-2423 fixture, SHA-256
  `941922315483f677c22a9df012b0d2c8fac455a88c5f70fcac2f744549511af7`.
- `observations.json` summarizes original #1419 `sides.native` / `sides.rust`
  and the new replay. Full immutable artifact references and source SHAs live in
  `../gaps/CHAIN-MEMBER-STATUS-001.json`.
- Originals 1-3 now return Rust 437, matching native 437 instead of prior 403.
  Original 4 still returns Rust 200 versus native 437: its header/TX-pattern chain
  matching is outside this fix. All four original expectation records are preserved.
- 16 reduced accepted configurations cover ancestor priority, explicit versus
  implicit defaults, deny/block/pass, first/member/suffix misses, 100/599 boundaries
  and native deny's 200-to-403 normalization. Four invalid Rust cases preserve
  existing load errors; native invalid-range acceptance is not claimed.
- Permanent Rust tests also replay original 1-3 and GET/POST/GET transaction
  isolation, with a later independent deny after a failed chain.

```sh
CARGO_NET_OFFLINE=true cargo test -p modsec --test chained_rules member_status --locked --offline
python3 verification/chain-member-status/reproduce.py /tmp/status-probe
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked --offline
python3 verification/chain-member-status/original_pair.py /tmp/status-originals target/debug/modsec-reference-regression-replay
```

The temporary probes reuse public APIs and the existing isolated runner; they are
not production dependencies or a new general verification platform. Original
replay compares the existing partial observable contract, not full compatibility.
Rust nonempty error-log predicates in originals 1-3 remain held. Cross-rule status
persistence, redirects and broader chain/message behavior remain unclaimed.
No Gap closure or §2.2 milestone is asserted. Check results and measured coverage
are recorded separately in `checks.json` at the tested revision.

Probe self-checks: known matched 437 / miss 200 cases pass; missing file and
missing argument return 2; malformed `SecRule` reports load rejection without a
status frame. Missing processes/compile failures fail via subprocess checks.
