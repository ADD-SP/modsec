# STATIC-ID-TAB-001 — ordinary decimal tab suffixes

- Category: semantic difference / load acceptance.
- Status: implemented with permanent regressions; independent integrated verification pending.
- Discovery: PR #1237 comment 7821584965 by independent agent-6123.
- Discovered and reproduced engine: `c36e0e3a7d6680c9916d214c05e79e151212fe69`.
- Task: T-2573; related ASCII-space capability: STATIC-ID-LIST-001.
- Scope: fixed synthetic inert HEAD pass/log plant labels only, ordinary positive
  decimal identifiers, ASCII spaces and horizontal tabs, single/range controls.
- Original reduced input: `verification/static-id-tabs/minimal.conf`.
- Fresh author evidence: `verification/static-id-tabs/evidence/{native,rust-before}.raw`.
- Reproduction: `python3 verification/static-id-tabs/run.py before` at discovery
  revision with the fixture/example-only evidence commit applied.

Native v3.0.17 accepts the one-mint-label input ending in
`SecRuleRemoveById 73111<TAB>73114` and still delivers/retains mint (73114).
Rust rejects at line 2 with invalid operand. Six fresh tab fixtures differ;
single, ASCII-space list, range and invalid-word controls agree. Inputs use
literal tabs, not the printed `<TAB>` notation.

Root cause: release `RulesExceptions::load` splits on ASCII space, then
`std::stoi` consumes the numeric prefix of each endpoint. Horizontal tabs
between decimal identifiers are not equivalent to ASCII-space separators.
Rust currently feeds each entire space-delimited endpoint to strict integer
parsing. The bounded fix must preserve generated grammar, numeric bounds,
existing range/comma controls and diagnostics; no runtime selection redesign.
Other numeric-prefix quirks, arbitrary whitespace, actual policies, detector
behavior, metadata, audit/debug logs and security scenarios are outside scope.

This is adjacent to, not a failed ASCII-space fix. The original independent
report and the new minimized fixture are linked here without importing its
archived outputs or unrelated evidence. Closure requires independent integrated
verification after merge, plus the permanent regression.

Author fix: generated endpoint decimal/tab-tail grammar retains only the leading
decimal in each ASCII-space group, before existing bounds/range validation.
Ten paired fixtures now agree; `compare.py` includes explicit expected labels.
Commands, scope and limitations: `verification/static-id-tabs/README.md`.
