# Ordinary implicit-phase transformation rules

The loader accepts supported `t:` actions without requiring an explicit phase,
disruptive action, or `SecDefaultAction`. This includes `t:none`, which resets
the transformation plan but is still an explicit action. Existing phase-1
scheduling, logging, transformation ordering and validation are unchanged.

```apache
secruleengine On
sEcRuLe REQUEST_HEADERS:X-Fruit "@contains mango" "id:247401,t:lowercase,msg:'fruit-mango'"
```

A matching local `X-Fruit: MANGO` request continues and produces the ordinary
message. `t:lowercase,t:none` instead compares the unmodified value. Rule
keyword case recognition already worked before this change.

## Evidence and limitations

Only record 0 of the digest-verified v3.0.17 `regression/misc.json` was selected;
it was inspected as inert load-only data before invoking public loaders. No
other record, official driver, UNIT or CRS case was used. The original contains
only engine enable, string containment, transforms and message metadata. It is
never executed. Installed unmodified v3.0.17 accepts both original rules; Rust
previously rejected the first one. The reduced first rule now loads. The full
original still fails explicitly on its whole-TX target: **not full compatibility**.
Metadata-only rules without defaults retain their existing rejection. These
limits remain open in `verification/gaps/T-2474-*.json`.

Run `bash verification/ordinary-directive/reproduce.sh` locally. The evidence
directory retains original input, minimal counterexample, fresh synthetic fruit
pass/log fixtures, raw public-API outputs, probes, extraction verification,
commands and environment. Synthetic fixtures alone execute, in fresh local
transactions; no external traffic, configured files, operational directives,
detection or policy cases are exercised. Native random IDs are retained raw;
comparison uses rule ID/message, match presence and no-intervention outcome,
not ID text. Coverage is limited to these loading and request-header behaviors;
it is not a complete §5.3 equivalence claim.

## Design and safety scope

The generated Logos/PEG syntax and compiler already normalize directive case;
no parser replacement is needed. The compiler now counts explicit `t:` actions
at the same general admission boundary as compiled actions, even if reset
leaves an empty plan. This is not input/ID/fixture-specific. Unknown transforms,
invalid IDs, invalid phases and unknown actions still return errors. Existing
assertions are preserved, including the metadata-only limitation.

No dependency, public API, FFI or unsafe code changes. Direct change: the safe
conditional-rule admission guard. Indirect evaluators receive the same plans,
phase and states already reachable by adding explicit `phase:1`; no unsafe
contract, ownership, generic bound, concurrency invariant or FFI argument is
changed. Built-in transformation preparation/execution is safe Rust. Existing
project-owned detector/header-bridge unsafe objects are neither modified nor
semantically affected; no §6.4 object identified. This assessment is not a
Safety finding or proof. Independent review/integrated verification remains
required. Check results are recorded separately on the task/PR.
