# Negated pattern-selected TX predicates

For an ordinary pattern-selected TX string comparison with `!@streq`, negation is evaluated per available selected candidate. The rule succeeds when at least one selected candidate differs from the operand; an empty selection remains unsuccessful. Successful rules retain a qualifying nonmatching candidate as message context, and candidate-dependent actions/macros use the nonmatching candidates rather than candidates that equal the positive operand.

The current engine keeps its existing candidate iteration/storage order; this change does not redefine ordering or broaden other selector families. In the paired ordinary-label fixtures, insertion-order reversals expose a separate retained-context gap, and positive multi-match metadata has its own open gap. See `verification/gaps/TX-SELECTED-MIXED-CANDIDATE-EVENTS-001.md` and `verification/gaps/TX-SELECTED-NEGATED-MATCH-METADATA-001.md` for the measured scope, raw evidence and limits.

Permanent tests are in `crates/modsec/tests/labels/tx_regex_numeric.rs`, within the existing `label_semantics` integration binary; they cover both request-header and request-body phases.
