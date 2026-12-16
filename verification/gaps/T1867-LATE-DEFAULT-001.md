# T1867-LATE-DEFAULT-001

- **Category/status:** confirmed load/behavior compatibility discrepancy; implementation present in T-1876, independent native rerun and post-fix review pending. Do not close until independently verified against unmodified v3.0.17.
- **Original evidence:** public PR #919 comment 7777131240 at tested integrated SHA `d74f10d86cf713d8fa66b3653bc6d0c88d6a0fec`; full comparison artifact `417ffa27-3b2a-4a2e-8708-0bd5bfb35e73`. The report's minimized input and results are preserved here.
- **Minimized input, ordered physical units:**

  `00.conf`
  ```apache
  SecRuleEngine On
  SecRule REQUEST_HEADERS:X-Fruit "@streq kiwi" "id:986400,msg:'late'"
  ```

  `01.conf`
  ```apache
  SecDefaultAction "phase:1,pass,log,t:lowercase"
  ```

- **Original paired observation:** native v3.0.17 sequential physical-unit loads return `1,0`; matching `KiWi` creates the phase-1 `986400`/`late` message without intervention. Native combined bytes also accept. Ordinary Rust split and combined compilation rejected at `00.conf:2` with “rule requires phase:1 and pass or deny”; both composed APIs also rejected. Explicit local phase/pass/log removed that failure. Public native output and provenance are in artifact above. This record does not claim arbitrary repeated native RulesSet load equivalence.
- **Participating-designer native characterization:** after confirming #934 merged, agent-4477 independently ran the unchanged installed 3.0.17 through public C++ API: 28 configurations × split/combined = 56 processes, 51 accepted rulesets and 153 fresh synthetic transactions. Source-only report, exact commands, original minimized configs and raw evidence are retained in `native/`; artifact `b10023e1-e3a3-47a1-9c01-600bdf5c2e69` SHA-256 `eb17d40ad10440d943700200dfd401ef7e61b138a9e4b3fb24ef00398ecadf01`. Original minimal split loads `1,0`; combined load `1`; ordered `KiWi/LyChEe/KiWi` yields `late/none/late` at phase 1. Controls cover no default (native accepts but does not match lowercase rule; Rust's no-default error is intentionally not generalized), phase-2 default (does not transform implicit phase 1), explicit phase 2, nonmatch, local `t:none`, local `nolog`, multi-label, before/after, errors and fresh transactions. Same-phase duplicate defaults accept with repeated native loads but reject combined files, kept distinct. This is participating measurement, **not independent post-fix Rust verification**.

- **Root cause:** compiler loaded defaults in source order. It retained later transformation vectors for pre-declaration rules but did not use the characterized phase-1 ordinary default to supply omitted rule phase/action requirements.
- **Implementation in T-1876:** keep phase-default pre-scan data (including the lowered default) while retaining the ordered validation pass. For an ordinary rule with no explicit phase and no chain parent, a future phase-1 default can provide the inherited pass/log action metadata; the existing phase-selection and local action semantics remain in the shared compiler. Transform selection continues to use the effective transformation slot. No arbitrary fallback, unsupported action, or special rule ID handling is added.
- **Permanent public regressions:** `crates/modsec/tests/late_default.rs` checks combined ordinary `Engine::load`, split ordinary `load_sources`, composed sources, matching `KiWi` after lowercase, message `late`, nonmatching `plum`, local `t:none`, explicit phase-2 non-leakage, and retained missing-default failure. Existing composed-unit tests cover multi-label order and declarations before/after rules. Native fixture bytes are retained under `native/original-minimal/`.
- **§6.4 scope:** production change is safe Rust in `crates/modsec/src/compile.rs`; it introduces or modifies no unsafe function/method/block/impl, FFI call, unsafe invariant, dependency, or unsafe-reachable path. The added tests and docs are also safe. No §6.4 object is directly or indirectly affected by this change.
- **Author checks:** failing regression reproduced before implementation on the initial T-1876 checkout: focused test failed with `missing phase and pass or deny` for combined and split composed compilation. At checkpoint `fd21e21c587bbca90b25a28572e1bd6c72a66a46`, `cargo test -p modsec --test late_default --test implicit_phase_default_transform` passed (5 + 4 tests), and `cargo +nightly fmt --all -- --check` passed after formatting. Remaining required command outcomes are recorded in the PR ledger.

## Author verification ledger

Rust implementation revision `a06564d9649abab700845534c56dcac3086eceef` is based on the assigned checkout after #934; no source or dependency edits occurred after the recorded runs.

- `RUSTFLAGS='-D warnings' cargo build --locked -p modsec` — passed.
- `RUSTFLAGS='-D warnings' cargo test --locked -p modsec --lib` — 269 passed.
- `cargo test --locked -p modsec --test late_default --test implicit_phase_default_transform --test ordinary_transformations --test method_units --test default_action_crs --test default_action_setvar` — all selected targets passed; included 5 late-default cases, 4 #934 implicit-phase cases, 6 ordinary-transformation cases, 22 method-unit cases, default-action CRS cases (2 fixture-dependent ignored), and 9 setvar cases.
- `cargo test --locked -p modsec --test phase1` — 93 passed (§2.1 scope).
- `cargo test --workspace --locked` — passed, including doctests. Fourteen explicitly fixture-dependent CRS/upstream-config tests remained ignored because their pinned §A fixtures are unavailable; the exact ignored tests are listed in `/tmp/t1876-workspace.log` from the author run. This is a scope omission, not a reported failure.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` — passed.
- `cargo +nightly fmt --all -- --check` — passed after applying `cargo +nightly fmt --all` to the initial formatting differences.
- `cargo audit` (cargo-audit 0.23.0; advisory DB loaded 1,651 entries; Cargo.lock scan 43 crate dependencies) — exit 0, no findings printed. `cargo deny check licenses sources` (cargo-deny 0.22.1) — passed. `Cargo.toml`, crate manifest, and `Cargo.lock` are unchanged; no dependency was added/upgraded, so no new release-age admission check applies.

These are author checks only, not the required independent post-fix native comparison/review. No full CRS suite, coverage, randomized comparison, or Safety Agent report is claimed for this local task.
