# Native reference-value runner

Each JSONL replay row now carries `source`, `category`, zero-based `ordinal`,
and `source_sha256` both at top level and in `identity`. The digest is SHA-256
of the exact fixture file bytes read immediately before JSON decoding; it is
not reconstructed from parsed cases. Thus duplicate case names and overlapping
ordinals in different files remain distinguishable. Rows emitted when build or
runner execution fails retain the same producer-time identity. Synthetic
callers of `replay_cases` should provide the fourth group element (the source
digest); omitted digests are explicitly `null`, never treated as attested.
This is producer-side attestation only: it does not validate later consumers'
current inventory or claim paired/comparable outcomes.

This adapter calls the installed, unmodified ModSecurity 3.0.17 library directly;
it does not call this repository's Rust implementation and accepts no expected
value field. Each TSV input row has four hex-encoded byte fields (`kind`,
`name`, `argument`, `value`), preserving control bytes and empty fields.
Output is the library's computed
match verdict and, for transformations, mutated value. The operator value is
also emitted unchanged to make the observed input explicit. Output values are
hex-encoded.

The native operator factory takes names without rule-language `@` prefix: use
`rx`, not `@rx`. Unknown names (including `@rx`) produce an `ERROR` row and do
not abort subsequent inputs. Run `python3 verification/unit-inventory/run_reference.py`
for known-answer checks of transformations, contains, matched and unmatched
`rx`, invalid `@rx`, and a control-byte round trip. Expected values are
assertions only; they are never substituted for runner output.

The original official unit harness remains the authority for its assertions:
from `/opt/modsecurity-3.0.17`, run `make check` (the upstream registered
unit suite). Its verdict is distinct from the native runner's actual-value
output and this smoke test's known-answer verdict. To inspect fixture membership
and harness coverage, run `python3 verification/unit-inventory/extract.py`.

The replay driver now applies the upstream `unit_test.cc::json2bin` byte
conversion to fixture `input` and `output` after JSON decoding: textual `\\xHH`
then `\\uHHHH` matches are converted to one byte (the low byte for the latter),
using the upstream ASCII-alphanumeric match grammar. The original fixture files
and case identifiers remain untouched. A malformed match with no hexadecimal
prefix is indeterminate upstream because `sscanf` leaves its destination
uninitialized; the adapter leaves that token textual rather than claiming an
expected value.

The upstream harness contract is directly visible in pinned
`/opt/modsecurity-3.0.17/test/unit/unit.cc`: `OperatorTest::eval` lines 103–124
creates the capture action only when requested, evaluates, initializes a
default `UnitTestResult`, and copies TX:0 into `result.output` only when capture
was requested and TX:0 exists. Its `check` lines 130–139 compares output when
capture is requested or expected output is nonempty. The replay driver follows
this projection contract; it separately records native outputs rather than
substituting expected values. The native caller creates the upstream-style
context and transaction; operator cases build `RuleWithActions`, `RuleMessage`,
evaluate and read TX:0. The old `rx/(foo)(bar)/foobar` probe only established
MATCH with output `foobar`, equal to input, and so was nondiscriminating.
Therefore capture fixtures are labeled `unsupported-capture`, never passes.
Capture remains unsupported/unverified in this slice. The original `make check`
verdict is distinct from this adapter's computed actual values and comparisons.
The synthetic producer KAT now also uses `(pear)` against `ripe pear` and
`ripe apple`, with capture both requested and omitted. Its observed verdicts
are MATCH/MATCH/NO_MATCH; TX:0 is `pear` only for the matching capture-requested
case, and empty for the other two. This distinguishes the observed subgroup
from the full input (`ripe pear`) and match return value, and from omitted
capture. It establishes this direct operator producer result only, not every
capture or complete rule-engine behavior. No expected capture is inferred:
the assertion is grounded in the producer's actual output.
Run only with local synthetic inputs; it sends no network traffic. It is
test-only and does not alter or instrument the reference installation.

