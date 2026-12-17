# TEXT-FORM-PROJECTION-001: ordinary text argument macro projections

- Category: semantic discrepancy / missing retained-text admission.
- Status: repaired locally; independent review and current-main recheck pending.
- Discovered on: `38e263ebe1d25c0c4ece2cc1f01225ca5fb36467` (main checkout).
- Scope: in-memory, standards-compliant multipart text fields; single, several,
  empty value, repeated name, simple text/plain part headers, exact lengths and
  matching `garden` boundaries. Phases 1, 2 and 3; pass/log only.
- Native: unmodified ModSecurity v3.0.17 accepts 39 rules. Across four transactions,
  phase 1 has zero body argument counts; phases 2 and 3 retain names, values and
  occurrence counts. Bare argument macros select the first value; keyed value
  macros select the last matching value. Repeated names remain separate entries.
- Baseline Rust: rejects the same rules at line 7, unknown retained-text macro
  family `MULTIPART_NAME`; original raw error retained in the sibling directory.
- Root cause: retained-text admission omits this supported target family, while
  macro expansion has fragmented argument handling: bare multi-member value
  collections and selected argument-name collections lack general projection.
- Repair: admit MULTIPART_NAME text references and use the existing phase-aware,
  byte-preserving argument resolver for ordinary argument/name macro families.
  Bare references select first, keyed references last; dot/colon aliases normalize
  to the shared selector. Remove superseded argument expansion branches.
- Paired repaired result: 124 ordered messages agree exactly over four cases;
  native public phase calls return 1, no intervention; Rust returns Continue.
  Rule targets additionally confirm literal value/name matches in phases 2/3.
- Permanent grouped regressions:
  `request_body_contracts::ordinary_text_projection` (two tests), with explicit
  host argument/name readback, full native message comparison, deferred body
  attachment errors and fresh-transaction isolation. Host MULTIPART_NAME readback
  is not a supported Rust selector; it is checked via public rules, not a new API.
- Evidence and reproduction: `TEXT-FORM-PROJECTION-001/README.md` and sibling raw
  files, exact clients, generated fixtures, generator and checker.
- Limitations: author comparison, not independent validation; no official inputs,
  files/uploads, malformed bodies, instrumentation, hooks, external traffic,
  security testing, or complete multipart compatibility claim. No dependencies
  changed; no FFI/unsafe objects added, modified or indirectly affected: the changed
  paths only select ordinary argument slices using safe Rust. Existing unrelated
  native backends are not exercised by these `streq`/numeric rules.
