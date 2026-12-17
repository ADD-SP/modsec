# T-2062: ordinary label observation projection

- Category: verification-tool evidence/projection gap
- Status: locally addressed; no independent verification claimed
- Scope: supplied-data in-memory ordinary fixed fruit-label KAT records only
- Discovery: public observation at #1004 / T2038 (#7791027891), commit `9a5ce761285a5c3aaa784096008d2a3de7e8cc4e`
- Evidence: `verification/reference-regression/ordinary-labels/test_named_pair.py`

The typed ordinary `ClientObservation` retains measured message text, log-data text, and ordered tags, but `stage_record` previously omitted these fields. It now projects them only for the observed POST KAT; the sibling GET stage retains its prior scope. Ordinary report projection compares message, logdata and tags while preserving empty strings and repeated tag order. Source fields remain observations, not expected declarations. Existing explicit binding is required; absent engine phase or pairing semantics stay unavailable. Synthetic tests cover equal, changed, empty, repeated, and sibling isolation cases. This is not engine, suite, or stage compatibility credit.
