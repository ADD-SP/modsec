# Value multiMatch application rounds (T-2917)

## Design and observations

Rapid iteration; §2.2 is **not** met. Author measurements are not independent
verification or Gap closure. Only local benign synthetic transactions were used.

Baseline: public main `e004aee19701ef9de863d23c588474fc4e8ffa43`, including
`72a6711b58d7353cdafdbf7d7ab3dac61b101c69` / #1393. Both public clients were
built and executed independently of the earlier T-2906 client archive. The exact
original POST `/grove?cedar=maple` reduction was reproduced: native emits one
`round / 1|maple`, Rust two (`1|maple`, `2|maple`). All five phases complete;
no intervention. Neither oracle source nor oracle expectations were modified.

The prepared transformation helper appended every output. Some selectors then
removed adjacent equal bytes; combined argument values did not. This evaluated
the operator and replayed captures, actions and log delivery for an unapplied
lowercase transform. Native `RuleWithActions::executeTransformation` appends only
when the transformation reports application. This is **not** universally byte
inequality: `length` and nonempty parity transforms report application even with
equal output, while `cmdLine` and `compressWhitespace` report length changes only.
An unreported spelling change still feeds the next transformation.

The generic selector evaluator now uses an application-aware helper before
operator execution, rather than selector-specific gates or post-match dedup.
The comparison resets per physical occurrence: equal physical values remain
independent and a changed round returning to old bytes is retained. `t:none`
still clears earlier transforms. Custom transforms retain one round per
successful call (their public trait has no native application flag); errors
propagate. The old intermediate-results helper remains for specialized scalar,
TX and count paths whose existing scheduling is outside this bounded change.
No public API, FFI, dependency, manifest, or lockfile change is made.

## Executed paired scope

`replay.py` generates 156 fixed cases, not formal random validation:
- ARGS, ARGS:fern, ARGS_GET:fern, ARGS_POST:fern and ARGS_NAMES;
- query, body, duplicate physical values, source-case collisions, empty/missing;
- lowercase, uppercase, repeated/returning rounds, trim, t:none reset;
- length-equal, parity-equal, cmdLine/whitespace unreported-change controls;
- captures, TX increment, later capture witness, ordered callbacks and retained
  records, five phase returns/intervention, and a second fresh transaction.

Before: **102/156 equal**. After: **151/156 equal**, including the exact reduction.
All 156 results and raw stdout/stderr are preserved, not silently skipped.
The remaining five (`case-045` through `case-049`) already differed before the
repair: selected ARGS query/body collision visitation order (native body first,
Rust query first). Round counts now agree; order still differs. Their exact
rules and both outputs are in `residuals/`, under the existing broad exclusions
in `T2782-ADJACENT-OBSERVATIONS.md`. This report does not claim those fixed.
`cases.tsv` explicitly lists the 151 matching native snapshots used by the
permanent regression, not all 156 as compatible. The generator retains and
reports all five mismatches on every run.

Native snapshots are actual pristine v3.0.17 public API outputs, not rewritten
expectations. Rust tests consume those snapshots, assert public host outcomes,
and check TX isolation. Unit tests separately cover high bytes, application flags,
empty subjects and custom transformation failure. Unknown-transform rejection
is a public-load regression. Comparator known-answer/fault tests reject missing
output, differing values, rejected loads, incomplete records and nonzero exits.

## Reproduction and evidence

```
CARGO_NET_OFFLINE=true cargo test -p modsec --lib multimatch_ --locked
CARGO_NET_OFFLINE=true cargo test -p modsec --test request_fields value_transformation_rounds --locked
python3 -m unittest discover -s verification/value-transformation-rounds -p 'test_*.py'
OUT=/tmp/t2917-new WORK=/tmp/t2917-clients bash verification/value-transformation-rounds/reproduce.sh
```

`OUT` must not already exist. Each pair uses the identical physical rules and
input, no traffic. Native uses `/usr/local` v3.0.17 (`pkg-config` and runtime
`whoAmI`); archive SHA256 is the Appendix A value
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
920 installed C/C++ source/header files were byte-compared with the pristine
archive: all equal. Tool versions: Rust/Cargo 1.100.1, g++ 14.2.0. Inherited Cargo
configuration and flags are preserved. Only compiler, library and build metadata
was collected; no secrets/environment dump or upstream instrumentation.

