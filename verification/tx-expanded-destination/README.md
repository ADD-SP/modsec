# Expanded TX destinations — T2897

Author evidence only; rapid iteration, **§2.2 remains unmet**. Gap
`T2856-REG-EXPANDED-TX-NAME` remains open pending independent review/retest.

## Design and scope

Assigned base: `64959e3d4ecbd8db89079f006cc0b59e92613892`. Production/tests:
`15958cee6` (full SHA in Git), measured checkpoint
`4471a7d87443a83f97c672da219338565b3e439e`. Later edits only repair/extend the
ad-hoc replay clients, retain evidence and document results. RULE.msg lane
T2896 edits different evaluator sites and the visibility of the RHS resolver;
no dependency or overlapping logic is required here.

The old runtime validator treated an expanded destination as source assignment
syntax: it rejected ordinary punctuation, including an equals supplied by a
header. The released scanner also consumes `}%` as a macro terminator unless
`%{` starts another macro (`seclang-scanner.ll:690–692`). Rust retained that
syntax percent. A generated PEG target-template rule now removes that percent
**before** expansion; substituted bytes are never rescanned. Resolved rule names
accept nonempty printable ASCII (including spaces), fold ASCII case, and retain
first-created display labels. Expanded destinations support implicit one, plain
assignment and relative updates; an empty expanded destination is a no-op after
applicable RHS expansion. Rule selectors/counts and RHS macros can read these
names. Equals inside a macro selector are not extra assignment operations.

Host TX APIs retain strict identifier validation. Literal assignment admission,
extra-equals rejection and unsupported-target errors remain separate. Non-UTF-8
and control-byte destination names still produce typed State errors: **not a
parity claim for arbitrary bytes**. Dynamic deletion, general literal punctuation
assignment, persistent/custom-provider RHS combinations, non-ASCII names and
full native debug rendering are outside this bounded change.

## Actual paired results

`evidence/pairs.json`: **16/16** local public-API pairs match explicit known
answers for load acceptance, continuing request phases and retained rule logdata.
Cases cover equals, punctuation, literal macro bytes (single pass), hyphen edges,
spaces, comma/apostrophe supplied as data, relative updates, adjacent macros,
macro-close percent, literal/count/RHS readback, empty/missing destination and a
rejected extra-equals control. `reproduce.py` executes 12 verdict KAT/fault
controls; `evidence/faults.json` additionally records real missing-file failures
on both clients and a typed Rust macro failure with no later phase execution.
These are bounded observations, **not all-channel equivalence**.

The existing confined runner also reexecuted the same admitted 16 originals,
with unchanged full inputs/expectations, identical UTC data and sockets denied.
For `collection-tx-with-macro.json#2`, native and Rust now complete **all five
phases**. HTTP/error/audit/parser assertion checks pass on both; the original
Rust **debug assertion still fails**. It is not waived or counted as a pass.
Previously Rust stopped at State::InvalidName, so later checks were held;
`evidence/original-before.json` preserves T2884's original counterexample,
`evidence/original-after.json` preserves this run. The original JSON snapshot and
rules are retained here; full original bytes, manifests, source snapshots and
raw outputs are in artifact `a82c8fa0-a73b-43b1-8889-3b0e799aa965`
(SHA-256 `41f29adad582de01a89c104694fd71e5be9c2dea24cbd3943142e69de8cf6966`).
Overall runner exit 1 is expected: 12 Rust originals complete but fail diagnostic
predicates; four unrelated State errors remain on this base, which does not yet
contain T2884's RESOURCE repair. No claims are made for those errors or for full
host-channel compatibility. The small replay's `original-exact` uses unchanged
rules with only the relevant synthetic header; the confined run supplies the
**entire original transaction**.

## Checks (commands, scope and outcome separately)

All Cargo commands use inherited flags and `CARGO_NET_OFFLINE=true`; Cargo.lock
is unchanged. `evidence/environment.txt` records allowlisted versions/linkage.

- Affected tests: `cargo test -p modsec --lib --locked`: **340 pass**;
  `cargo test -p modsec --test ordinary_macro_setvars --locked`: **126 pass**,
  including four new integration tests. Logs are in `evidence/`.
- Clean affected build: `cargo build -p modsec --lib --locked`: **pass** in clean
  scratch `3fe7ae92-a69b-4767-901f-4700ceb8e33e`, no preheat/shared sccache.
  Scratch base is the assigned SHA with exactly the changed `state.rs` and
  `action_list.rs` copied in (SHA-256 respectively
  `cc95a59641057d0d205c1dc5783cb9f7dfe2929793a650220ecab090ba853d48` and
  `0070542d1aa40ab138e05b98b248d06c9bc0098b5d3da911b9a3ee6188b024dd`).
  Offline resolution initially lacked registry entries; only locally cached,
  locked public crate index/archive/source files were copied, then build passed.
  No network or dependency changes. Log: `evidence/clean-build.log`.
