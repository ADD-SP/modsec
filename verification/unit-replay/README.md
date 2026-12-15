# Rust unit fixture replay (incremental)

This test-only workspace binary directly invokes implemented public byte and
numeric operator APIs (`modsec::operators`) using hexadecimal byte fields on
stdin. `replay.py` streams/batches every operator row in the tracked v3.0.17
inventory through it and writes aligned JSONL observations to
`results/operators.jsonl`. IDs are the inventory's category/source/ordinal;
the input, parameter, original return expectation, observation, assertion and
adapter error are retained per row. Unsupported operators and malformed data
are explicit rows, never omissions or passes. This does not claim parity for
rows without observations or that the original C++ tests were executed.

Reproduce batch execution and then stream execution:

```sh
python3 verification/unit-replay/replay.py --mode batch \
  --output verification/unit-replay/results/operators.jsonl
python3 verification/unit-replay/replay.py --mode stream \
  --output /tmp/operators-stream.jsonl
```

Input rows are `operator<TAB>input-hex<TAB>parameter-hex`; output is either
`observed<TAB>0|1`, or a categorized adapter error. Expected values are never
sent to Rust. The inventory remains untouched in `../unit-inventory`.

## Wire-framing follow-up (T-104)

The prior #113 replay observations were invalidated after review 6335963935
identified that the stream caller's `.strip()` could erase extra records and
whitespace before validation. Both modes now consume raw bytes and require
exact LF-terminated records: stream expects exactly one output record; batch
requires exactly one record per request. CRLF, missing LF, surplus blank/data
records, and cardinality mismatches cannot produce boolean observations.
Only recognized adapter errors (including `not_supported_operator`) retain
their original classification; unknown/whitespace-mutated records become
`malformed_adapter_output`.

Clean rerun (`python3 verification/unit-replay/replay.py --mode stream --output
/tmp/operators-stream.jsonl` and corresponding `--mode batch`) produced
3,955 rows in each mode: 98 observed/assertion passes, 3,857 unsupported, and
zero assertion failures, invalid data, or missing results. Stream and batch
JSONL outputs were byte-identical (SHA-256
`fe356b6c513b73a2f037b497b2a2eaeef2f566f9a2bb1216f660c0e70db1ed16`). Raw
outputs are retained as artifacts `c0adfd47-84a2-49dd-a96b-003e7cb37573`
(stream) and `f73a8054-47c8-4495-b30c-e52bd90b080a` (batch). The previous
stream/batch observations are superseded, not parity evidence. No parity claim
is made for unsupported cases; independent confirmation remains open.


## Validation-operator extension (T-122)

The supported public-API set now also replays `validateByteRange`,
`validateUrlEncoding`, and `validateUtf8Encoding` from the unchanged official
inventory. The prior distribution was 3,955 total cases, 98 observed and 3,857
unsupported. This adds the 54 official validation rows (8 + 14 + 32); the
remaining unsupported count is 3,803, with 149 boolean observations and 3 ordinary invalid-parameter results.
Byte-range parameter compilation errors are retained as an ordinary classified
operator error, not relabeled unsupported or an engine mismatch. Adapter uses
hex framing for byte inputs; no text escaping is performed.

The checked-in `results/operators.jsonl` is the current batch replay output.
It contains 3,955 rows (152 supported, 3,803 unsupported; 149 observations,
144 assertion passes, 5 assertion mismatches and 3 invalid-parameter errors).
The five mismatches are the original UTF-8 fixture IDs #27–#31; provenance,
literal source inputs, expectations and observations are indexed in
[`VERIF-UTF8-FIXTURE-001`](../gaps/VERIF-UTF8-FIXTURE-001.md). These are
fixture-assertion discrepancies only: no native reference comparison has
established an engine difference. The earlier 98-row report and artifact
digest above describe the superseded T-104 run, not this current result.


### IP-match priority follow-through

The unsupported inventory was inspected before extending support. `ipMatch` was
the largest unsupported public-API family (3,623 rows). The adapter now sends
those official string inputs and parameters through `IpMatch::parse` and
`IpMatch::evaluate`; non-string inputs remain separately classified, and parse
failures are retained as `invalid_ipmatch_parameter`. This adds 3,623 supported
IP-match rows: 3,622 yielded boolean observations and one malformed parameter
is an adapter error. Overall support rises from 152 to 3,775 rows, with 3,771
boolean observations, 3,766 fixture assertion matches and five mismatches; 180
rows remain unsupported. This reports fixture comparisons only, not reference
engine parity. Known-answer IPv4/IPv6 positive and negative cases and malformed
parameter handling are asserted in the adapter tests.

## Offline prepared-stage Engine bridge (T-271 increment)

