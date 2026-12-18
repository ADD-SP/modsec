# T2774 actual original REG pairs

Participating-author evidence, not independent review or acceptance. Source/tool
revision: `b93c1fa7de77ba30d866b6e4c1e9f2d18b7d0bd6`; engine baseline:
`379b3ee767946ed2289452350cab37f154405961` (no production changes). Build/tests
from `0389b49601c40930169ed0b27872e065ab15812a` are reused only where source and
configuration are unchanged. Final source/tool controls were run on b93c1fa7.

`paired-evidence.tar.gz` SHA-256:
`737f02b818ef2c20229fa574202b1dd8853450830526d4893b4f4ccd1f425667`.
It contains source-only clients, selected original input bytes, all 780 source-bound
case records including raw stdout/stderr and exact assertion subjects, manifest,
clean build/test/example logs. Binaries are omitted; reproduce their recorded build
commands from source. The unpacked directory is `T2774-paired-final2`.

## Actual results

- Inventory: 198 files / 780 records; selected 39 local functional files.
- Executed 117 original cases on both public APIs; no tool/process/predicate faults.
- Native original assertion verdicts: 117 passed.
- Rust original assertion verdicts: 12 passed, 8 failed, 97 held.
- Individual **explicit original** assertions: native 215 passed / 4 not reached;
  Rust 109 passed / 4 failed / 97 held / 9 not reached.
- Upstream-default predicates: native 354 passed / 12 not reached; Rust 339 passed /
  4 failed / 23 not reached. These are separate from explicit originals.
- 109 pairs accepted by both and completed phases; all 109 have equal phase
  interventions and final host status. Of these, 105 have equal ordinary retained
  phase/ID/message/logdata/tag projections; four ordinary-message projections are
  held because Rust does not classify disruptive records in that public view.
- Four pairs reject on both sides. Four native-accepted inputs fail Rust loading:
  `action-allow.json#1`, `#2`, `#3` (unsupported allow action) and
  `action-block.json#2` (unsupported executable block default).
- Four explicit Rust parser-error regex failures are retained independently:
  `action-block.json#1`, `config-secdefaultaction.json#3`, `#5`, `#6`. Equal rejection
  does not pass their original predicates; diagnostic text differences alone are
  not declared engine incompatibility, and reason equivalence remains unadjudicated.
- Nonempty bounded Rust debug/error predicates account for the 97 held case
  verdicts. Their real debug regex outcomes survive, including negative outcomes;
  missing diagnostic coverage is not recast as engine rule failure.
- Remaining original records held: 595 unselected; 35 multipart file-effect
  exclusion; 14 numeric HTTP-version token mapping; 8 action restrictions;
  6 rule restrictions; 5 variable restrictions. None is passed or completed.
- Internal-only assertions: none proven in admitted scope; diagnostic assertions
  are separately classified, not silently waived as internal.
- Overall full compatibility/completion: **not claimed**, including all 117 runs.
  Per-case records and the manifest enumerate unobserved channels.

The actual original command exits **1** because of scored Rust assertion failures,
not a tool fault. Inspect `sides.*.actual`, `checks`, `comparison`, `held_reasons`;
never interpret that status as a broken harness. In exploratory development a
missing native basename initially failed one original debug predicate; passing
original basename through `RulesSet::load` repaired this adapter fault. That
exploratory evidence is not part of these counts. An initial legacy-message
observer comparison also used unlike message channels; final evidence uses the
public ordinary-retained view and holds disruptive classification boundaries.

## Reproduce and checks

Use commands in [PAIRED.md](../../PAIRED.md), the unchanged committed selection,
recorded SHA and Appendix A image. Native runtime `whoAmI()`, linkage, source and
binary hashes, pinned original archive hash and non-sensitive build metadata are
in `manifest.json`. No official file or expectation was modified. No network,
hook, file operator, audit destination or persistent resource was executed.

Checks, each separately scoped:

| Check | Revision/configuration | Outcome |
|---|---|---|
| `cargo build -p modsec-reference-regression-replay --locked` | clean=true container, 0389b496; identical Rust/Cargo source on b93c1fa7 | passed |
| Native `g++ -std=c++17 -Wall -Wextra -Werror ... $(pkg-config --cflags --libs modsecurity)` | clean scratch b93c1fa7, new client binary per run | passed |
| Python REG `test_*.py` | clean scratch b93c1fa7; real known-answer, wrong-answer and error controls | 35 passed |
| `cargo test -p modsec-reference-regression-replay --locked` | clean scratch 0389b496, unchanged Rust source | 7 passed |
| Python reference `test_rust_batch.py` | b93c1fa7 inherited settings | 57 passed |
| `cargo run -p modsec --example three_transactions --locked` | clean scratch, unchanged engine/example | GET Continue / POST 403 / GET Continue |
| `cargo +nightly fmt --all -- --check` | b93c1fa7, Rust unchanged after 0389b496 | passed |
| `cargo clippy -p modsec-reference-regression-replay --all-targets --locked -- -D warnings` | b93c1fa7 inherited Cargo flags | passed |

Tool-only scope: no workspace-wide engine test requirement added. Existing
legacy replay entry points are preserved; affected suite and original §2.1
example are exercised. No new/updated dependencies; `Cargo.lock` unchanged.
No direct or indirect project-authored unsafe/FFI objects changed (inventory in
PAIRED.md). Coverage percentages are not measured here or claimed as acceptance.