Current full replay (pinned v3.0.17 fixture tree): 4,336 rows were executed.
4,322 comparisons pass; 14 rows disagree with fixture expectations: 13
transformation rows (11 `phpArgsNames`, one `cssDecode`, one
`escapeSeqDecode`) and one `validateByteRange` operator row. These are not
unresolved decoder cases: each `sscanf` conversion
has a hexadecimal prefix and the adapter reproduces the upstream low-byte
result. JSONL rows retain unchanged fixture expectations and computed
reference bytes. These are observed upstream-versus-fixture discrepancies;
expected bytes are never substituted. Four `pmFromFile`
disagreements were adapter working-directory errors: upstream resolves those
relative resources from `/opt/modsecurity-3.0.17/test`. The replay now launches
the native runner from that directory and includes a known-answer assertion
for present, absent, and space-delimited resource matches. One
`validateByteRange` case remains a fixture/reference discrepancy:
`operators/validateByteRange.json` ordinal 3 supplies NUL with parameter `xxx`,
expects false, while v3.0.17 returns true. The JSONL report preserves each
fixture, expected field and actual output; run
`python3 verification/unit-inventory/run_reference.py` and capture stdout to
reproduce. This custom replay is not `make check`.

## Upstream harness run (cwd-sensitive)

The earlier statement that `make check` from the project root is the authority
was not sufficient to establish the fixture-runner outcome: the standalone
`test/unit_tests` executable must be run with cwd
`/opt/modsecurity-3.0.17/test`, where its relative `test-cases/...` paths exist.
The upstream `test/Makefile.am` builds `unit_tests` from `unit/unit.cc`,
`unit/unit_test.cc`, and `common/custom_debug_log.cc`, and links `-lmodsecurity`;
`unit/unit_test.cc` loads those relative fixture paths. The installed reference
was confirmed as v3.0.17 with `pkg-config --modversion modsecurity` (do not use
`libmodsecurity`).

Command: `(cd /opt/modsecurity-3.0.17/test && ./unit_tests)`. It executed 4,336
tests and exited 11, reporting 11 failures, all in
`test-cases/secrules-language-tests/transformations/phpArgsNames.json`.
Thus the prior zero-test root-cwd result was invalid as upstream evidence. This
run establishes upstream harness outcomes. The row-level comparison below
maps its 11 `phpArgsNames` failures exactly to replay ordinals 2–12. The other
three replay mismatches (`cssDecode` ordinal 3, `escapeSeqDecode` ordinal 5,
and `validateByteRange` ordinal 3) are not among those 11 harness failures.
This is a case-level comparison for the 14 reported mismatches only; it does
not establish broader upstream agreement. Full stdout/stderr can be
reproduced with the command above.

## Row-level mismatch comparison

For a complete, untruncated replay report, redirect stdout to a file and filter JSONL rows whose status is not `pass` (the runner itself exits successfully):

```sh
python3 verification/unit-inventory/run_reference.py > /tmp/reference.jsonl
python3 - <<'PY'
import json
for line in open('/tmp/reference.jsonl'):
    try: row = json.loads(line)
    except json.JSONDecodeError: continue
    if row.get('status') != 'pass':
        print(row['source'], row['ordinal'], row.get('actual'))
PY
```

The 14 replay mismatches consist of `phpArgsNames.json` ordinals 2–12 (11 rows), `cssDecode.json` ordinal 3, `escapeSeqDecode.json` ordinal 5, and `validateByteRange.json` ordinal 3. Running the original harness from `/opt/modsecurity-3.0.17/test` yields 11 failures, all in `phpArgsNames.json`; their set of fixture ordinals is exactly 2–12, matching those 11 replay rows. Thus the 11 PHP-name mismatches are not additional deviations introduced by replay. The remaining three rows are replay-vs-fixture disagreements not represented among the harness's 11 failures. The native replay actual values, fixture expectations, and original harness output are preserved separately; no fixture or expectation is modified. No runner correction is justified by this comparison: the runner's 11 PHP-name observations agree with the upstream harness failure set, while the other three are observed native-vs-fixture differences and must not be “fixed” by substituting expectations.

## Report row integrity and limitations

The paired-transform KAT also composes an actual `replay_entry` response from
a test-authored temporary fruit JSON fixture into `paired_report.report`.
`replay_entry` independently reads that fixture and supplies its source digest;
the test preserves the response unchanged and supplies the separately declared
identity/digest. An in-memory lowercase feeder observes `apple`; the report
retains that measured output as comparable even though the fixture expectation
is absent, while the missing Rust sibling makes the pair unavailable. A
separate negative KAT leaves the replay source unreadable and confirms its
missing digest cannot be promoted. These are data-only synthetic checks, not
producer equivalence or corpus results.

The CLI runs its known-answer preflight before corpus replay. A KAT launch or assertion failure prevents replay and emits unreliable-not-run rows for every supported declared input (unsupported types retain their own status); no failed preflight result is reported as a corpus comparison. A build failure is handled similarly. These failure paths preserve fixture identity and expectation state.