The separate `--stage` bridge loads one supplied rule source and forwards raw
method, URI, protocol, ordered header byte pairs (including repeated names and
empty values), and optional body into the public `Engine`/`Request` API. It
reports actual load diagnostics and header/body stage outcomes with stored rule
IDs. Fixture assertions are not evaluated by this bridge. Known-answer tests
exercise matching fruit URI + color header + pear body, isolated color-only,
negative inputs, and a valid incomplete request. Malformed/unsupported frames,
invalid hex, missing rules, and header/body without a preceding stage now cause
a nonzero process result and suppress all queued transaction execution; error
text on stdout is not considered success.

Run only the synthetic bridge tests with `cargo test -p modsec-unit-replay
--locked`. No corpus transactions were run. This measured scope is limited to
these hand-authored public-API known answers and Rust workspace tests; it is
not a replay of corpus cases, a native-reference comparison, or a compatibility
claim. The byte protocol is tab-delimited framing with hex payloads; arbitrary
binary YAML scalar adaptation and general assertion evaluation are out of
scope.

## File-backed stage evidence (opt-in)

`--stage --file-evidence LOCAL_ROOT` uses `Engine::load_file_with_receipt` and
emits ordered `SOURCE` records (index, hex-encoded resolved path, consumed byte
length) before `LOAD`. Evidence comes from successful loader reads, not disk
rereads; failed loads emit no source records and no successful load. Existing
`--file-profile` and memory `RULES` framing are unchanged. This does not attest
external resources, native consumption, or rule behavior. English KAT:
`cargo test -p modsec-unit-replay --locked`. 中文：该模式仅输出实际成功读取的本地来源
身份与字节长度；不重新读取磁盘，失败加载不输出伪造的成功或部分来源记录。普通内存及
文件模式帧格式不变；不证明外部资源、原生消费或规则行为。

## Phrase and regex operator bridge

`containsWord` and `strmatch` inventory cases are dispatched to the production
byte-oriented `StringOperator` implementations. The Python-to-binary test
exercises positive and negative word-boundary/substr cases with plain fruit
strings and punctuation, plus empty/missing operands, malformed hex, and an
unknown operator. Both malformed input and malformed parameter hex are asserted
as `invalid_hex`; a missing parameter field is separately classified as a
field-count error. These controls test operator truth values only: this adapter
does not encode rule-level negation, which is applied above these operator
methods in the engine. Replay output retains each source/ordinal and distinct
expected, observed, assertion, and adapter-error fields. Rows eligible for
execution are not thereby proven conformant; fixture assertion results are
not official implementation comparisons.

The byte adapter now dispatches `pm`, `rx`, and `unconditionalMatch` to the
production `PhraseMatcher`, `Regex`, and unconditional implementation. Phrase
operand and subject data remain byte-oriented; regex operands remain UTF-8
patterns as required by the production API. Invalid regex patterns and compile/
match errors are retained as adapter errors, not assertion failures.
`pmFromFile` remains explicitly unsupported in this
adapter: inventory operands are fixture-relative paths, and this adapter has
no safe fixture-root mapping; it does not read them via the working directory.
The adapter KATs use only synthetic `apple`/`banana` inputs and exercise both
matches and misses. These observations are not claims of official parity.

## Batch failure identity preservation (T-473)

Batch process failures and response cardinality/framing failures produce a
complete JSONL terminal row for every selected inventory identity. Since a
partial or surplus batch cannot be aligned safely, all dispatched identities
receive `observation: null`, `assertion: not_asserted`, and respectively
`adapter_process_error` or `adapter_cardinality_error`; no returned partial
record is attributed to a case. Input, expectation, source/ordinal, return
code, and stderr are retained. Successful batches retain ordinary observations
and classified per-record adapter errors; explicitly unsupported cases remain
`unsupported_operator`, not an observation. Synthetic offline KATs cover short
and extra output, process failure with partial stdout, successful empty and
ordinary records, and explicit skips. No corpus replay was performed for this
change.

## Byte-conversion boundary

The upstream reference harness runs `json2bin` on input (and transformation
output), but assigns operator `param` directly. The native KAT therefore uses
benign synthetic fruit strings to prove that literal parameter `p\\x65ar` does
not match `pear`, while encoded input `p\\x65ar` converts to `pear` and matches
parameter `pear`; plain positive/negative and empty-value controls are included.
Malformed escapes with no hexadecimal prefix remain indeterminate because the
upstream `sscanf` destination is uninitialized. This does not validate corpus
cases or claim defined malformed-escape behavior. Existing reports produced
before the byte-convention correction are invalid only for conclusions that
rely on effective input/parameter bytes or their operator comparisons; unrelated
fixture identities, expectations, and independent raw observations are not
retroactively changed. Rerun affected byte-dependent evidence with the corrected
producer before relying on it.
