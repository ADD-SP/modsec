# TX count capture compatibility (T-2851)

## Scope and design

This bounded repair fixes the already-accepted named `&TX:key` ordinary regex
capture path. It does not change count-target updates or count operator admission.
`RuleCondition::TxCount` previously called only `Regex::is_match`, discarding
capture ranges and ignoring runtime regex operand expansion. It now uses existing
`match_regex_operand`, keeps the owned transformed decimal count as capture
subject, and publishes successful groups before negation, metadata and actions.
Native publishes captures even when regex negation rejects the rule or a later
chain gate fails. An unmatched optional group retains its previous value.

The original Gap remains **OPEN / partially repaired, independent verification
pending**. TX-count `multiMatch` remains explicitly rejected by the existing
compile guard. Native accepts it and publishes distinct successful-round
metadata/actions. Five saved round fixtures remain actual differences, not
passing regressions. A speculative evaluator was discarded instead of silently
admitting rules without fully designing their scheduling. Chains' single-count
capture publication is covered; arbitrary chain effects, audit/storage,
disruptive actions, timing, concurrency and other host APIs are not certified.

## Inputs, provenance and observations

- Fixed baseline: `ebf56700fc911c6e59ed9756e267a952526f665f`.
- Capture implementation: `f13165546cef25aa06f75a3b0b19e4fc0db2f35b`.
  Later test/docs-only changes retain this engine source.
- `inputs/original.conf` is byte-identical to PR #1373's original
  `verification/regex-count-admission/exploratory/tx-capture.conf`.
  Native reports `0|0|0`; baseline Rust reports `0||`.
- `before/` retains paired results on the fixed baseline. `after/` retains paired
  results on the capture repair. No original failing record was removed.
- `generate.py` regenerates 17 ordinary synthetic variants only (not original,
  chain/empty-range/error fixtures). IDs, member spelling and values vary.
- `provenance.txt` records allowlisted environment metadata, compiler versions,
  pkg-config and the official archive hash. Native stderr records runtime
  `ModSecurity v3.0.17 (Linux)`. The installed pristine Appendix A implementation
  and its public API are used without source edits, instrumentation, external
  traffic, credentials or hooks. Rust uses only public APIs.
- Author scoped comparison: **19 file pairs, 51 transactions, 2 rejection
  pairs; zero scoped differences**. Missing/present-empty values, case/key/value
  variants, seeded and absent captures, transformed/empty capture subjects,
  dynamic operands, successful/failed/negated regexes, optional groups,
  failed-chain capture publication and phase-two readback are covered.
- Separate complete replay remains **FAILED: five TX count multiMatch load
  differences** (native accepted, Rust rejected). These precede this repair.

The actual task clients emit `LOAD`, `TX`, `CALL`, phase returns, `KEEP`,
`META`, `TXREAD`, `IDENTITY`, and native-only `INTERVENTION` / `REASON`.
They emit **no `COUNT` rows**. The task-local comparator accounts for every row
and fails on unknown fields (including future `COUNT` rows). It compares ordered
callback, retained-message, metadata and readback streams **per transaction**;
metadata interleaving differs between clients and is normalized into its own
ordered stream. Each phase must succeed, each native intervention query must be
empty, and each local ownership check must pass. Rust Continue outcomes are
checked; this is not a comparison of all intervention host APIs. Native-only
`REASON` diagnostic wording/reference rows are retained but explicitly excluded;
their semantic contents are not certified here. Observer association is checked
locally against Rust transaction tokens; native checks record ownership.

Rejected inputs are paired by specific reason: malformed regex vs incomplete
setvar assignment, with no transaction execution. Rust regressions additionally
assert `LoadErrorKind::Syntax`, source line 1 and the operand-specific diagnostic,
then repair only that operand and require successful load/execution. Native's
empty-assignment EOF location (line 2) and Rust's source line 1 are internal
location differences, not asserted equal. No random-count, independent-verification,
complete-compatibility or all-host-behavior claim is made.

Comparator regression command:
`python3 -m unittest discover -s verification/tx-count-capture -p test_compare.py`.
Five tests use saved **actual client output**, mutate/remove each emitted shared
field, reject phase/intervention/association changes and unknown rows, and check
both corresponding rejection classes and cross-class/unrelated rejection failure.
This supersedes the original shared-prefix comparator evidence for this task.

## Reproduction

From the repository root, with Appendix A installed:

```sh
OUT=/tmp/t2851-paired bash verification/tx-count-capture/reproduce.sh
python3 verification/tx-count-capture/compare.py /tmp/t2851-paired
# Deliberately fails while the five outstanding load differences remain:
python3 verification/tx-count-capture/compare.py /tmp/t2851-paired --include-outstanding
cargo test -p modsec --test request_count --locked --offline tx_capture::
```

`SOURCE_ROOT` selects the fixed Rust checkout and `WORK` selects a private client
build directory. For baseline evidence, an unmodified `git archive` of the fixed
baseline was restored to `/tmp/t2851-baseline`, then the same script ran with
`SOURCE_ROOT=/tmp/t2851-baseline WORK=/tmp/t2851-baseline-probe` and `OUT=.../before`.
Native URIs are `/`, `/garden?petal=Rose`, `/` in separate transactions sharing
one ruleset. Inputs are identical on both sides. Comparison uses a task-local fail-closed comparator (the shared admission
comparator is unchanged), with explicit scoped/outstanding separation. It is a
bounded author check, not an approved formal-random tool.

## Separate check ledger

Inherited Cargo settings; locked/offline dependencies, no RUSTFLAGS overrides,
no `cargo clean`, original warm target retained. Tests live in the existing
`request_count` binary and individual test names remain selectable.

| Check | Revision/configuration and command | Result |
|---|---|---|
| Clean affected build | `f13165546cef25aa06f75a3b0b19e4fc0db2f35b`, isolated `clean=true`, no preheat/shared sccache; `cargo build -p modsec --locked --offline --config /tmp/t2851-vendor-config.toml` | PASS; artifact `75744a8c-7170-4bc7-914b-4010700f5bf2` |
| Targeted normal/boundary/error regressions | same engine source, final grouped tests; `cargo test -p modsec --test request_count --locked --offline tx_capture::` | 4 PASS, 189 filtered |
| Paired author replay | same engine source, script and scoped comparator above | PASS, 19 pairs/51 transactions/2 rejections; full replay intentionally FAILED for five outstanding inputs |
| Full affected suite / library / workspace / §2.1 / fmt / Clippy | final checkpoint job, separately logged commands and outcomes | Pending |

The clean container initially lacked an offline registry entry, so the first
build did not execute. `cargo vendor --locked --offline` supplied unchanged
locked dependencies from the development image; the successful retry used its
source-replacement config, not modified flags/dependencies. This is a real
uncached affected-code build, not reuse of the default warm target.

## Unsafe / FFI impact inventory

Changed production object: safe `modsec::evaluate::request_headers`, TX-count
regex dispatch only. New reachable calls use existing safe
`modsec::evaluate::match_regex_operand`, `modsec::regex::Regex` capture methods,
and `modsec::state::TransactionState::set_bytes`. Captures/subjects are owned;
no raw pointer, lifetime extension, destructor or Send/Sync change. No project
unsafe block/function/impl is introduced or modified. The unchanged third-party
PCRE2 dependency ultimately uses FFI; that indirect backend is flagged for the
independent Safety impact assessment. Existing project geo/detector FFI branches
and contracts are unchanged; no new call to them is added. This inventory is not
an independent Safety conclusion and does not waive §6.4.
