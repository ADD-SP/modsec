# T2165 participating design trial (author evidence, not independent)

Exact source origin: a4e9c7e5c65858a33ce0c11af6dc648c878ecadc.
Trial: uncommitted disposable /tmp/T2165-trial only; primary product untouched.
Source hashes and focused patches are included. No implementation commits.

## Design

Carry an ordinary single named query capture replay flag to the existing action
scheduler. Reverse capture snapshots with their aligned matched contexts. Carry
physical candidate index in scheduled action entries; publish that candidate's
capture ranges from its owned subject immediately before TX RHS expansion. Keep
existing adjacent assignment scheduling and intervening action slots. Initialize
retained captures from the final replay candidate even without a replayable TX
assignment. No value-equality lookup (duplicates stay distinct), ordering change,
message multiplicity change, unsafe/FFI change, or chain/multiMatch broadening.

## Measured outcome

Reused exact restored physical input files at /tmp/T2165-pairs for all trial
calls. Original archive d1cd05d9-cee1-4061-80d5-a410576d1bb7 was restored this turn;
byte identity is preserved, not inode continuity with prior turns. Native,
BEFORE and original AFTER results were NOT remeasured. Only modified-source
trial was run, not the same endpoint AFTER again. The retained evidence bundle
includes original source clients, inputs, raw records, normalized records,
allowlisted environment/version details and original comparison reports.

80/80 ordered public message observations and 80/80 counts agree with installed
unmodified native v3.0.17 observations: public, ordinary, altered-label,
multiMatch and no-capture groups each 16/16. Before and original AFTER were
59/80. Public positive `/crate?crate=Nectarine&crate=Apricot`:

- native: fruit `/Apricot/Nectarine`; witness `path=/Apricot/Nectarine;c=Nectarine`
- BEFORE: fruit `/Nectarine/Nectarine`; witness final capture Nectarine
- original a4e9c7e AFTER: fruit `/Apricot/Apricot`; witness final capture Apricot
- scratch trial: same ordered fruit and witness as native.

This is measured observation equality within the finite inputs, not proof of
complete compatibility. Assertions separately verify URI/order/length, stage
success, positive method/URI/status/witness controls, and fresh negatives.
Native/Rust raw phase representations differ and are not compared as message
semantics; native public stage integer success and Rust Continue are asserted
separately. Only common public message ID/text/logdata and order are compared.
Mixed selectors/no-capture residuals outside these inputs remain outside scope.
No new native calls, intervention calls, traffic, instrumentation or safety work.

## Checks (tracked separately)

All Rust commands at exact base plus included trial diff, stable toolchain and
locked dependencies; RUSTC_WRAPPER empty, RUSTFLAGS='-D warnings',
CARGO_TARGET_DIR=/workspace/target. Original environment versions remain in the
paired evidence. Commands below run in disposable trial checkout.

- Build: `cargo build --locked -p modsec`: PASS.
- Tests: `cargo test --locked -p modsec --test replay_design_trial --test multi_match`:
  PASS, 4 replay tests and 13 multiMatch tests actually ran, including protected
  named_query_multi_match_orders_physical_occurrences_before_transform_rounds.
- Original committed new regression on final trial source: FAIL, 1 test ran,
  actual retained message count 1 vs asserted 2 (path assertion before it passes).
  This is an assertion defect, not an architectural blocker: native also retains
  exactly 1 message. Original fresh miss also incorrectly asserts Some(empty)
  although no assignment creates that TX member. Scratch test correction expects
  1 retained message and None on miss, preserving substantive path/final capture
  assertions. It is an explicit measured-contract correction, not a claim that
  the unchanged committed test passed. Author should move corrected regression
  into an existing shared test binary's submodule as assigned.
- Formatting: `cargo +nightly fmt --all -- --check`: initially FAIL for new test
  line wrapping only; formatted; same command PASS. Prior valid tests/build reused.
- Clippy and workspace tests: NOT RUN (focused disposable design scope only).

No architectural obstacle remains for this finite ordinary scope. Author must
inspect/adopt source, add permanent broader typed regression coverage and perform
production checks/review. Trial patch is not an independently accepted fix.

## Reproduction and retention

Extract archive under /tmp and run:
`bash /tmp/T2165-trial-evidence/source/reproduce.sh /workspace`
using a repository containing the pinned source commit. The script applies the
source-only trial patch and compiles the public Rust client from source. Inputs
are shared physical files in T2165-pairs/inputs, not regenerated or transformed.
Original native reproduction source/commands are in T2165-pairs/source; do not
reuse archived executables (none included). Original paired REPORT preserves
historical provenance; this report supersedes it only for the trial conclusion.

Physical source worktree and evidence are left at /tmp/T2165-trial,
/tmp/T2165-pairs and /tmp/T2165-trial-evidence during this turn; archive protects
against disposable /tmp reset. No secrets/full environment/cache collection.
