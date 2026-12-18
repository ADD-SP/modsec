# Phase-one regex expectation correction (T-2693)

## Scope and ancestry

Investigated main: `fbd2c7def48a16456ada9a9e8ab03be842e29c8d`.
The relevant merge is `8f97f17f48b7fef4e458e2c63132c2963494ced9` (#1281),
with parents `194a6a922` and `0d1fa7e61`. Both parents, the actual
merge, and investigated main contain the same old phase1 fixture:
`@rx (*LIMIT_MATCH=1)(a|b)+$`, subject `"a".repeat(128)`, expecting
a typed execution error followed by a sticky state error. This was not a
merge-conflict change to the test. #1281 deliberately changed ruleset
regex compilation to attempt JIT, matching the installed reference, while
standalone `Regex::new` remained unchanged. Its existing bounded ordinary
comparison is recorded separately in `../pcre-limit-dynamic/`.

The old fixture tests backend-specific match accounting, not unconditional
error propagation. It is inappropriate as a mandatory phase1 API error
fixture after that backend selection change. It was inspected, **not run**
in this investigation: no exhaustion, forced backend failure, resource
pressure, or limit-edge experiment was performed. Therefore this report
does not claim an independent native result for that old input. It
excludes an accidental merge edit and establishes ordinary API behavior
only; backend-error parity remains outside the conclusion.

## Fresh bounded public API comparison

`native.cc` and `rust.rs` load the same complete rules once per operator,
then reuse the ruleset for independent transactions with methods
`pear`, `fig`, empty, `plum`, `pear`. Both operators use
`^(pear|plum)$` with `deny,status:409,nolog,capture`.
No special regex options or match-limit configuration are used.
All ten cases agree on load acceptance, successful header processing,
intervention/status, and full/group captures, including absence after
nonmatch and transaction reuse. The native URI setup uses `/example`;
the rule reads only REQUEST_METHOD. Native successful phase return 1 is
normalized to Rust successful Result; no-intervention status is represented
as 200. No observer callbacks, persistent collections, audit destination,
or external traffic are involved. No rule-message text is configured.
This is not full regex compatibility or a comparison of error handling
between the two differently shaped APIs.

Reference: pristine Appendix A v3.0.17 archive checksum and selected
unmodified source comparisons in `provenance.txt`; runtime version is the
first line of `native.txt`. Installed PCRE2 version: 10.46.
No instrumentation or production libmodsecurity linkage was added.

Reproduce from repository root:

```sh
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/evidence/phase1-regex-sticky/native.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2693-native
/tmp/t2693-native > /tmp/t2693-native.txt
cp verification/gaps/evidence/phase1-regex-sticky/rust.rs crates/modsec/examples/t2693.rs
cargo run -p modsec --locked --example t2693 > /tmp/t2693-rust.txt
rm crates/modsec/examples/t2693.rs
diff -u <(tail -n +2 /tmp/t2693-native.txt) /tmp/t2693-rust.txt
```

Author execution on `7af2b84b52dfb22ec0b671f4d1a95907cbdebbaa`:
diff exit 0; original outputs retained here. The temporary Rust client
initially failed exhaustive Outcome matching; adding an explicit unexpected
outcome arm fixed the client before these successful observations.

## Permanent regressions and boundaries

The existing selectable `regex_runtime_errors_are_typed_and_sticky` entry
point now uses ordinary malformed expanded operand `[` on GET/POST for
both operators. Compilation during evaluation exercises typed Regex error,
underlying source, lack of later action execution, repeated sticky header
calls, sticky next phase, and independently initialized next transaction.
This is small syntax-validation error propagation, not induced backend
execution failure. It deliberately does not assert native error parity.
Existing static invalid-expression load rejection remains unchanged.
The added `ordinary_regex_matches_and_captures_are_transaction_local`
retains successful match, nonmatch, empty boundary, captures, and reuse.

Source review of phase1 found no other explicit match-limit fixture.
The labels PCRE-limit module's fallback tests intentionally describe their
dependency contract, not unconditional native parity; those tests were not
expanded or requalified here. No production code, dependencies, unsafe/FFI
objects, contracts, or call paths change. This is a test/evidence correction.
Independent confirmation remains pending.
