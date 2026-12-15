# String operators on collection counts

Existing request-header count selectors and keyed `&TX:name` counts accept supported ordinary string operators over the decimal byte representation, including `@streq`, `@contains`, `@beginsWith`, `@endsWith`, `@containsWord`, `@strmatch`, `@within`, and `@rx`. They use the ordinary operator, transformation, and macro-expansion pipeline; the operators test bytes, not the cardinality as an integer. Numeric operators retain their existing path and semantics. Other selector families and unsupported string operators remain unsupported. For example, a count of two is the byte string `2`, not `02`.

Permanent public-API regressions are in `cargo test -p modsec --test request_count --locked`. Native v3.0.17 evidence, measured cases and limits are recorded under `verification/evidence/count-string/` and `verification/evidence/count-rx/`; the regex study uses tiny digit-literal expressions and does not claim general regex compatibility.
