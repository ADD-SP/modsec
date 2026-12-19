# PCRE limit directives: backend enforcement boundary

## T-3367: standalone match-context FFI slice (partial; integration remains open)

- **Status:** open. This component does not wire `Matcher` into `@rx`/`@rxGlobal`, propagate ruleset configuration, or produce transaction-visible native limit errors; those are separately assigned integration work. No claim of completing PCRE-LIMIT-001 is made.
- **Component head:** `f198df2af36c47be19e9edd6eeebec2f21594997`; base inherited by the task: `45fc9fab0565456149df2d6e86cb3d17949a52a8` (PR baseline includes prior component commit `45fc9fab0565456149df2d6e86cb3d17949a52a8`). PCRE2 FFI crate is pinned to `pcre2-sys 0.2.10`; its build links the system PCRE2 8-bit library, observed by `pcre2-config --version` and `pkg-config --modversion libpcre2-8` as **10.46** in this environment. The matcher is not production-linked to ModSecurity.
- **API boundary:** limits are literal PCRE2 setter values (zero is not default); offsets are bytes; capture vector index zero is whole match and N is capture N; interior unset groups are `None`, trailing unset groups omitted per PCRE2 result count. Ordinary compile errors include code and byte offset. Compile allocation failures map to the distinct allocation variant: pinned upstream 10.46's `pcre2_compile` implementation sets `ERR21` on allocator failure; `COMPILE_ERROR_BASE` is 100, so the returned compile code is 121 (`PCRE2_ERROR_HEAP_FAILED`). The `-48` `PCRE2_ERROR_NOMEMORY` value is separately mapped defensively but is not the compile implementation's allocator-failure return. The deterministic classification tests exercise both mappings; they do not induce a real allocator failure. No engine integration behavior is claimed.
- **Unsafe inventory:** authored unsafe is confined to `crates/modsec/src/pcre_match.rs`: `Matcher::new` (`pcre2_compile_8`); `Matcher::captures` (context create, match/depth setters, pattern-sized match-data create, `pcre2_match_8`, and success-only ovector getter/pair reads); `Drop for Matcher` (`pcre2_code_free_8`); `Drop for MatchContext` (`pcre2_match_context_free_8`); `Drop for MatchData` (`pcre2_match_data_free_8`). There are no unsafe public functions or unsafe impls. Each pointer is live and uniquely owned as appropriate, slices are length-delimited and live for synchronous calls, and RAII covers early returns. See §6.4 report in PR discussion for independent bounded object-by-object examination and Miri's FFI limitation.
- **Component tests:** `cargo test -p modsec --lib pcre_match --locked` — 6 passed, covering match/no-match, malformed pattern offset, match and depth limits, literal zero, byte offsets/non-UTF-8, interior/trailing unset captures, and independent concurrent matchers. `cargo clippy -p modsec --lib --locked -- -D warnings` passed; `cargo +nightly fmt --all -- --check` passed. Full `cargo test --workspace --locked` passed, including `phase1::section_2_1_get_post_get_ruleset_is_transaction_local` (also verifies GET/POST/GET isolation). This is author self-test, not independent compatibility verification.
- **Independent §6.4:** report by agent-8070 on preceding component SHA is preserved in PR review #7857821552. It found no counterexample in tested range, but does not clear this updated SHA; incremental independent review is needed. Miri cannot execute the foreign PCRE2 path.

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

## T-3423: runtime matcher integration update

- **Investigated base:** `5988391216d62de373158907acd2e1c8135e7530`.
- **Implemented:** static and expanded ordinary `@rx` use the per-call PCRE2 matcher with configured match limit and depth ceiling 1000; failures propagate as `TransactionError::Regex`. `@rxGlobal` now performs a limit-aware matcher execution before its existing capture-slot iteration.
- **Public regression:** `cargo test -p modsec --test regex_runtime_limits` exercises public `Engine`/`Transaction` with `SecPcreMatchLimit 0`; static `@rx` and `@rxGlobal` both produce typed runtime errors rather than silently matching.
- **Boundaries:** this proves zero-limit error propagation only, not native parity for default/positive/raised ceilings, recursion settings, TX/log effects, or high-complexity native comparison. Global capture iteration itself still uses the safe dependency iterator after the bounded preflight, so complete per-iteration enforcement remains unverified. §6.4 independent verification on the updated FFI wrapper remains required; Miri cannot execute PCRE2 FFI. Gap remains open.

### Current T-3423 head boundary (fe9ba9ea3582c18f3bad6586a312d25e03d2dccf)

The implementation adds one bounded PCRE2 match before `@rxGlobal`'s existing capture iterator; it does **not** bound the iterator's later matching calls or the number of captures. Therefore a preflight success is not a resource bound for global capture iteration (including empty-match/restart cases). No claim is made that this closes the native `@rxGlobal` capture-iteration issue. The public regression covers only the immediate typed error for a configured zero match budget. The earlier T-3350 ordinary matrix is configuration/admission and ordinary-match evidence, not a runtime-limit parity probe; it cannot be used to infer behavior for default/zero/raised ceilings, depth, TX flags, log/continue, or error logging.

No new paired runtime probe was produced for this update. Required follow-up is a paired native-v3.0.17 / Rust-public-API matrix for static and dynamic `@rx` and `@rxGlobal`, with bounded adversarial inputs, covering default, zero, a raised ceiling, depth exhaustion, TX flags and log/continue/error outcomes. Until then these remain explicitly unverified. Existing paired ordinary cases remain in `evidence/pcre-limit-t3350/` and `evidence/pcre-limit-dynamic/`; their reproduction commands and raw outputs do not cover those runtime cases.

**T-3423 safety inventory for the runtime diff:** `modsec::pcre_match::Matcher::captures`; `modsec::pcre_match::Matcher`'s unsafe `Send` and `Sync` impls; `Drop for Matcher`, `Drop for MatchContext`, and `Drop for MatchData`. The `captures` method internally executes unsafe PCRE2 context/match-data setup, setters, matching and ovector reads; the three Drop implementations free their respective owned PCRE2 allocations. No unsafe public function was added. This is an implementer inventory, not §6.4 clearance; independent Safety Agent verification on the exact final head remains required.

## T-3423: runtime matcher integration update

- **Investigated base:** `5988391216d62de373158907acd2e1c8135e7530`.
- **Implemented:** static and expanded ordinary `@rx` use the per-call PCRE2 matcher with configured match limit and depth ceiling 1000; failures propagate as `TransactionError::Regex`. `@rxGlobal` now performs a limit-aware matcher execution before its existing capture-slot iteration.
- **Public regression:** `cargo test -p modsec --test regex_runtime_limits` exercises public `Engine`/`Transaction` with `SecPcreMatchLimit 0`; static `@rx` and `@rxGlobal` both produce typed runtime errors rather than silently matching.
- **Boundaries:** this proves zero-limit error propagation only, not native parity for default/positive/raised ceilings, recursion settings, TX/log effects, or high-complexity native comparison. Global capture iteration itself still uses the safe dependency iterator after the bounded preflight, so complete per-iteration enforcement remains unverified. §6.4 independent verification on the updated FFI wrapper remains required; Miri cannot execute PCRE2 FFI. Gap remains open.
