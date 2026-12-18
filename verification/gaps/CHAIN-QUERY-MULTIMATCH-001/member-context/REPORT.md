# Ordinary chain member templates and query rounds (T-2748)

## Scope and measured counterexamples

Author-only measurements; independent reviews and confirmation are pending.
This is local inert functional QA, not security testing. All fields contain
ordinary flower labels; there is no network traffic, instrumentation, source
modification of ModSecurity, official-test modification or external target.

BEFORE production: `4bff7b2dfb254bfbd2fd28c54f1949606c565c62`.
The first pilot isolates messages and logdata at all three chain members: its
ordered retained and structured channels agree. Adding TX writes of each member's
`RULE.msg` and `RULE.logdata` exposes a separate mismatch:

- Interior `bloom=Orchid`, followed by an open gate: native writes
  `m1=interior orchid;d1=interior n=2`; Rust writes empty fields.
- Terminal gate: native writes `m2=terminal open;d2=terminal n=2`;
  Rust substitutes the starter template.
- With no starter metadata, Rust's early starter records borrow a descendant
  template; native's early records remain empty.
- A terminal multiMatch query completes with the final changed round's
  MATCHED_VAR in the parent's message, not its first success.
- A starter's `nolog` suppresses completed-chain delivery, but not the already
  emitted successful query rounds (including empty interior/terminal records).

The files `pilot-*` preserve both pilot inputs and raw results. Rust pilot stderr
includes Cargo output where Cargo launched the client. `inputs.txt` contains
120 exact configurations: query multiMatch at starter/interior/terminal; metadata
on all members, any one member, or none; lowercase, adjacent unchanged lowercase,
lower/upper/lower return rounds, or no multiMatch; and log/nolog controls.
Each ruleset is reused for eight ordered fresh transactions: mixed-case hit,
closed late gate, unchanged value, repeated physical values, nonmatch, missing
query field, uppercase value, and the original positive case again.

BEFORE observer-mode results: complete equality in 24/120 configurations;
chain-log equality in 57/120; later TX-readback equality in 36/120; all transaction
and phase observations agree. These categories are independent, not additive.
`before-comparison.txt` lists each difference. `before-*.out` and
`before-*.stderr` concatenate exact per-configuration raw streams using only an
added `case|NAME` separator. `before-client.rs` is the executed initial Rust
public client source; its host stderr prints five fields. `before-native.cpp`
is the original native client source (successful runs are unchanged by the
later parser-error reporting addition).

## Correction

Compiled chain members retain their effective source templates: a declaration
replaces that field, while absence inherits the nearest ancestor's declaration.
Message and logdata inherit independently. Assignment expansion uses these
templates, separate from the starter-owned round records and completed-chain
metadata. The existing completed-chain highest-ancestor metadata precedence is
unchanged. Early starter records use the starter's own declarations, not metadata
folded from a descendant. Ordinary query round delivery happens before final
log controls; completion continues from the final committed query context.
This uses the existing candidate/round action dispatcher, without replay,
test-specific rule IDs, selector-union changes or production FFI.

`boundaries.txt` adds 12 configurations: three independent placements of message
versus logdata per query position, and a present template expanding to empty
whose declaration is inherited by the next member. `rejected.txt` preserves
three attempted literal-empty member declarations: native and Rust both reject
loading before any transaction. These are rejection observations, not successful
transaction cases. The first failed attempt and both diagnostics are retained
in `t2748-*-load.*`; the initial runner aborted there, rather than counting
unexecuted remainder as passing. The corrected complete run includes all
132 accepted configurations; those attempted literal-empty transactions are
inapplicable after rejection, not silently omitted.

AFTER public results in the adjacent raw files: 132/132 complete configuration
transcripts agree with no callback, and 132/132 agree with a structured callback:
2,112 executed transactions total, plus the three agreed load rejections.
Compare five phase outcomes, no intervention, ordered rule association and
message/logdata on both retained and structured-delivery channels. Native TX is
read through a later rule's public macro expansion, never private state. Rust
also checks all eleven host TX fields against that readback in the permanent
`chained_rules::member_context` regressions. The existing interior and other
chain tests remain intact, including the historical ignored witness.

## Reproduction and environment

From the repository root, with a new output directory:

```sh
python3 verification/gaps/CHAIN-QUERY-MULTIMATCH-001/member-context/compare.py --self-test
python3 verification/gaps/CHAIN-QUERY-MULTIMATCH-001/member-context/reproduce.py /tmp/t2748-new
cargo test -p modsec --test chained_rules --locked
cargo run -p modsec --example three_transactions --locked
cargo +nightly fmt --all -- --check
cargo clippy -p modsec --all-targets --locked -- -D warnings
```

