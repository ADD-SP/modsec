# ARGS-GET-BARE-CAPTURE-001 — final ordinary bare query capture

- Category: semantic difference; Phase 1.
- Status: candidate repair; independent integrated confirmation pending. Not closed.
- Root record: public #1256, comment 7824067638; T-2608
  `T2608-bare-query-capture.md`. This is a continuation, not a new discovery.
- Discovery evidence: public T-2608 SHA `359c35df8d28426d08ee705cb162be096b91f48d`;
  independently reproduced on assigned fork `7f5be465f5374f8285b21f6b00ab9a6496327863`.
- Scope: standalone positive phase-1 bare ARGS_GET regex capture without target
  additions. No label-identity, pattern/keyed selector, chain or multiMatch fix.
- Expected: TX capture variables reflect each successful physical candidate at
  its TX action boundary and the last successful grouped candidate afterwards.
- Actual before: first capture persists although final current value advances.
  Original `Dill=pear&Basil=lime&Dill=plum` ends with capture `pear` instead of
  native `lime`; reverse order ends `lime` instead of native `pear`.
- Root cause: the successful regex snapshot guard excluded ordinary bare query
  traversal after its first success; per-candidate capture replay was also not
  enabled for bare queries.
- Repair: retain each successful range/subject pair, opt only the scoped bare
  route into existing capture publication. No collection or action reordering.
- Permanent reproduction, raw outputs, rules, versions, commands and limits:
  `verification/bare-query-capture/`; regression module
  `crates/modsec/tests/ordinary_macro_setvars/bare_query_capture.rs`.
- Coverage: original/reverse examples plus grouped/interleaved repeats, equal
  repeats, empty/unrelated/no-hit, no TX actions, per-candidate TX RHS, intervening
  scalar capture overwrite/preservation, lowercase subjects and keyed/string controls.
- Related independent work: T-2608 label qualification; its retained explicit
  old-capture assertions require capture-only integration updates after merging.
  This task has no dependency on its identity implementation; the original
  reproduction strips only the known family qualifier from both observations.
- Validation: scoped candidate tests passed locally; final exact-head separate
  check receipts and independent review/verification are tracked on the task PR.
- §6.4: no direct objects changed; TX bytes may indirectly reach existing regex
  and detector safe wrappers. Driver notified; ordinary tests are not Safety.

- Integration: #1256 merged at `d9c6988db9c769a05d195d6e0bdb1a4b5bc26b26`.
  Merged via Swarm merge_base; two released identity regression capture
  expectations now match native final values (`lime`, `pear`). All independent
  identity, order, value, TX and message assertions are preserved. Historical
  observations and comparators remain unchanged. No new production edits.