- Workspace regression: `cargo test --workspace --locked`: **2640 pass, 15
  existing ignored**, including `phase1::section_2_1_get_post_get_ruleset_is_transaction_local`.
  Job `job-0000000000005013`, exact checkpoint above; log artifact
  `fcfa670c-f837-4ada-95ad-8808980023c3`.
- Clippy: `cargo clippy --workspace --all-targets --locked -- -D warnings`:
  **pass**, same job; artifact `3460f01a-67fc-446c-bea4-e7810eb95917`.
  After the replay-client sequential-error fix, the changed example was rebuilt
  and rechecked with `cargo clippy -p modsec --example tx_destination_replay --locked -- -D warnings`: **pass**.
- Formatting: `cargo +nightly fmt --all -- --check`: **pass**, same job and
  rerun after replay-client edits (nightly version in environment file).
- Coverage: not measured here; no final-acceptance coverage claim.

Initial local test compilation used a nonexistent header mutator and root error
import; fixed to the public borrowed-header API and typed state module. A new
readback test exposed source admission rejecting equals **inside** macro
selectors; pristine v3.0.17 accepted/read them, so the generated macro token was
corrected and all affected tests rerun. The first replay client eagerly called
both phases in an array; it now calls them sequentially, with an actual typed
failure control proving no body phase follows header failure.

§6.2: no new/upgraded dependency at any level. §6.4 author assessment: no added,
modified or contract/invariant-affected project unsafe object. New paths are
safe PEG/string/byte-map operations. Existing regex selection may consume new
key bytes, but its byte-haystack, ownership, concurrency and FFI invariants are
unchanged (arbitrary bytes were already valid haystacks). No FFI/unsafe/Send/Sync
contract changes. Independent Safety must assess direct/indirect scope; this
statement does not replace its per-object conclusion.

## Reproduction (isolated local data only)

```sh
export CARGO_NET_OFFLINE=true
cargo build -p modsec --example tx_destination_replay --locked
c++ -std=c++17 verification/tx-expanded-destination/probe.cpp \
 $(pkg-config --cflags --libs modsecurity) -o /tmp/tx-destination-probe
python3 verification/tx-expanded-destination/reproduce.py \
 /tmp/tx-destination-probe "$PWD/target/debug/examples/tx_destination_replay"
cargo build -p modsec-reference-regression-replay --locked --offline
python3 verification/modsecurity-regression/paired.py \
 /opt/modsecurity-3.0.17/test/test-cases/regression --benign-incomplete \
 --rust target/debug/modsec-reference-regression-replay --output /tmp/T2897-originals
# Existing runner exits 1; inspect original checks rather than treating that as parity.
```

The native library is pristine v3.0.17 through its public API, with no oracle
instrumentation or input/expectation edits. No traffic, hooks, real session data,
credentials or external targets are used.

## Current-main composition update (2026-12-18)

Merge `ca92cae644423d57b47e4904b8ab5b3b66f24908` integrates public main
`c796b2d5439975be9dea8c5e321856ba6953ab2b` (#1410). The merge is clean;
production TX repair, both Gap histories and all distinct evidence are retained.
Main adds rule-result diagnostics in `evaluate.rs`; no TX assignment code,
Cargo.lock, dependency or unsafe contract changes were needed. The added
`host_debug::expanded_tx_destination_readback_emits_real_rule_results_without_changing_state`
test composes punctuation assignment, RHS readback and later true/false rule
results with transaction-associated host observations. Its locked offline
`message_logging` execution passed (1 selected test); the initial command used
an incorrect target `phase_diagnostics`, ran no tests, and was corrected.
Broader checks are tracked separately in the PR/job evidence. Existing pristine
paired inputs/results and clean affected build remain bounded historical
evidence, not a new all-channel parity claim. Debug gaps stay open pending
independent scope assessment; §2.2 remains unmet.

### Conditional phase-default composition (#1411)

Merge `1653775111e531afd3e385f6ba2ff27a8cf0b2eb` integrates public main
`5cf41ea36c70c20f1af4de2e80ce788845ff7aed`. Its conditional phase-default
ordering change is in `compile.rs`; TX destination implementation, both Gap
histories, dependencies and unsafe contracts are unchanged. The new shared-target
`default_action_setvar::conditional_defaults_preserve_expanded_tx_punctuation_before_disruption`
regression covers early/late defaults, deny/redirect/pass, punctuation destination
assignment and RHS copy before intervention, phase-2 selector readback, and
POST/GET/POST isolation. Targeted locked offline execution passed (1 test).
An initial `--test default_actions` command named a nonexistent target and ran no
tests; the corrected target is `default_action_groups`. Integrated workspace,
Clippy and formatting outcomes are tracked separately in the PR/job evidence.
Prior paired/native and clean-build evidence remains revision-attributed and
reusable only for unchanged scope. No Gap closure or §2.2 claim.