The reproduction driver compiles the saved C++ source against installed pristine
v3.0.17 and the Rust public example, uses the exact saved inputs, and saves every
raw stream, command, parser rejection and build/version/environment record.
Its small comparator has equality, log-only mismatch, TX-only mismatch,
missing-result and bad-phase known-answer controls. Regressions consume the
saved native public transcripts, not fabricated expectations. No normalization
except mapping absent Rust message fields to native empty strings is performed.
Raw native stderr is preserved but is **not** an error-log equivalence oracle.
Host TX stderr is additional Rust evidence, not a native private-state claim.

The final adjacent AFTER raw files and `environment.txt` bind the tested
production/evidence revision `d5d5340c03b76b667ca39da9801fa75204bb8747`.
They supersede the initial run at `9fdfe81d8b07b2871749c4ee188f6a704105162a`.
The final run includes the query-only delivery/final-context restriction from
`0afbbf159e068aa0f5bb51d27a81ed713eaeeebe` and all three load rejections in
`rejected-results.txt`. The subsequent evidence-only commit changes no source
or test input. Full independent re-execution remains pending.

Author job `job-0000000000004777` passed on that exact revision:
locked clean affected build (isolated `/tmp/t2748-clean-target`, inherited Cargo
settings), `cargo test --workspace --locked` (2,401 passed, zero failed,
15 existing ignored/held tests), the section 2.1 example, nightly format check,
affected all-target Clippy with `-D warnings`, comparator known-answer controls,
and the complete fresh paired reproduction (2,112 transactions, zero differences;
three agreed load rejections). Ignored tests are not passed or compatible.
Raw workspace log artifact: `9b537152-c35c-4222-8cd8-c55485b90b63`.
Complete fresh reproduction archive: `260b0448-268b-4875-b2d9-ead759ecd020`,
SHA-256 `c815920325bd8dae83bb53780b760d5e01b4677d3dc586c8dbf186bb3ebb46f8`.
Other check logs are archived by the same job.

The saved environment records inherited Cargo configuration, compiler versions,
native runtime identity, dependency flags and dynamic-library resolution.
The native archive SHA-256 matches Appendix A. No RUSTFLAGS override,
dependency update, routine cleaning or target-directory deletion occurs.

Main was refreshed and merged at `3a44711c811231d7eaf3ce4c4c279f67829a24f6`.
Since the assigned baseline, changes affect physical numeric action-envelope
parsing and concurrent audit output, not the changed chain-template code; the
merge was clean. The standalone combined ARGS-selector PR #1314 is excluded.

## Held scope and safety inventory

The broader Gap stays **open**. No closure is requested for selector unions,
standalone combined ARGS selectors, negative operators, other variable families,
target/action updates, nested metadata references, non-TX effects, audit
serialization, textual error-log equivalence, arbitrary transformations,
MATCHED_VAR selectors as subsequent predicates, original unavailable historical
rules, or security/adversarial cases. These were not executed in this assignment
and are held, not passed, completed or compatible. The added 12 boundaries and
no-callback mode were not run BEFORE; there is no BEFORE claim for them.

No dependency/lockfile, unsafe block/function/impl, FFI wrapper, caller contract,
resource lifetime or Send/Sync invariant is added or changed. Production changes
are safe compiler-owned template strings and safe evaluator references at
existing action slots. Regex inputs/borrow contracts and allocation ownership at
the FFI boundaries are unchanged; there is no identified indirectly affected
section 6.4 object. The native C++ public client is verification-only and never
linked by production Rust. This inventory is not safety clearance.

## Cumulative main reconciliation (2026-12-18)

Integrated main `748d46d6e6147f560823671910488aaf242c3b18` cleanly after
`cbb17de5d190d1893c12f513e102614e31d78eb6`. The actual cumulative main delta
from `3a44711c811231d7eaf3ce4c4c279f67829a24f6` includes #1312, #1317,
#1318, #1320, #1319, #1316, #1327 and #1323 (not only the earlier verification
updates). Production changes are limited to JSON scalar-root argument parsing
in `request_body.rs` (#1316) and transaction-local REQBODY_PROCESSOR_ERROR
setvar expansion in `state.rs` (#1319). The remaining changes concern offline
verification, fixtures and documentation. No compiler/evaluator chain-template
conflict or selector-union change is present.

JSON membership and setvar expansion share argument/state machinery with the
bounded query-chain behavior. Therefore this integration requires fresh affected
chain, arguments and ordinary-macro suites, the complete saved public paired
chain reproduction and comparator controls, as well as the section 2.1 example,
nightly fmt and affected all-target Clippy. The new main semantics do not change
this PR's safe string/reference handling or any unsafe/FFI contract; no newly
affected section 6.4 object or dependency change is identified. This is an
impact inventory, not independent safety clearance. Results on the reconciled
revision will be recorded on the PR; prior results are not relabeled as new-head
execution. Broader exclusions above remain held and the Gap remains open.
