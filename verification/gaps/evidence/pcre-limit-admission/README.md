# T-2697 ordinary configuration admission evidence

## Reference and reproduction

Baseline: `fe6c832352647d388fe378bfca5f8def82a48df1`, also verified at the
read-only T-2695 checkout. Reference: installed `/usr/local` pristine
ModSecurity v3.0.17 (runtime `whoAmI()`), pkg-config 3.0.17, PCRE2 10.46.
The Appendix A archive hash was verified as
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
The six source comparisons below all succeeded. No instrumentation or reference
modification; no server, external traffic, complex expression or large subject.
Optional build components are unchanged from the adjacent
`../pcre-limit-dynamic/provenance.txt` reference record; they are not exercised.

```sh
sha256sum /opt/modsecurity-v3.0.17.tar.gz
pkg-config --modversion modsecurity libpcre2-8
for file in src/utils/regex.cc src/operators/rx.cc src/operators/rx_global.cc \
  src/parser/seclang-parser.yy src/parser/seclang-scanner.ll \
  headers/modsecurity/rules_set_properties.h; do
  tar xOf /opt/modsecurity-v3.0.17.tar.gz modsecurity-v3.0.17/$file |
    cmp - /opt/modsecurity-3.0.17/$file || exit
done
g++ -std=c++17 verification/gaps/evidence/pcre-limit-admission/native.cc \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/pcre-admission-native
/tmp/pcre-admission-native
cargo test -p modsec --test label_semantics --locked \
  pcre_limits::static_and_expanded_operands_share_ruleset_policy_and_capture_results -- --nocapture
cargo test -p modsec --test label_semantics --locked \
  pcre_limits::match_limit_admission_uses_unsigned_decimal_syntax
cargo test -p modsec --test label_semantics --locked \
  pcre_limits::match_limit_public_configuration_keeps_last_value_and_rulesets_independent
```

`native.cc` is the complete input producer: two operators, static/expanded ordinary
`^/(apple|pear|plum)$`, limits 0, 1000, 10000000, 10000001, 4294967295, three
transactions per reused ruleset (`/pear`, `/fig`, `/plum`). All 60 comparisons
accept and retain the exact configured value, native phase returns are 1,
matching labels deny 409 and expose full/group captures; `/fig` continues with
absent captures. Rust asserts the corresponding successful Result, outcome and
captures, and exact public configuration readback. Rust additionally retains
previous limit-1 and limit-25 ordinary coverage (84 matrix transactions total).
No literal equivalence of native integer phase return and Rust Result is claimed.
Rules use `nolog`, no audit destination, no time/address/transaction-ID capture.
Only byte-array/ASCII and None/absent representation normalization is needed.

The native load-only syntax rows cover zero, leading zeroes, prior-ceiling
adjacent value, unsigned maximum, overflow, signs, nonnumeric/quoted/trailing
operands and mixed-case keyword. Their results are asserted in Rust. Native
public `m_pcreMatchLimit.m_value` is read without accessing private state.

## Counterexample and limitations

`rust-before.txt` is the fresh baseline failure for `+25`: Rust accepted it,
native rejected it. Baseline also explicitly rejected 0 and 10000001, although
native accepts and executes the above ordinary rules for both. The minimal
load counterexamples are `SecPcreMatchLimit +25`, `SecPcreMatchLimit 0`, and
`SecPcreMatchLimit 10000001` (each followed by LF).

`rust-after.txt` records eight shared-module tests on the implementation before
the documentation-only followup. Six cover ordinary configuration/execution;
two pre-existing interpreter-fallback budget tests were also run unchanged in
that initial development check. They are not native parity evidence. Subsequent
affected acceptance runs select the six ordinary tests and do not repeat the
two fallback/error-path tests. No new forcing-error tests were added.

The first development attempt accepted u32 configuration but exposed PCRE2's
conservative decimal pattern parser near u32::MAX. The fixed general path uses
a representable i32::MAX option for higher values, retaining the exact policy.
Pattern options cannot raise the backend's default match-context ceiling in
any case. Thus high-value admission, readback and the measured ordinary
outcomes are covered, NOT full high-value enforcement. That runtime boundary,
error/status behavior, recursion directive and unmeasured backend behavior stay
open in PCRE-LIMIT-001. No security, resource or adversarial work is included.
Independent confirmation remains pending.

## Unsafe/FFI impact inventory (applies to the PR head)

No project-written unsafe function/block/impl, FFI declaration, shim or dependency
version is introduced or modified. Safe affected functions are
`modsec::regex::Regex::new_with_match_limit` and its caller
`modsec::regex::Regex::with_pattern`, the existing `compile::compile` call sites
and `evaluate::match_regex_operand` caller; existing safe match/capture/global
methods subsequently execute the compiled expressions. Zero now omits the
pattern limit but still requests existing dependency-owned JIT compilation.
High values use a representable option; requested metadata remains immutable.
The dependency-owned PCRE2 compile/JIT/match/context/lifetime paths are indirectly
affected by this input policy change. No project unsafe contracts, Send/Sync
implementations, native ownership or dependency versions change. This inventory
is NOT independent safety evidence or clearance. Driver/Merger must assess the
applicable final-head requirements independently.

## Repaired-main integration

The task branch integrates repaired main
`3e669376db4b040c38b95ff487cce227ea5f2b3b` without textual conflicts.
The admission delta against that main retains the same production policy and
regressions; the main-side regex change concerns global capture slot numbering,
not the match-limit constructor. Affected ordinary checks are rerun separately
on the published integrated head. Independent exact-head review and the
applicable inventory reassessment remain pending, not inherited as clearance.
The unsafe/FFI impact inventory above is unchanged for this admission delta;
no additional project-authored unsafe/FFI object or dependency is introduced.

`rust-after.txt` is preserved byte-for-byte as raw test-run output. Its final
blank line is Cargo's ordinary output separator, not generated source or
configuration; `git diff --check` reports that nonessential raw-evidence line.
Keeping the original output preserves the recorded evidence provenance.
