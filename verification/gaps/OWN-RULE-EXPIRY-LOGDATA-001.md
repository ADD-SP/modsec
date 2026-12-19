# OWN-RULE-EXPIRY-LOGDATA-001

- Category: semantic difference. Status: implemented, pending independent verification
  and merge; **not closed**. Task: T-3424.
- Discovered on `6b3319d` by T-3418; author reproduced on
  `f0004632a253393d9b49fc93658a065b38eecd06` with the committed failing
  `ip_macro_in_own_logdata_reads_previously_bound_value_before_expiry` test.
- Inputs, public native/Rust probes, raw results, and environment:
  [`../own-rule-expiry/`](../own-rule-expiry/README.md). Original input:
  `original.conf` (four rules, IDs 9630–9633), synthetic GET `/fruit`, remote
  `127.0.0.1`, fresh collection, no external traffic or clock manipulation.
- Native **unmodified v3.0.17**: own rule message `m=pear`, logdata `d=pear`,
  tag `fruit-expiry`; later rule sees no IP member and logs `later=`.
- Rust before: own message `m=pear`, logdata `d=`; no expired member remains.
  `rust-before-lib.out` preserves the actual failing assertion (the equivalent
  committed regression uses IDs 9530–9532). Rust after: own `d=pear` and later
  `later=`; the public byte API returns the corresponding exact bytes.
- Root cause: native `RuleWithActions::executeActionsAfterFullMatch` evaluates
  logdata before `m_actionsRuntimePos` (including expirevar); setvar independent
  actions precede this. Rust froze the initial ordinary message, but re-expanded
  logdata after executing expiry, reading a deleted member.
- Fix: capture each affected collection macro's bytes immediately before expiry
  mutates its member. During retained logdata assembly, substitute that token's
  captured bytes without parsing them again. Capture is local to the rule/round,
  matches both namespace/member separators case-insensitively, and handles IP,
  GLOBAL and RESOURCE through their existing resolvers. No collection is restored,
  no expiry deferred, and no action reordered. Other tokens keep their existing
  TX/capture/selector/extension schedule; unrelated members remain live. Uppercase
  GLOBAL expiry retains its existing native-compatible no-op handling.
- Permanent regressions: `collection_state::own_rule_expiry_logdata` (5 tests,
  including nine family/TTL/no-expiry combinations; original reproduction;
  raw/macro-looking/empty bytes; absent/unrelated members and updated logdata;
  structured invalid-expiry error). Existing failing lib regression is retained.
- Native pairs: original, nine matrix fixtures, action-update/absent/unrelated
  fixture, macro-looking and non-UTF-8/NUL fixture. Matrix own logdata is
  `pear|pear|plum|GET`; only zero TTL removes the later member. Updated logdata
  is `pear||plum`. Byte values remain data, not recursively expanded macros.
- Reproduction commands and exact scope: see linked README. This is not a claim
  of complete runtime-action ordering compatibility. Chains, multiMatch timing,
  same-member writes placed after expiry, deletion via setvar, logging callbacks,
  audit-H serialization, cross-transaction TTL passage and concurrent mutation
  are not independently paired here. No change to their scheduling is intended.
- Separate observed exclusion: native accepts `%{global:label}` in logdata;
  current Rust phase 1 returns `State(InvalidMacro("global:label"))` even without
  the capture fix. `global-colon-out-of-scope.conf` and both raw outputs retain
  this distinct existing macro-admission issue, tracked separately as
  `GLOBAL-COLON-LOGDATA-001.md`; the GLOBAL expiry matrix uses
  the supported dot spelling. This record does not close that issue.
- §6.4 screening: no unsafe/FFI contracts, types, dependencies, resource lifetimes
  or thread guarantees change. Capture calls only existing persistent-member
  logdata branches (safe Rust store reads); other macro/backend dispatches retain
  their count and context. No affected project unsafe object was identified.
  See `safety-scope.md` for the explicit empty affected-object inventory.
