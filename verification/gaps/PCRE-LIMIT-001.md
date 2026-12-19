# PCRE limit directives: backend enforcement boundary

## Historical PR #195 record (superseded within the T-2663 scope below)

- **Category/status:** compatibility difference; open (partial support).
- **Scope:** `SecPcreMatchLimit` and `SecPcreMatchLimitRecursion` configuration and regex execution.
- **Found on:** PR #195, initial implementation `585adbe0b9646134cca684015b4082a8ada2e432`.
- **Expected:** native ModSecurity v3.0.17 validates these directives; the recursion directive is ignored at runtime. Match-limit behavior is enforced by the reference.
- **Implemented:** positive match limits up to 10,000,000 are scoped to immutable rulesets and imposed on static expressions at compile time with PCRE2's built-in pattern option. Default is 1000. Recursion values are syntax/value validated but intentionally have no runtime effect, matching native's ignored setting.
- **Known remaining range:** this safe backend has no match-context setter, so values above 10,000,000 are rejected instead of accepted; dynamically compiled expressions and raising limits are not supported. This is not full compatibility.
- **Evidence/commands:** targeted tests in `crates/modsec`; `cargo test --workspace --locked`; `cargo clippy --workspace --all-targets --locked -- -D warnings`. Only ordinary benign label regex inputs; no CRS transactions or resource stress.
- **Reproduction:** load configurations containing the directives and compile/match ordinary label regex rules using public API. Related implementation and regression tests are on PR #195.
- **Status:** open pending broader native comparison and completion of unsupported ranges.

## T-2663: ordinary backend accounting and dynamic policy propagation

- **Investigated base:** `ef6e9b41b427c1f2c9091473ac29f71cad4be730`.
- **Author implementation:** `52a678af1e66ecff79bab0a853b8b941442aac86` (subsequent evidence/test/documentation commit in this PR).
- **Root causes:** expanded operands were compiled with `Regex::new`, discarding the configured limit; static budgeted expressions used the interpreter even though the installed pristine reference attempts JIT. The latter is observable on the ordinary short `/pear` fixture at limit 1: Rust returned a regex execution error, native matched and denied with status 409. The previous regression's limit-1 error expectation was therefore incorrect for the installed native backend, not an acceptance criterion to retain.
- **Implemented scope:** budgeted compilation attempts JIT using the existing safe dependency, and immutable budget metadata is reused when recompiling expanded `@rx` / `@rxGlobal` operands. Standalone `regex::Regex::new` remains unchanged. The permanent shared test module covers the original static mismatch, static/dynamic ordinary match and non-match, capture values, transaction independence, malformed input, supported maximum, and a distinct interpreter fallback budget/precedence/isolation regression. No dependency versions or project unsafe/FFI code change.
- **Author comparison:** 48 short ordinary cases (two operators × four limits × static/dynamic × three transactions), with shared rulesets per configuration, match/intervention/status and full/group capture observations agree with pristine v3.0.17. The native host's successful phase return value 1 corresponds to Rust's successful `Result`, not a literal API return equality. All rules use `nolog`; no audit destination is configured. Original reference sources were not instrumented. See [evidence and commands](evidence/pcre-limit-dynamic/README.md).
- **Still open:** values above 10,000,000 are still explicitly rejected rather than silently capped. The installed reference accepts 10,000,001. Omission/default semantics outside the measured small cases, backend-dependent error accounting, native error variables/logging versus Rust structured runtime errors, and the reference's direct-JIT edge behavior remain unqualified. The explicit `(*NO_JIT)` fallback regression tests our dependency contract only; it is not claimed as native parity. `SecPcreMatchLimitRecursion` was not changed or requalified by this work; its prior measured scope remains distinct.
- **Independent confirmation:** pending. This author report does not close the Gap.

## T-2697: native configuration admission for ordinary label expressions

- **Category/status:** configuration semantic difference, partially fixed; independent confirmation pending, Gap remains open.
- **Investigated base:** `fe6c832352647d388fe378bfca5f8def82a48df1` (also verified the read-only T-2695 checkout at this exact SHA).
- **Fresh counterexamples:** public native loading accepts zero and 10,000,001, rejected by Rust; native rejects `+25`, accepted by Rust. Native also accepts mixed-case directive names, leading zeroes and `u32::MAX`. Full rules, fresh native output and the minimized baseline failure are in [admission evidence](evidence/pcre-limit-admission/README.md). Only ordinary local labels and short transactions were used.
- **Root cause/fix:** the loader imposed non-native positivity/ceiling restrictions and used Rust integer syntax rather than the native decimal scanner. Admit the full unsigned decimal range, recognize directive case variants, retain exact requested configuration in immutable `RuleSet` with public readback, and preserve it during eager/expanded expression compilation. Native zero means backend default, not a zero-budget pattern.
- **Runtime boundary remains explicit:** the safe dependency exposes pattern options, not a match-context setter. These can lower but cannot raise the default context ceiling. The decimal pattern parser additionally rejects the very top of `u32`; an `i32::MAX` representable option is used above that threshold, retaining exact requested policy in metadata/readback. This does not lower the already-dominant backend default ceiling. Admission and ordinary outcomes are fixed; full high-limit runtime enforcement is NOT claimed. No complexity, stress, forced execution errors, status variables, stale phase1 regression, or recursion directive changes are included.
- **Permanent regression:** shared `label_semantics::pcre_limits` tests cover public configuration, precedence, clones/isolation, malformed/out-of-range syntax and eager/expanded `@rx`/`@rxGlobal` matching, nonmatching and captures at zero, the prior ceiling and adjacent value, and the unsigned maximum. Existing separate interpreter-path regressions are unchanged, not reclassified as native parity.
- **Independent confirmation:** pending. This record does not close other PCRE-LIMIT-001 residuals.

## T-3350: current integrated-main recheck

- **Investigated base:** `3cb466752ea054b33c1f8bca92124994db54e017`.
- **Fresh evidence:** `evidence/pcre-limit-t3350/` reproduces native v3.0.17
  and Rust public-API probes for static and dynamically expanded `@rx` and
  `@rxGlobal`, configured values 0, 1000, 10,000,000, 10,000,001 and
  `u32::MAX`, ordinary matching/nonmatching subjects, and load syntax edges.
  Native accepts and reads back all tested in-range values; all nine selected
  Rust regressions pass. Ordinary matches, denials/status and captures agree.
- **Remaining:** this confirms current admission and ordinary dynamic
  propagation, not runtime enforcement for high-complexity patterns or raising
  the backend default match-context limit. The existing safe `pcre2` 0.2.11 API
  has no match-context limit setter; inline `(*LIMIT_MATCH=...)` cannot raise
  that context ceiling. No unsafe/FFI workaround is introduced. Gap remains
  open pending a compatible safe mechanism or required independently reviewed
  FFI/unsafe work and its §6.4 evidence.
