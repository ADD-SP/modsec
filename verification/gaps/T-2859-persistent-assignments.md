# T-2859 — ordinary persistent member operations

- Category: missing functionality / observable semantic differences.
- Status: partially implemented; pending independent verification; **not closed**.
- Discovery source: public PR #1376 offline REG inventory; public PR #1382
  report on production 76eb identifies action-skip.json ordinals 1/3
  (SESSION member stage error) and issue-1831.json ordinal 3
  (unbound GLOBAL set-to-one stage error). Original tests/expectations unchanged.
- Synthetic discovery SHA: 24d73d9730f3d96bb6293a319bbc9e3005220505.
- Implementation SHA: a98d1b96d (contained in e64edd36733125ba2d394cf2ba1f7340181c74e4).
- Evidence: [T-2859](evidence/T-2859/REPORT.md), raw rules, ordered transactions,
  before/after Rust and pristine native observations, replay source and commands.
- Native: accepts SESSION assignments, GLOBAL set-to-one, dynamic member names
  and relative updates; later rules and transactions read the retained values.
- Before Rust: loads these synthetic inputs but raises InvalidName for SESSION,
  InvalidSetVar for expanded GLOBAL names or omitted GLOBAL assignment values;
  follow-on stages report PreviousExecutionFailed.
- Root causes: persistent destinations fell through TX-only normalization;
  separate GLOBAL action paths required an equals sign and treated arithmetic
  operands as literal values. SESSION had no retained member storage/readback.
- Fix: shared persistent assignment operation, isolated SESSION storage-key
  variant, named selector admission/readback, typed collection error source.
- Remaining: keyed SESSION/setsid, enumeration/count/regex selectors, non-UTF-8
  member names, empty member semantics, SecWebAppId isolation, native integer
  overflow behavior. No closure or full official REG replay claimed.