Author paired archive: `162112b0-1c50-43c8-a3a7-628eeb9258e4`, SHA256
`3850d0e1e0dbb33e71ce5ab4ef69fe09a42989b3362ec2f90bed6ab5c6c08c76`.
It contains before/after complete rules/inputs/results and raw output, commands,
metadata and focused logs. Original discovery report:
`50aef012-1182-421d-9197-16c4ef56826a`; original archive:
`f7ada7ba-68b9-4eb5-8ff7-1ca5da72d1f9`.

Source repair `2d3cd7deb` / fixture checkpoint
`bab33b8af48918f940fc10cbf70dc2344aae3390`: focused unit 2/2 and fixture 2/2
passed (151 snapshot rows actually executed); name regression 2/2 passed.
Integrated public main `038bf67c7f7abb836c46f1b6e1bfa575ed08dac2` cleanly into
`63dd2864990c3f8f0840ed1804c9c996ce5d0a98`: request_fields 175/175 passed.
Clean uncached locked offline library build at that revision passed in a
`clean=true` container, after copying the existing public Cargo registry cache
(the first attempt correctly failed because json-event-parser was absent in
that clean image's offline index). No target directory was removed; the scratch
container skipped preheating/sccache. Log: `74a2e0fa-8eed-40ef-acbc-a8b6cf0e9bda`.
Workspace/Clippy/nightly fmt results are tracked separately in PR/job evidence.

## Limits and §6 scope

No new/upgraded dependencies: §6.2 version-age admission does not apply to a
changed package; transitive lockfile is unchanged. No unsafe code/contracts or
unsafe impls changed directly. Indirect operator scheduling can reach project
`detector::detect_sqli`, `detector::detect_xss`, `geo::GeoDatabase::lookup`,
its `open`/Drop lifecycle and its unsafe Send/Sync impls; the C detector/geo
bridges are included in the safety review scope. PCRE2 is used through its
unchanged third-party safe wrapper. Independent per-object §6.4 assessment is
required on the published full head; ordinary regressions are not safety proof.

Not claimed: specialized scalar/TX/count scheduling repair; selected collision
order; bare ARGS_GET phase-2 name labels; arbitrary transform input compatibility;
chains/negation/unions/target-update compatibility beyond existing regressions;
persistence, audit, performance, formal random counts, full official/CRS tests,
coverage thresholds, or final acceptance. T-2910/T-2915 owners confirmed their
edits are disjoint. No self-closure of any Gap is requested.

### Check outcome ledger

- **Build**, `63dd2864990c3f8f0840ed1804c9c996ce5d0a98`: clean uncached
  `CARGO_NET_OFFLINE=true cargo build -p modsec --lib --locked`, passed; artifact
  `74a2e0fa-8eed-40ef-acbc-a8b6cf0e9bda`.
- **Workspace tests**, same revision, inherited config:
  `CARGO_NET_OFFLINE=true cargo test --workspace --locked`, passed;
  job `job-0000000000005048`, output
  `e189ff30-553e-4018-908f-79ecced870e8`. Includes §2.1 and existing regressions.
- **Clippy**, same job/revision: failed only on the new unit fixture tuple's
  `type_complexity`; fixed with a local type alias, no lint suppression or
  production change. Rerun `CARGO_NET_OFFLINE=true cargo clippy --workspace
  --all-targets --locked -- -D warnings` passed; artifact
  `d9767d80-eb55-4636-8905-9fd946e725c1`. Targeted `--lib multimatch_` rerun 2/2.
  Earlier workspace/build results are reused for identical production code.
- **Formatting**, nightly `cargo +nightly fmt --all -- --check`, passed in that
  job; rerun after the local alias/comparator validation update also required.
- **Comparator**, Python unittest: known-answer and five fault paths passed;
  the final validator additionally requires exact ordered (transaction, phase,
  result, intervention) records, not just ten arbitrary stage lines.
- **Coverage**: no new llvm-cov measurement; no threshold claim. Full corpus,
  formal random and independent safety validation remain outside author checks.