The replay report emits one row per declared fixture input, identified by source and zero-based ordinal, including unsupported input types. `expectation_state` independently distinguishes `missing`, `indeterminate` (operator `ret: null`), and `declared`; `expected` is never treated as an observation. `raw_observation` retains the native response line, while `actual` is the same raw protocol observation, not an inferred or normalized result. A supported request that cannot be launched, decoded, or reliably framed is `unreliable-not-run`; it is not counted as a mismatch or pass. Missing/surplus responses invalidate affected batch rows, and native `ERROR` responses remain unreliable. Capture stays explicitly unsupported. Importing `run_reference.py` does not build or execute the native runner; invoking its CLI does.

Each replay row now also retains the complete original case object, its source/ordinal/name identity, `input_state`, the exact effective input bytes as lowercase hex, and conversion identifier `upstream-json2bin-v1`. Missing text input and explicit empty text retain distinct `input_state` values; both continue to map to empty input bytes. Missing `param` has no established reference mapping, so it is retained as `unsupported-param` and not dispatched; explicit empty `param` is dispatched. For dispatched rows, `raw_param_hex` records source UTF-8/surrogateescape bytes, while `effective_param_hex` records the bytes after `upstream_json2bin`, matching the parameter sent to the harness. A synthetic `p\\x65ar` KAT verifies conversion to `pear`; malformed conversion tokens remain subject to the documented upstream uncertainty. Dispatch requires category/type agreement (`operators`/`op`, `transformations`/`tfn`); contradictory, malformed cases are retained as non-dispatched rows and do not suppress later cases. Capture must be an actual JSON boolean: missing/false/true are distinct, while strings and other values are invalid, never truthiness-coerced. Unknown case keys remain listed as unresolved fields; no semantics are inferred for them. Verdict comparison and capture payload remain separate observations; capture requests are still `unsupported-capture`, not passes.

The previously published full replay and upstream harness counts above describe the earlier run and remain historical evidence, not validation of the revised row-integrity handling. Preserve its raw artifacts, but treat rows whose response association/count cannot be established as unreliable; rerun evidence relied upon using the current adapter. Current validation uses mocked synthetic A/B labels and smoke known-answer inputs only; it does not read or replay the corpus. Mocked tests cover identity, unsupported types, missing/extra/malformed/error observations, launch failure and separate expectation states. No broader corpus result is claimed by those tests.

## Synthetic byte-convention KAT

Smoke tests distinguish parameter and input handling with fruit strings: literal
parameter `p\\x65ar` does not match `pear`, while input `p\\x65ar` is converted
to `pear` and matches parameter `pear`. Plain positive, negative, and empty-value
cases are asserted independently. These checks cover ordinary `contains`
behavior only; malformed `sscanf` conversion semantics and corpus behavior are
not established.

## Source-bound paired projection

On caller-supplied source fixtures, create a discovery ledger using
`python3 verification/unit-inventory/extract.py FIXTURE_ROOT --output /tmp/unit-discovery`, then project prepared
native and Rust producer stream JSON files (each a side/producer/source_sha256/rows object):

```sh
python3 verification/unit-inventory/paired_report.py /tmp/unit-discovery/discovery.json native.json rust.json
```

Each producer row must bind to discovery by category, relative path, ordinal,
and exact source-file digest. Recorded conversion evidence must also validate;
operator effective bytes require their SHA-256. Missing, unsupported, malformed,
duplicate, or stale evidence remains non-comparable. Actual observations are
compared separately from fixture assertions, including when both assertions
fail. This command only converts and validates prepared records; it does not
launch or authenticate producer binaries. Use synthetic caller-supplied
fixtures for conformance, not an official corpus run.

### Correlated native observations

The native runner protocol binds every request to an explicit hexadecimal request ID and exact input bytes. Responses echo both before the observed verdict and raw payload. The Python replay accepts an observation only when its ID and input echo match that selected request; missing response counts and reordered or altered echoes are unreliable, not aligned by position. `run_kats()` is an explicit five-case synthetic smoke check (contains positive, negative and empty parameter; lowercase ordinary and empty input); it is not a fixture-discovery command.

Snapshot-backed replay call sites must pass exact captured bytes, their SHA-256, and each original zero-based source position. Replay emits that position as `source_position`/`ordinal` and separately reports the one-based legacy UNIT value as `legacy_ordinal`, tagged `identity_version: legacy-unit-v1`; no positional compaction occurs. Sparse positions without snapshot bytes are rejected. Existing compact legacy inputs retain their prior `ordinal` value and additionally expose the explicit legacy mapping.
