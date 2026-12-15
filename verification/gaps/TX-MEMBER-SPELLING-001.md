# TX member spelling selection (TX-MEMBER-SPELLING-001)

- Category: semantic difference / regression follow-up
- Status: implemented; independent mainline confirmation and closure pending
- Scope: ordinary simple SecRule TX member targets using dotted or colon spelling
- Discovery revision: `28b95ff6f9c415afb7c1d4b7fae9c8526ae93746`
- Historical reports: PR #555 comment 7743240926 (`TX.bad--label`); PR #532 comment 7741770165 (`TX.matched`)

## Evidence and limits

The historical artifact IDs were inaccessible. Accordingly the attached native fixtures are reconstructed reduced cases, not exact reproductions. The fixed-main observation reported for #555 is retained as provenance, not represented as an independent run here. For #532, the report describes a Rust load rejection but makes no claim about native semantics.

The participating author team measured the unchanged installed ModSecurity v3.0.17 public API. Archive provenance, source checksum, environment, full C++ client, inputs, raw outputs and reproduction instructions are retained in this directory. No production traffic or instrumentation was used. The matrix contains 64 independently loaded configurations (two assignment modes, four member spellings, dotted/colon target notation and four selector controls), each run on two fresh transactions (128 total).

All 64 configurations loaded. For fruit, bad--label, matched and camelCase, literal and macro-generated assignments, and both target spellings, exact and uppercase selectors matched and the later observer rule reported `fruit=[apple]`; absent-member and wrong-value controls did not match while the observer still reported `fruit=[apple]`. Both transactions produced the same observations. Full results are indexed in `summary.tsv` and `raw/`; rerun with instructions in `README.md`.

This is author-side reference evidence, not independent confirmation, Rust parity proof, nor closure. It does not establish behavior for other variable collections, complex selectors, malformed names, host getters, unsupported syntax, or assignment/removal semantics. Independent verification on main remains required.

## Implementation and regression

The Rust change normalizes dotted TX targets to the same simple member representation as colon targets, case-insensitively. The seeded regression checks both spellings, case variants, absent values, resulting rule selection, and strict host getter rejection. Assignment parsing and dynamic assignment behavior remain unchanged. See PR #563 and the seed/fixture in the corresponding unit test.
