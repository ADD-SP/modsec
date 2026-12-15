# RULE-REV-SETVAR-001: current rule revision in ordinary setvar

**Status:** original RULE:rev scope fixed; RULE:id colon alias implemented in ordinary rule-context setvar RHS; independent review and verification pending.
**Category:** semantic difference. **Scope:** ordinary matching `SecRule` setvar RHS only.

## Native observations and Rust regression evidence

The unmodified v3.0.17 C++ public-API probe and output are preserved in
`T737-rule-rev-probe.cc`, `T737-rule-rev-native-summary.txt`, and
`T737-rule-rev-native-raw.txt`. The probe exercises logged synthetic fruit
rules, multiple ordered GET/POST/GET transactions, absent, literal `7`,
zero-padded `007` and `Pear` revisions, existing `RULE:id`, previous-value,
non-match and transaction-reset controls. It performs no external requests.
The official result expands exact `%{RULE:rev}` to the current rule's literal
bytes (`7`, `007`, `Pear`), or empty bytes if absent. `RULE.rev` also expands to the current rule revision; lowercase `rule.rev` does too. `RULE:REV` and `RULE.REV` expand empty. Thus aliases are not uniformly normalized; the observed accepted spellings are exact and case-sensitive. Earlier rule revision values do not leak into a later rule.

The paired public Rust reproduction and raw baseline/fixed outputs are retained as `T737-rule-rev-rust-repro.md` and `T737-rule-rev-rust-{baseline,fixed}-raw.txt`. The baseline run predates this patch; it shows all revision spellings empty, including `RULE.rev`. The fixed run is regenerated after this correction. Paired output exposes the spelling-specific alias difference and the test protects it. Native and Rust fixture omit/differ on RULE:id handling because baseline Rust rejects that macro; the native probe retains the control. Evidence remains scoped to public message/logdata observations and synthetic transactions.

### Macro-looking revision bytes (review follow-up)

To distinguish literal revision bytes from a second expansion, the native
public-API probe `T737-revision-macro-literal-probe.cc` uses the same synthetic
rule text as the Rust `macro-looking-revision` case in
`T737-revision-macro-literal-rust-raw.txt`. Revision is the ordinary label
`%{TX.fruit}` while `TX.fruit` is set to `apple`; a later ordinary setvar reads
`%{RULE:rev}` and logged TX data exposes it. Public v3.0.17 retains literal
`%{TX.fruit}` in `TX.revision` and logdata; it does not recursively expand that
inserted text to `apple`. The fixed Rust public reproduction produces the same
observable literal bytes. The permanent test
`ordinary_setvar_keeps_macro_looking_revision_bytes_literal` checks this
discriminating behavior. Reproduce native with
`g++ -std=c++17 verification/gaps/T737-revision-macro-literal-probe.cc -o /tmp/t737-rev-macro-native $(pkg-config --cflags --libs modsecurity) && /tmp/t737-rev-macro-native`;
reproduce Rust with `cargo run -p modsec --example t737_paired --locked`.

Root cause: setvar RHS expansion received transaction and match
context, but not the current rule's revision metadata. The fix passes revision
as call-scoped context only from matching rule evaluation and expands only the
documented exact selector in that RHS; known near-spellings map to empty in
this context. Each original RHS macro is resolved once, so inserted revision
bytes are never rescanned. No persistent/global state, operator, message, tag, logdata,
SecAction, revision parsing or loading semantics are changed.

## Regression and limits

`crates/modsec/tests/rule_messages.rs::ordinary_setvar_reads_only_its_own_rule_revision`
checks literal and zero-padded current revisions, absent revision, recognized selector spellings, rejected case variants, alternate separator and rendered values. It executes
GET / POST / GET as three independent transactions, checking no-match and that
the second GET reproduces the first GET's values without leaked state. Existing
`RULE:id` tests remain intact. This is
focused implementation regression evidence, not a claim of paired verification
or complete compatibility; independent review/replay and broader compatibility
testing remain due.

Reproduce Rust checks with `cargo test -p modsec --test rule_messages --locked`
and `cargo test --workspace --locked`.


### Current rule ID colon spelling follow-up

The additional public report (#431 comment 7730636769) identifies a separate selector gap: `%{RULE:id}` in an ordinary matching rule's TX setvar RHS. The implementation now supplies that rule's ID alongside revision as call-scoped context, and resolves that exact case-sensitive selector only in this path. Case variants and contexts without a current rule still resolve empty; inserted metadata bytes are not recursively expanded. No macro interpreter, parser, or persistent state was added.

Permanent regression: `crates/modsec/tests/rule_messages.rs::ordinary_setvar_reads_current_rule_id_colon_alias_without_recursion` uses actual `GET /fruit` and `POST /other` requests. After evaluation it reads the public `Transaction::tx_get` values independently (`value=41991`, `combo=ID41991REV007`), in addition to the later reader's separately observable deny on the ID. Thus the combined setvar expansion is checked directly rather than inferred from a later rule that an earlier deny prevents from running. The miss and fresh-transaction reuse are also asserted.

§5.5 source report: the original issue is comment 7730636769, where identical rules containing a current-rule `RULE:id` assignment were accepted by native v3.0.17 but Rust failed loading with `State(InvalidMacro("RULE:id"))`; comment 7730851250 corrects the HTTP method error in that earlier native harness and records the corrected identical-rules run. These are historical observations, not a new native rerun in this repair. The original case is now permanently represented by public Rust test assertions, while the preserved paired baseline/fixed artifacts remain the prior evidence. No claim is made here of a fresh paired native comparison.
