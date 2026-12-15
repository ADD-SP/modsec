# String equality on request-header counts

`@streq` compares the decimal byte representation of the selected request-header count. It does not change the established numeric behavior of `@eq`, `@gt`, or other numeric operators. Rule transformations run on the count representation before matching, just as they do on other rule inputs; for example, `t:length` maps the count `2` to `1`. Operand macro expansion remains available.

This support is limited to existing request-header count selectors (`&REQUEST_HEADERS`, keyed forms, and `&REQUEST_HEADERS_NAMES`). It does not add target families or alter TX count behavior. Unsupported count/operator combinations continue to fail rule loading clearly.

The fixtures, generator, commands, environment, raw transaction output and checker under `verification/evidence/count-measure/` record a local comparison with unmodified ModSecurity v3.0.17. The synthetic cases exercise ordinary fruit-labelled headers, zero/one/two values, selector behavior, later rules, retention, and repeated transactions. See `verification/gaps/GAP-REQUEST-COUNT-STREQ.md` for the recorded compatibility scope and limitations.
