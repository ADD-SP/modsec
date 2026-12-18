# T2770-NAME-SOURCE-GROUP-001 — nonmatching spellings anchor name groups

- Category: semantic difference, T2371-family residual.
- Status: repair implemented; independent review/revalidation and merge pending.
  **Not closed.** Does not close T2371 or adjacent T2583 records.
- Discovery endpoint: `d5299ef1dba7061db57e39222aa986e0bbfc9c1e` (T2764).
- Reproduced baseline: `58df8578be9d04e5203055ee8bf0db462bc88a54`.
- Task: T-2770. Permanent regression: `ordinary_macro_setvars::name_source_grouping`.
- Independent discovery evidence: artifacts
  `5a16a379-25ea-40f9-8531-c7550e72e8f9` (report),
  `593e7b02-35a9-49af-99ad-c2d64f91971e` (inputs, public API clients, raw results).

## Minimal ordinary counterexample

Use `verification/name-source-grouping/rules-01.conf` with
`GET /grove?Nectarine=pear&nashi=fig&nectarine=quince`, empty body.
The rule's case-sensitive regex rejects `Nectarine`, then matches `nashi` and
`nectarine`. Native v3.0.17 still ranks the nectarine group first because of its
earlier nonmatching spelling. Its fruit message is `ARGS_NAMES:nashi=nashi`;
phase-3 readback is
`2|ARGS_NAMES:nashi|seed/ARGS_NAMES:nectarine/ARGS_NAMES:nashi`.
Baseline Rust retains `ARGS_NAMES:nectarine=nectarine` and readback
`2|ARGS_NAMES:nectarine|seed/ARGS_NAMES:nashi/ARGS_NAMES:nectarine`.

The original six-line rules and exact inputs, unmodified native output, and
class/phase/capture/control cases are preserved in
`verification/name-source-grouping/`. The 61-case permanent test checks all five
phase snapshots and a second empty transaction using each reused ruleset.

## Root cause and bounded correction

Grouping only successful name contexts loses source dictionary rank. Derive
stable group ranks from all source fields before filtering successful contexts,
then sort **indices**, not the physical occurrence vector. Apply the same view
to singular context and ordinary adjacent TX effects. This retains spelling,
occurrence identity, capture pairing, and plural metadata provenance.

Scope: ordinary bare ARGS_NAMES / ARGS_GET_NAMES / ARGS_POST_NAMES, and slash
ARGS_NAMES / ARGS_POST_NAMES. Preserve GET-name slash, literal-name, value-pattern
identity append (T2754), chains and multiMatch (T2748) semantics separately.
The helper falls back to prior behavior for other selector classes.

## Evidence and limitations

Fresh baseline reductions: 80 pairs, 60 equal / 20 different; boundary: 162
pairs, 141 equal / 21 different. After correction, the original 580-case matrix,
80 reductions and 162 boundary cases each have zero differences: 822 paired
fixture executions / 1,644 transactions per engine. Deterministic fixtures,
not unique random campaigns or full official-suite coverage. All native clients
use the installed unmodified v3.0.17 public API, no instrumentation or traffic.
Raw before/after outputs, commands, source and allowlisted environment are
archived with the task's final evidence. Independent conclusions remain pending.

Held, not passed/completed/compatible: full official/CRS suites, random campaigns,
audit sinks, persistent collections, unions/exclusions/target updates, JSON/XML/
upload sources, generalized byte/locale name behavior, value-pattern append,
chains and multiMatch. No blanket compatibility or Safety proof.
