# Mixed numeric metadata projection

T-2531 / T2525-002. Assigned baseline:
`901da338e7d8ace8532e1ffa60626dd44b8ca4f6` (main #1215).

## Design and results

Both compiler lowering paths incorrectly guarded the first bare numeric update
with the *other* metadata field's presence. Native accuracy/maturity actions
update their own fields (`src/actions/accuracy.cc`, `maturity.cc`); the scanner's
bare `FREE_TEXT_QUOTE` token consumes the remaining apostrophe-free source.
Accordingly the first bare field updates its own value, including a preceding
quoted value of the same name, without resetting the other field. Later bare
entries remain operand text. Generated recognition, admission and physical-source
handling are unchanged. This is not an ID, fruit text or fixture special case.

The six original cases 072–074 and 087–089 all reproduce before correction:
native logs 7/3, Rust 7/0 or 0/3. All six agree after correction. Exact original
inputs and raw outputs are committed under `evidence/`. They are already minimal
with respect to the numeric pair; the following bare-label declaration establishes
retained-rule behavior and line-ending variants. The permanent shared
`message_logging::numeric_following_message` module covers both field orders,
same-field replacement, signed/maximum values, invalid values, swallowed suffixes,
retained message/logdata/tag/rev/ver/severity and HEAD/GET/HEAD transaction isolation.
The older mixed-pair assertion is corrected from 7/0 to measured 7/8; its other
assertions are preserved, not removed. Existing admission and bare/quoted numeric
regressions remain in their original test entry points.

The complete deterministic matrix has **334** configurations: the previous 142
unchanged inputs and 192 ordinary controls (both lowering paths, 16 numeric
spellings, three suffixes and LF/CRLF). Baseline: **226 agree, 108 differ**.
After correction: **288 agree, 46 differ**. Native accepts 197 in both runs.
All conditional-rule configurations agree, including all 89 repaired admission
cases from #1215. All 62 projection differences are repaired. The remaining
46 differences are existing **SecAction source-framing** behavior: Rust applies
consumed suffix `nolog`/`msg:peach`, or admits bare maturity followed by quoted
accuracy where native rejects. They are preserved in **T2531-001**, not claimed
fixed, and do not count as successful projection comparisons. SecAction standalone
terminal mixed-field projection agrees in both orders. No scope was dropped
from the evidence to hide these residual controls.

## Reproduce and evidence

```sh
bash verification/mixed-numeric-projection/reproduce.sh /tmp/t2531
python3 verification/mixed-numeric-projection/summarize.py /tmp/t2531
```

The script uses real public `RulesSet::load` / native transactions and Rust
`Engine::load` / transactions. Only offline synthetic fruit-label pass/log rules;
no official/CRS inputs, random suite, external traffic, instrumentation or altered
reference source. Each accepted configuration reuses a ruleset with three fresh
transactions. Native raw logs preserve all fields; Rust raw logs include full
retained `RuleMessage` debug output. Normalization compares load result/retained
rule count, ordered transaction/method/ID/message/logdata/numeric fields and,
when full Rust records are available, tags/revision/version/severity. Missing
Rust optional text/severity maps to native empty text/zero for log comparison.
No diagnostic wording, timestamps, generated IDs or native source context is
compared; raw output remains untouched. Full retained metadata is additionally
asserted in permanent tests. Native header completion is observed in raw output;
Rust asserts `Continue`; no interventions are configured.

Raw matrix archive and initial check logs:
`6ef4e4c2-14c8-4223-8508-8b59f0bd2be8`
(`T2531-baseline-fixed-raw-and-checks.tar.gz`, SHA-256
`e96484a43a65920194c24d2b35ac5c5fdce1cb9a48179598e51eb8d69975254d`).
It includes all inputs, both raw observations, normalized records, environment,
commands' logs and native linkage. Fixed observations bind
`eeba9bf825752a9c20dd5d44ee66cd808d08a670`; subsequent changes only document
and retain evidence or improve the summarizer's metadata comparisons.

Reference: runtime and pkg-config 3.0.17, unchanged `/usr/local` library and
`/opt/modsecurity-3.0.17` released source. Tarball SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Rust/cargo 1.100.1; Debian C++ 14.2.0. Inherited Cargo target settings retain
`-D warnings`; no RUSTFLAGS override, dependency or lockfile change.

## Checks and limits

Initial source-equivalent checked revision `eeba9bf825752a9c20dd5d44ee66cd808d08a670`:

- `cargo test -p modsec --locked --lib --test message_logging --test default_action_groups --test rule_origin`: 303 + 214 + 56 + 138 pass; two pre-existing ignored defaults tests. Child-process lib checks also pass.
- `cargo test -p modsec --locked --test phase1`: 109 pass, including §2.1.
- `cargo clippy --locked -p modsec --all-targets -- -D warnings`: pass.
- Nightly formatting and clean exact-head locked build are reported separately in PR receipts.

No new API, dependency, FFI, unsafe code or unsafe contract changes. Direct and
indirect project-written §6.4 affected-object inventory: **none**. Numeric scalar
assignment cannot alter detector/header bridge ownership, lengths, lifetimes,
indices, thread traits or invariants. This is an impact inventory, not Safety
clearance for unrelated objects.

Bounded ordinary compatibility evidence, not full metadata/scanner parity,
SecAction/default physical-source framing, Include/composed provenance,
escaped quote completeness, official suite completion or full engine correctness.
T2525-002 remains pending independent integrated verification before closure.
