# T-2663 ordinary regex policy evidence

## Reproduction

Run only synthetic local fixtures; no server/network is involved.

```sh
sha256sum /opt/modsecurity-v3.0.17.tar.gz
pkg-config --modversion modsecurity libpcre2-8
for file in src/utils/regex.cc src/operators/rx.cc src/operators/rx_global.cc src/parser/seclang-parser.yy; do
  tar xOf /opt/modsecurity-v3.0.17.tar.gz modsecurity-v3.0.17/$file |
    cmp - /opt/modsecurity-3.0.17/$file
done
g++ -std=c++17 verification/gaps/evidence/pcre-limit-dynamic/native.cc \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/pcre-limit-native
/tmp/pcre-limit-native
cargo test -p modsec --test label_semantics --locked pcre_limits:: -- --nocapture
```

The Appendix A archive SHA-256 is
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
all four source comparisons above succeeded. Runtime reports
`ModSecurity v3.0.17 (Linux)` and pkg-config reports 3.0.17, PCRE2 10.46.
The installed `/usr/local` library is the reference; it is neither patched nor
linked into the production Rust library. Native comparison uses its public
transaction processing/intervention interfaces and public TX collection reads.
No instrumentation is used. Compiler: Debian g++ 14.2.0. Rust: rustc 1.100.1
(20ddd0171 2026-11-25); rustfmt 1.12.0-nightly (cb1dc3302d 2026-12-11).
Rust retains the inherited Cargo flags, including the image's Linux GNU warning
deny setting. Locked pcre2 0.2.11 and pcre2-sys 0.2.10 are unchanged.
Optional reference component build metadata is recorded in `provenance.txt`;
none of those unrelated components is exercised by these fixtures.

## Inputs and observations

`native.cc` is the full producer of the paired rules and transactions.
Its matching rule is `REQUEST_URI @rx ^/(apple|pear|plum)$` (or `@rxGlobal`),
with `capture`, deny 409, and `nolog`. Dynamic operands substitute the same
pattern from `TX.pattern`. The 48 cases use limits 1, 25, 1000 and 10,000,000,
and each configuration reuses its ruleset for `/pear`, `/fig`, `/plum`.
`native.txt` records every load, phase return, intervention/status and captures.
Successful loads return 2 (two rules), both native phase calls return 1,
matching subjects deny 409 with captures `/pear`/`pear` or `/plum`/`plum`,
and `/fig` continues with neither capture. These match Rust's asserted and
printed outcomes in `rust-after.txt`. No normalization is needed beyond
comparing byte arrays to their ASCII strings and absent values to `<absent>`;
no timestamps or generated transaction IDs are collected. Native rule ID is
not exposed by the selected host observation; Rust asserts rule ID 73111.

The Rust base `ef6e9b41b427c1f2c9091473ac29f71cad4be730` fails the first
static limit-1 `/pear` case with match error -47 (`rust-before.txt`). To
reproduce, apply only the final `pcre_limits.rs` test module to that checkout
and run the static/dynamic matrix filter above. The input is already minimal
for this ordinary alternation/capture mismatch; no complexity/resource testing
was performed. Merely copying the limit into expanded operands without aligning
the compilation backend would introduce this same incorrect error to dynamic
rules, so the fix retains both policy and the native JIT attempt.

Changing the previous low-limit error assertion is justified by the fresh native
result, not by weakening coverage. Separate explicit `(*NO_JIT)` short-label
regressions still assert that limit 1 produces a typed regex error, limit 25
matches, last-setting precedence matters, clones retain policy, and coexisting
rulesets do not leak budgets. They test the safe dependency's interpreter path
only. Native's direct-JIT behavior for `(*NO_JIT)` is not equivalent to this
safe dependency's dispatch; it is deliberately not part of the parity claim.
The existing malformed-expanded-pattern error regression remains intact.

The high-range load-only observation returns 0 (accepted, no rules) for
10,000,001; Rust still explicitly rejects this value. No high-budget execution
or large subject was used. Recursion configuration is not re-investigated here.
No full suite, CRS transaction, adversarial pattern, resource stress, security
probe or external traffic is included. Independent confirmation is pending.

## Unsafe/FFI impact inventory

No project-written unsafe function, unsafe block, unsafe trait implementation,
FFI declaration, native shim, or dependency version is added or changed.
Affected safe methods in `modsec::regex::Regex`: `new_with_match_limit`,
`with_pattern`, `is_match_raw`, `captures`, `captures_global`, `captures_iter`;
`new` and the derived `Clone` retain the optional budget field. The latter
matching methods only rename access to the same dependency handle.
`modsec::evaluate::match_regex_operand` now preserves this metadata. Budgeted
compilation newly requests the existing safe dependency's JIT attempt, so its
native JIT execution/resource-lifetime path is indirectly affected. It retains
safe default UTF checking, immutable shareable code and dependency-owned
per-match state. No project unsafe contract is changed. This is an inventory,
not an independent safety conclusion or clearance; final-head review and any
applicable independent safety evidence are tracked on the PR.
