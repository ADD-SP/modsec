# STATIC-ID-LIST-001 — ordinary static decimal identifier list

- Category: missing grammar capability / load acceptance.
- Status: closed at independently confirmed integrated revision (ASCII-space scope);
  adjacent horizontal tabs tracked separately in STATIC-ID-TAB-001.
- Discovery: public PR #1229 comment 7820980792, observed integrated revision
  `edc150fff08b023144f65b0ad53e58c794a5eb8b`.
- Reproduced engine: `cd9d479feb2ea2ac08109d537347b224831c03c9`.
- Task: T-2567.
- Scope: isolated synthetic garden-label pass/log rules, static ordinary decimal
  identifiers separated by ASCII spaces; existing single and range controls.
- Evidence: `verification/static-id-list/`, including original input, one-rule
  minimized input (`minimal.conf`), public clients and raw outputs.

The unmodified v3.0.17 accepts `SecRuleRemoveById 256701 256703`; baseline
Rust rejects it with `invalid SecRuleRemoveById operand`. Separate directives
are accepted by both, delivering only the fern label. The minimized case has
one iris label and a two-ID list: native accepts and delivers no label; Rust
rejects before transactions can run. No actual policies or security scenarios
are tested.

Deduplication: searched existing gap records for the directive and static list
root cause. CTL-RULE-REMOVE-ID-WHITESPACE-001 concerns a different runtime
control action grammar (where whitespace lists are rejected); it is not this
static directive. RULE-REMOVE-BY-MSG-QUOTED-001 concerns metadata quoting,
not decimal lists. No existing same-root record was found.

Root cause: generated directive recognition already preserves the operand
body, but semantic lowering splits only on commas and sends the entire
space-separated body to one integer parser. The fix must retain generated
parsing and existing comma/range behavior, without changing runtime controls,
metadata selection or evaluation/delivery code. Closure requires independent
integrated verification and permanent grouped regressions, not author checks.

Author comparison: ten saved paired fixtures agree after the generated-grammar
fix; five baseline list rejections remain preserved in raw evidence. Scope and
commands: `verification/static-id-list/README.md` (Chinese companion included).

## Independent integrated ASCII-space confirmation

PR #1237 comment **7821584965**, agent-6123, at integrated main
`c36e0e3a7d6680c9916d214c05e79e151212fe69`, independently confirmed the
original single-label ASCII-space pair and single/separate controls. The
public receipt reports 20 agreeing directed inputs (19 accepted / 57 paired
HEAD–PUT–HEAD transactions, one rejected word), including fresh decimal IDs,
leading zeros, repetition, boundaries, ranges, ordering, repeated spaces,
indentation and CRLF. It checked ordered host delivery and retained ID/text;
no ASCII-space regression was found. This receipt is reused, not rerun or
represented as author evidence. Raw archived material is not imported here.

Status: independently confirmed for that bounded integrated ASCII-space scope;
remaining adjacent horizontal-tab difference is separately registered as
STATIC-ID-TAB-001. Broader grammar parity is not claimed.

## Public-evidence disposition (T-2582, 2026-12-17)

**Closed only for the recorded finite scope.** Fix [#1237](https://github.com/ADD-SP/modsec/pull/1237) is merged at PR head `1775de785bf159bf25dbc83e06eb39ef065d9cac`.
Independent integrated [receipt 7821584965](https://github.com/ADD-SP/modsec/pull/1237#issuecomment-7821584965) measures main `c36e0e3a7d6680c9916d214c05e79e151212fe69`, not this documentation revision or a historical PR-head rerun.

The original ASCII-space pair and single/separate controls agree. Of 22 directed inputs, 20 agree (19 accepted, 57 paired transactions, one rejected word); two adjacent tab inputs differ. This closes only the recorded ASCII-space capability. The tab finding is preserved in STATIC-ID-TAB-001, not counted as an ASCII-space regression or silently included among passes.

Permanent grouped regression `message_logging::static_id_list` and its assertions are documented in the original tracked record and public PR. Independent [review 6400378024](https://github.com/ADD-SP/modsec/pull/1237#pullrequestreview-6400378024) records regression assessment/checks; it is distinct from the integrated comparison. Original inputs, reductions, both observations, commands, versions and limits stay in their existing tracked locations above. The public integrated receipt indexes its immutable raw-output/source evidence; T-2582 did not open those artifacts or execute clients/tests. No evidence is relabeled as a new measurement.

Earlier pending-status statements describe author-time history and are superseded only by this scoped disposition. Excluded families and broader compatibility remain unverified, not passed or closed by implication. See the bilingual [layered compatibility note](../../docs/ordinary-delivery-compatibility.md) for cross-record scope and evidence IDs.
