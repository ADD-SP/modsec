# INCLUDE-CWD-PMFILE-001

- Category: semantic difference; status: fixed locally, paired fixture matrix incomplete.
- Scope: relative `@pmFromFile` / `@pmf` operand resolution for local rule sources.
- Discovery: T-3407, initial replay SHA `ace7ae98e83b42596bb0308f06da13f75893b047`.
- Evidence: official `config-include.json` case 1 has `Include test-cases/data/config_example2.txt`; from `/opt/modsecurity-3.0.17/test` the included rule text is accepted by native v3.0.17. Prior Rust replay rejected it because it resolved under the JSON fixture directory.
- Root cause/fix: relative phrase-resource resolution now uses an existing process-CWD-relative path before falling back to the rule source directory; absolute paths remain unchanged. No fixture/path special cases.
- Regression: `official_include_case_one_public_api_observation` in `crates/modsec/tests/reg_original_include.rs`.
- §5.5 disposition: retain raw replay artifact `81c81b5a-7523-4670-871d-8d7d292149f7`; cases 2-8 and pmFromFile case 1 paired matrix remain unverified. Do not close until completed and independently confirmed.
