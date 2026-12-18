# Standalone TX count multiMatch (T-2865)

## Design and scope

Rapid iteration; §2.2 remains unmet. This is a bounded admission and execution
extension, not complete multiMatch support. The five public outstanding inputs
from #1379 are preserved under `verification/tx-count-capture/inputs/` and its
historical before/after output. The permanent Gap is
`verification/gaps/T2838-TX-COUNT-CAPTURE-001.md`; it remains open pending
independent verification.

Root cause: the compiler explicitly rejected every TX-count multiMatch rule.
The existing TX-count evaluator also applied all transformations once and had
no successful-round contexts. This change admits only standalone, positive,
non-disruptive TX counts with existing numeric/string/non-global regex operators
(excluding GeoLookup). Chain starters/members, negation and deny/redirect remain
explicitly unsupported with multiMatch. Other selectors' admission is unchanged.

The decimal count is snapshotted before effects. Existing prepared transformations
produce original and transformed subjects; only adjacent identical rounds are
collapsed. Each successful subject owns its match context and capture ranges.
The existing standalone round dispatcher publishes captures, TX setvar effects,
expanded metadata, callbacks and retained messages for that round. Optional groups
are published at commit, not during eager collection: a group matched by a later
round must not leak backwards into an earlier message. Without multiMatch the
previous early capture publication (including negation/failed chains) is unchanged.

No RequestCount evaluator, appended-target behavior, dependency, FFI contract or
unsafe implementation is changed. Design coordination with T-2863 confirmed
disjoint evaluator arms and separate test modules. Existing safe regex APIs are
called for more subjects; indirect PCRE2 paths require the assigned independent
Safety impact assessment. No unsafe exemption or self-approval is claimed.

## Evidence and reproduction

Implementation checkpoints: `8305996b3f40d5f8d7409e8f0c564b53db78c0de`
and `a6279c4fc9ad62fe77e56f964c578084b6c7f4c3`. Initial checkout:
`9385a10be2f8fd8e0063cb26f201f387f6025399`.

```sh
bash verification/tx-count-multimatch/reproduce.sh
cargo test -p modsec --test request_count --locked --offline tx_multimatch::
cargo test -p modsec --lib --test request_count --test phase1 --locked --offline
cargo clippy -p modsec --lib --test request_count --test phase1 --locked --offline -- -D warnings
cargo +nightly fmt --all -- --check
```

The existing reviewed task clients use only public APIs, ordinary isolated
synthetic inputs, and unmodified installed Appendix A ModSecurity v3.0.17.
No external test traffic, instrumentation, hooks, secrets or adversarial inputs.
`verification/tx-count-capture/provenance.txt` retains archive/dependency provenance;
`provenance.txt` records this run. Outputs under `after/` include the original
five fixtures and two added boundary fixtures. Historical failures are not removed.

Author paired replay: all 24 original file pairs (66 transactions and two
rejection pairs) equal, including the five previously rejected inputs. Additional
optional-group/unchanged-round fixtures: two pairs / six transactions equal.
The original comparator prints the five as `OUTSTANDING ... equal` because its
historical task scope is intentionally unchanged; `--include-outstanding` makes
any remaining discrepancy fail. The comparator compares ordered callbacks,
retained messages, metadata and TX readback per transaction, checks stage returns
and ownership, and rejects unexpected fields. Native diagnostic wording/reference
rows are retained but not compared, as documented in the earlier README.

Permanent grouped tests replay the five fixtures and both boundary fixtures,
cover absent/present-empty/present keys, fresh transactions, miss and disabled
controls, unchanged transforms, captures, phase-two readback, and explicit error
boundaries. Tests first exposed unchanged-round overcounting; adjacent dedup fixes
that case. An earlier test-only type mismatch and a temporary misplaced dedup
edit were corrected and rerun; neither is in the delivered source.

Limitations: no complete compatibility, random validation or independent result
is claimed. State-dependent operator operands/effects between rounds, custom
transformation/action side effects, disruptive/chain/negated multiMatch, timing,
concurrency, audit/storage and all intervention APIs are not certified. Legacy
single-count dynamic operands remain covered by the existing capture regressions.

## Check ledger (source revision 614aed2)

All checks retain inherited Cargo settings; dependencies locked/offline. Later
changes only add documentation and saved evidence, so source-equivalent results
are reused rather than repeating unaffected checks.

