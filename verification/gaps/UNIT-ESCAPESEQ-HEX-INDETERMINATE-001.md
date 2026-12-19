# UNIT-ESCAPESEQ-HEX-INDETERMINATE-001

- Category: verification/adapter limitation; upstream fixture conversion is indeterminate.
- Status: open; the original occurrence is not observable through its stock UNIT runner.
- Discovery revision: `45dfef34a0fba055b95656df4cb9ca16ffdc2064` (T-3392 pinned base).
- Identity: `transformations/escapeSeqDecode.json`, zero-based source position 5 (legacy display ordinal 6); source SHA-256 `0686a357ee36f5b59af25305d036a82566331e801e56a0387095df4a2b44fe86`.
- Scope: only this original UNIT occurrence; no claim about defined inputs or other identities.

## Distinct evidence: fixture expectation, runner conversion, and component

The authenticated unchanged source case is:

```json
{"input":"\\8\\9\\666\\xag\\xga\\0123","type":"tfn","name":"escapeSeqDecode","ret":1,"output":"89\\xb6\\xag\\xga\\x0a3"}
```

These strings are fixture text, **not** bytes observed at the component boundary.
The pristine `/opt/modsecurity-3.0.17/test/unit/unit_test.cc` `json2bin`
(lines 47-70) first JSON-decodes fields, then repeatedly regex-matches
`\\x([a-z0-9A-Z]{2})` and calls `sscanf(..., "%3x", &p)` (line 56), replacing
the whole matched escape with the low byte of `p`; it repeats analogous `\\u`
processing afterwards. `from_yajl_node` calls this conversion independently on
`input` (line 124) and `output` (line 139). For `\\xag`, the regex matches both
hex-like characters, but `%x` consumes no initial hex digit. The return value
is ignored and local `unsigned int p` has no initialization. Therefore the
replacement byte is indeterminate. The same failure is independently present
in input and expected output; neither can be converted to a reliable byte
string. There is no determinate upstream expected-output byte sequence here.

This is not the transformation's output. The original `escape_seq_decode.cc`
routine (lines 18-135, particularly 69-117) handles recognized octal/hex and
escape sequences, and copies unrecognized sequence material, but its exact
input for this original occurrence is not knowable because runner conversion
already supplied an indeterminate byte. Source analysis of the transform
cannot recover that byte. No result may be inferred from the printed fixture
expectation, `ret`, or an arbitrary choice for `p`.

## Actuals, adapter, alternatives, and limits

- Official expected: indeterminate at the runner boundary; no valid expected
  bytes or assertion result can be reported.
- Official actual: **not observed**. The stock runner cannot be used to make a
  reliable assertion for this occurrence. No native execution result is
  claimed.
- Rust actual: **not observed for this original occurrence**. The adapter
  correctly classifies both converted fields as indeterminate and does not
  dispatch either client. It reports `execution_state=held`, null input and
  expected-output hex, null native/Rust records, and null compatibility.
- Current historical ledger `verification/unit-replay/results/transformations.jsonl`
  likewise has `expected_output_state=indeterminate_expected_output`, null
  converted input/actual/expected hex, and `assertion=indeterminate_expectation`.
  This is adapter evidence, not upstream actual evidence.
- Bounds: there are no measured native or Rust outputs for original identity
  `#5`, and hence no observed output range or compatible/incompatible verdict.
  Other ordinals (including #3/#4 defined escape sequences) have independent
  observations but do not bound this indeterminate input.

Non-invasive options considered: stock `unit_test` uses the bad converter;
calling the public transformation API requires choosing bytes not established
by the original fixture; a different public API call therefore answers a
different input. The unmodified public component cannot expose what value the
uninitialized local happened to take inside the runner. Instrumenting official
source, changing original cases/expected values, weakening assertions, or
guessing a numeric conversion is disallowed and would not ground the original
case. The defensible alternative is to retain this identity as HELD and test
known-answer, defined inputs separately. No adapter correction to turn this
occurrence into an executable row is justified.

## Reproduction and permanent regression

The existing source-bound no-dispatch test validates the unchanged pinned
case, source checksum, both independent conversion failures, null results,
null compatibility, and no client invocation:

```sh
PYTHONPATH=verification/unit-replay python3 -m unittest \
  test_transformation_execution.TransformationExecutionTests.test_original_indeterminate_conversion_retains_both_failures -v
```

Defined transformation known answers and native/Rust client controls are in
`verification/unit-replay/test_transformation_execution.py` and the existing
authenticated transformation evidence. Those test other inputs only; they do
not establish either actual for this occurrence. Full source/harness account
and broader limits are recorded in `verification/unit-replay/TRANSFORMATION-EXECUTION.md`.
