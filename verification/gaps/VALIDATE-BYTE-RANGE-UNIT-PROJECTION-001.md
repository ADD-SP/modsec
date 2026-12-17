# validateByteRange unit projection versus public loading

Status: harness-only distinction confirmed for ordinal 3; ordinal 7 remains a
fixture expectation not established as an observable execution mismatch.

Discovery SHA: `217927245ae66c93b5797358020c6fd7e56e106c` (the first
checkpoint recording this distinction and its source-bound observations).

## Source-bound records

Source: `/opt/modsecurity-v3.0.17.tar.gz`, SHA-256
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
member `modsecurity-v3.0.17/test/test-cases/secrules-language-tests/operators/validateByteRange.json`.
Selected zero-based records only (preserved exactly):

* ordinal 3: `{"param":"xxx","input":"\u0000","type":"op","ret":0,"name":"validateByteRange"}`
* ordinal 7: `{"input":"Ð","param":"0-255","name":"validateByteRange","ret":0,"type":"op"}`

Reproduce selection: `tar -xOf /opt/modsecurity-v3.0.17.tar.gz modsecurity-v3.0.17/test/test-cases/secrules-language-tests/operators/validateByteRange.json | jq '.[3], .[7]'`.

## Evidence and interpretation

Environment: `pkg-config --modversion modsecurity` reports `3.0.17`.
With the unmodified installed public checker, a one-rule ordinary ruleset
using `@validateByteRange xxx` is rejected (`Not able to convert 'xxx' into a
number`); `@validateByteRange 0-255` loads one rule. Commands:
`modsec-rules-check /tmp/br3.conf` and `modsec-rules-check /tmp/br7.conf`.
The latter file contains `SecRuleEngine On` and a normal REQUEST_METHOD rule.
Rust public API tests independently verify the invalid parameter is rejected
as `ByteRangeError`, and the ordinary 0-255 ruleset loads and leaves the
fixture's `Ð` request method without intervention.

For ordinal 3, the upstream internal unit harness ignores failed operator
initialization and evaluates a zero-initialized table. Its false boolean is
therefore an internal projection, not evidence that native rule admission or
construction succeeds. Public native and Rust loading both reject the malformed
parameter. Production remains strict; no invalid state is manufactured.
Source attribution: upstream v3.0.17 `test/unit/unit.cc`,
`OperatorTest::init` calls `op->init(t.filename, &error)` and returns the
operator without checking the initialization result; `perform_unit_test_once`
then evaluates it. The scoped ordinal-3 expectation is therefore attributable
to that harness flow, not a successful public ruleset load. The upstream test
source path and this explanation concern only this selected record; no other
fixture records were inspected.

For ordinal 7, preserve the official `ret:0` expectation, but do not treat it
as an admitted-rule result. Public ordinary ruleset admission succeeds on both
engines. The Rust test checks a normal execution; this record does not claim an
independently measured native public transaction result. Thus no general engine
change is justified by these records. Fixture-unit verdicts, public load
results, and observable execution are distinct layers; this evidence covers
admission and the stated Rust execution only.

Regression command: `cargo test -p modsec --test phase1 validate_byte_range --locked`
(2 selected tests pass). Rust version/configuration are those of the assigned
workspace; locked dependencies. Evidence is limited to these two selected
records and these ordinary public rules.