| Check | Command/configuration | Outcome |
| --- | --- | --- |
| Clean affected build | `cargo build -p modsec --locked --offline`, private `clean=true` container, no preheat/sccache | PASS (23.44s); dependency registry copied, no build artifacts |
| Normal/boundary/error | `cargo test -p modsec --test request_count --locked --offline tx_multimatch::` | PASS, 5 tests |
| Affected regressions / §2.1 / KAT | `cargo test -p modsec --lib --test request_count --test phase1 --locked --offline` | PASS, 336 library + 200 count + 131 phase1 tests; library includes transformation known-answer tests |
| Clippy | `cargo clippy -p modsec --lib --test request_count --test phase1 --locked --offline -- -D warnings` | PASS |
| Format | `cargo +nightly fmt --all -- --check` | PASS |
| Public-API paired fixtures | `bash verification/tx-count-multimatch/reproduce.sh` | PASS, 24 original + 2 additional pairs |
| Comparator regressions | `python3 -m unittest discover -s verification/tx-count-capture -p test_compare.py` | PASS, 5 tests |

Archived build log: `cafd2639-09f1-4149-8798-8fdba6dd37ad`;
regressions: `adb1c36b-744f-42e3-b8a0-3d189d0e910d`;
Clippy: `a601d5d3-13ed-4bd9-9c74-1901bd39f04b`.
Workspace-wide integrated testing is reserved for the integrated revision; this
PR does not claim official full-suite/CRS completion or final coverage thresholds.

Scoped coverage: `cargo llvm-cov -p modsec --lib --test request_count --test phase1
--locked --offline --summary-only` PASS on the same source, cargo-llvm-cov 0.9.2.
Line coverage **74.53%** (23,621 / 31,694 lines) for this affected-test selection;
no exclusions were added. This is not whole-workspace coverage. Unselected body,
response, extension and other integration paths account for uncovered code; no
claim is made that every branch of the new admission/scheduler is measured.

Final source revision: `614aed292ac94acc2b6d2f2608a433f8bc2313bb`.
Final diff audit removed an unintended capture-planning guard outside TxCount,
restoring that unrelated path byte-for-byte. All ledger checks and paired replay
were rerun after this correction; the final-source ledger above supersedes the
earlier a6279c4 results. Coverage archive:
`d4894969-9fa9-4bee-936b-fdfd20c379ce` (same scoped line percentage).

## Incremental review reproduction (ad9dafa2)

Review #1389 at `a44b8bc818cbd87096906df3705f0603c70de84c` raised possible
cross-round capture leakage. Author reproduction did **not** confirm it. The
existing TxCount arm already appends `(captures, capture_subject)` to
`leaf_query_captures` for each successful context; the common path transfers
these to `query_round_captures`, and `execute_count_rounds` selects the indexed
pair before metadata/actions. The cited `planning_state` publication belongs to
RequestVariables with target updates, not standalone TxCount. No production
change was made, preserving legacy non-multiMatch planning byte-for-byte.

A stronger permanent witness, `inputs/distinct-rounds.conf`, uses
`^(0|3)(0)?$` with `t:hexEncode,t:hexDecode`: subjects `0 → 30 → 0` yield
TX.1 `0 → 3 → 0`. TX.2 starts as `seedtwo`, is populated only in round two,
and then retains `0` when absent in round three. Native and Rust both retain:

```text
0|TX:Bloom|0|0|seedtwo|1
30|TX:Bloom|30|3|0|2
0|TX:Bloom|0|0|0|3
```

The grouped regression asserts all three retained records, accumulated action
readback, final TX.2, phase-two readback and three fresh transactions; saved
native replay separately exercises `/`, `/garden?petal=Rose`, `/`. The unchanged
public native client uses local unmodified ModSecurity 3.0.17 (pkg-config),
g++ 14.2.0; original archive SHA-256 remains
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Rust is 1.100.1. Saved outputs are `after/distinct-rounds.*`.
`reproduce.sh` now enforces 24 original + 3 additional file pairs, all equal.
No external traffic or instrumentation. This is author evidence, not independent
review, Gap closure, or proof for state-dependent operands/custom effects.

Incremental ledger on `ad9dafa2ff221a0dbc6631b209a70283f4c623eb` (inherited
settings, locked/offline): focused `cargo test -p modsec --test request_count
--locked --offline tx_multimatch::` PASS 6 tests; `cargo test -p modsec --lib
--test request_count --test phase1 --locked --offline` PASS 336 + 201 + 131;
`cargo clippy -p modsec --lib --test request_count --test phase1 --locked
--offline -- -D warnings` PASS; `cargo +nightly fmt --all -- --check` PASS.
Public paired replay PASS (24 + 3 pairs). Reused clean affected production build
and scoped coverage above: production/dependencies unchanged; new test code was
compiled/run and linted, coverage was not recomputed. Artifacts: regressions
`a20aa795-a2e5-4d1e-b131-aed0bf2ddff1`, Clippy
`8f19057f-267b-4031-8655-e75abcc077bb`, replay
`5ce3ebf5-da3d-44c8-b09c-c5461d972edd`. Later changes are documentation only.
