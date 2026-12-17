# T-2182 request path host readback

- Category: host API capability; status: implemented, regression covered.
- Scope: exact unkeyed `REQUEST_LINE`, `REQUEST_FILENAME`, `REQUEST_BASENAME` selectors.
- Baseline (83a1ca954146af2d029c67b549fda1a44b47e565): `RequestVariables::resolve` already projected these for rule use, while `Transaction::readback` selector gate rejected them. No native parity assertion is made.
- Result: readback delegates to the existing resolver; keyed forms remain errors. See `crates/modsec/tests/request_fields.rs::request_line_and_path_readback_matches_rule_resolver_without_running_phase`.
- Local input: synthetic `GET /fruit?x=%2F` with supplied protocol; explicit line, root, trailing separator and encoded byte cases.
- Verification: targeted test suite recorded in PR; no native source or live traffic used.
