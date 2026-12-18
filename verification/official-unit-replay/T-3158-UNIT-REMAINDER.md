# T-3158 original UNIT remainder disposition

Checkout under test: `fdc3d7bc132675392e712d5fd6480deb4237b016` (the T-3158 base).
Official input source: pristine `/opt/modsecurity-3.0.17/test/test-cases/unit`, archive SHA-256
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Fixtures were read
without modification. No engine source or instrumentation changed.

## Occurrence accounting

The three upstream Automake registrations contain 23 assertions total: four operator,
five hash/base64 transformation and fourteen HTML entity decode occurrences. The 4,336
operator/transformation language-suite replay occurrences are a distinct denominator;
they do not include these three `unit/` registrations. Native aggregate evidence recorded
in `T-3135-AUTOMAKE-UNIT.md` is 4/4, 5/5 and 14/14, respectively, but does not reveal
per-occurrence actual values. It cannot be substituted for Rust observations.

The unchanged transformation inputs were replayed in this turn using:

```sh
python3 verification/official-unit-replay/replay_automake_transformations.py
```

Result: 19/19 transformation output assertions executed and passed (5 + 14), with original
expected bytes, Rust actual bytes, source path, ordinal and fixture SHA in
`automake-transformations.jsonl`. This public transformation API has no `ret` assertion;
all 19 `ret` observations are explicitly `not_representable`, not counted as passes. The
fixture's original `ret` expected values remain present.

The unchanged official operator fixture is admitted for offline defensive conformance: it
is executed locally only, with no network traffic, generated variants, or external target.
The four source occurrences are identified by `operator-libinjection-error.json`, ordinals
0–3, and the upstream archive checksum above. A paired local replay of the unchanged input
bytes was performed using `paired_operators_native.cpp` and `modsec-unit-replay`; it does
**not** reproduce the native UNIT harness's override injection. Consequently it is evidence
for ordinary operator behavior on those byte strings, not a faithful run of all four
upstream UNIT cases.

For ordinals 0 and 1, which have `libinjection_override="error"`, both implementations
initialized and returned no match with empty captures when run without the override. The
source expects `ret=1`, capture enabled and the input as output; both no-override boolean
assertions therefore fail, and no equivalent override state or original expected outcome is
claimed. For ordinal 2 (`detectXSS`, no override), both initialized and matched; native
capture was the input bytes while Rust capture was empty. The source expects a match and
input output: boolean expectations pass on both, capture passes native and fails Rust. For
ordinal 3 (`detectSQLi`, no override), both initialized and matched; native capture was
`f(f(f` while Rust capture was empty. The source boolean expectation passes on both; native
capture passes and Rust capture fails. Thus all four original fixture rows have actuals
for a paired *no-override* replay, while the two fault-injection rows remain pending as
faithful original executions. This makes the capture discrepancy concrete rather than
withholding safe ordinary cases. Native aggregate counts above remain historical and are
not substituted for these observations.

## Override adapter assessment and limits

The fixture key is consumed by the native C++ UNIT harness as an error-injection control;
it is not an operator input or documented production setting. The existing Rust public
operator bridge has no corresponding injected operator error state. Fabricating `ret=1`
or returning the source input from an adapter would merely replay expected values, not
measure an equivalent condition. An adapter could only assert that an injected internal
error is mapped to the fixture's externally observed operator outcome if there were a
supported test-only injection boundary with corresponding observable production result.
There is no such boundary here, and adding one would risk changing the native oracle or
claiming unrepresentable state. Therefore no test-only pretend adapter was added. The two
override occurrences remain pending only for faithful injected-state execution; the two
ordinary occurrences have been executed and their capture mismatches are recorded above.

The `escapeSeqDecode` occurrence #5 hold and the one `indeterminate_upstream_sscanf`
conversion omission are unchanged. The upstream malformed conversion can read an
uninitialized destination when no hexadecimal prefix is consumed. Executing it would
invoke undefined behavior, so neither input nor output is run or guessed. This is a
concrete safety boundary, not a test adapter failure.

## Commands and outcomes

```sh
python3 verification/official-unit-replay/replay_automake_transformations.py
# 19 executed, 19 pass
g++ -std=c++17 -Wall -Wextra -Werror -Wno-unused-parameter -isystem /opt/modsecurity-3.0.17 -isystem /opt/modsecurity-3.0.17/test/common -isystem /usr/local/include verification/unit-replay/paired_operators_native.cpp /opt/modsecurity-3.0.17/test/common/custom_debug_log.cc -L/usr/local/lib -lmodsecurity -Wl,-rpath,/usr/local/lib -o /tmp/t3158-native
cargo build --offline --locked -p modsec-unit-replay
# A one-off Python driver used paired_operators.execute for all four unchanged fixture inputs,
# adding only these source ordinals to its allow-list; it does not pass the override field.
(cd verification/official-unit-replay && python3 -m unittest test_registration.py)
# 1 test passed
(cd verification/unit-replay && python3 -m unittest test_transformation_execution.py)
# 11 tests run, 10 passed, 1 skipped
```

An initial attempt to invoke the two Python unittest modules from repository root failed
because their sibling imports require their respective test directories on `sys.path`;
the correctly scoped commands above passed. No Rust source was changed, so no Cargo,
Clippy or formatting checks apply. Scope remains incomplete: 19 transformation output
occurrences paired on the Rust side; 19 corresponding `ret` checks unrepresentable; 4
operator occurrences pending Rust execution; 4,336 separate language-suite occurrences
are carried forward, not rerun here. This does not claim complete original UNIT coverage.
