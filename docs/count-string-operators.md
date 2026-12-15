# String operators on collection counts

Existing request-header count selectors and keyed `&TX:name` counts accept the supported ordinary string operators, including `@rx`, over the decimal byte representation. They use the ordinary operator, transformation, and macro-expansion pipeline; the operators test bytes, not the cardinality as an integer. Numeric operators retain their existing path and semantics. Other selector families and unsupported string operators remain unsupported. For example, a count of two is the byte string `2`, not `02`.

Permanent public-API regressions are in `cargo test -p modsec --test request_count --locked`. Native v3.0.17 evidence, measured cases and limits for decimal-count `@rx` are in `verification/evidence/count-rx/`. The measured native study uses only tiny digit-literal expressions; it is not a general regex compatibility claim.
