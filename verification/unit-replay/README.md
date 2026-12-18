# Rust unit fixture replay (incremental)

## Reproducible official-source snapshot (UNIT scope)

The source snapshot consumed by `replay.py` is now reproducibly built from the
unmodified local v3.0.17 source tree; it is not hand-authored and no network is
used. From the repository root:

```sh
python3 verification/unit-replay/build_source_snapshot.py \
  /opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests \
  /tmp/modsec-v317-unit-sources.json
python3 verification/unit-replay/replay.py \
  --source-snapshot /tmp/modsec-v317-unit-sources.json --mode batch \
  --output /tmp/modsec-v317-unit-results.jsonl
```

The builder selects only manifest entries under `operators/`, validates each
source SHA-256 and declared case count, and embeds the exact source bytes. The
replay joins each case by original source path and zero-based ordinal, then
checks equality against the unchanged extracted inventory before invoking the
public Rust component adapter. It never treats a path as a filesystem path.
Builder KATs: `python3 -m unittest discover -s verification/unit-replay -p
'test_source_snapshot.py' -v`. They cover the real local tree and reject a
modified source. This is an operator-fixture adapter, not execution of native
unit tests or an end-to-end comparison against the reference implementation.

On the authorized offline image, source archive SHA-256 was
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`;
the builder emitted 29 operator files (snapshot SHA-256
`924da913a8a26666398016cf803b9d547b0af47e4a2156e4505d8604d074b297`). The
actual batch replay produced 3,955 original-identity rows: 3,829 boolean
observations whose fixture assertions passed, 122 unsupported operator rows,
and four ordinary adapter errors with no assertion: `ipMatch.json` ordinal 16
(`invalid_ipmatch_parameter`) and `validateByteRange.json` ordinals 1, 2, 3
(`invalid_byte_range_parameter`). Thus 3,829 + 122 = 3,951, not 3,955; the
four remaining rows are errors, not omitted or passed rows. Raw JSONL SHA-256:
`bdda458497fc016107761a0d840117e75d6751855962275c7b656a24fcdfa189`.
This replay's raw output includes the complete ordered identities and records.

The historical inventory denominator is 4,336: 3,955 operator cases plus
381 transformation cases across 35 transformation files (64 fixture files
total). The other 381 are outside this UNIT operator adapter and held here;
REG fixtures are a separately staffed deliverable. No SecRules-language
operator fixture is implicitly omitted: all 29 operator files in the manifest
were included and verified. This does not establish registration or coverage
of all upstream unit tests, CRS regressions, or any complete compatibility
claim. Assertions not executed by this adapter remain held, not passed.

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
length, FNV-1a 64-bit identity) before `LOAD`. The digest is calculated over
the exact successful-read bytes retained by the loader; it is a compact change
detector, not a cryptographic integrity guarantee. Occurrences (including
duplicate includes) are preserved. Failed loads emit no source records and no
successful load, even when a root was read before a missing include. The
evidence is intentionally limited to local source files actually consumed by
this loader. It says nothing about external resources such as map files,
whether another/native implementation consumed bytes, or rule behavior.
Existing memory `RULES` framing and `--file-profile` framing are unchanged.

Reproduce the synthetic-only positive and negative KATs with
`cargo test -p modsec-unit-replay --locked`; no corpus or network inputs are
used. The KAT checks nested and repeated includes, an empty file, same-basename
files at distinct paths, a missing include with no partial receipt, repeated
invocation, and backing-file edits that preserve path and byte length but alter
the byte identity.

中文：`--stage --file-evidence LOCAL_ROOT` 使用加载器成功读取时保留的字节，输出有序
`SOURCE` 记录（序号、十六进制路径、字节长度、FNV-1a 64 位标识）。该标识用于检测变化，
不是密码学完整性证明；重复包含会分别记录。加载失败时不输出来源记录或成功状态，即使
此前已读取根文件。证据仅涵盖加载器实际消费的本地规则文件；不涉及外部资源、其他/原生
实现是否消费这些字节或规则行为。原有内存 `RULES` 与 `--file-profile` 帧格式保持不变。
使用 `cargo test -p modsec-unit-replay --locked` 可重现仅使用合成输入的正反 KAT；不读取
语料或访问网络。测试覆盖嵌套及重复包含、空文件、不同路径的同名文件、缺失文件无部分
记录、重复调用，以及路径和长度不变但内容变化时身份标识改变。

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

### Explicit source snapshots

Operator replay requires `--source-snapshot FILE`. The JSON document has a `sources` array; each entry carries `category` (`operators`), exact inventory `source` path, `sha256` of the supplied bytes, base64 `bytes_base64`, and the original `case`. Source identifiers are constrained to a single `operators/*.json` relative path and are never opened. Supplied bytes are decoded once, hashed, and parsed from that same in-memory value; the legacy 1-based ordinal (or explicitly named original_ordinal_zero_based inventory position) must resolve to the exact inventory case and supplied case. Missing, duplicate, stale, malformed, or digest-mismatched records produce terminal `source_snapshot_unavailable` rows; unaffected rows continue. The snapshot is evidence of supplied bytes, not proof of upstream provenance. Inputs are local, synthetic benign labels only; this mode does not permit selecting programs or reading arbitrary fixture paths.

## Transformation byte evidence (T-1073)

`replay_transformations.py` now hashes the exact source fixture bytes and records
that SHA-256 separately from the converted input digest. Its actual output bytes
are retained even when output is absent or unusable as an assertion. The
projector validates both source input and expected output using upstream
`unit_test.cc` `json2bin` conversion, requires canonical even-length hex, and
checks the measured output independently. A missing expectation therefore
permits a measured result but makes no equality claim; malformed or indeterminate
expectations remain non-comparable. Synthetic KATs exercise ordinary and escaped
lowercase fruit, empty bytes, unequal output, stale/missing digest, malformed
expectations and strict transport framing. This is focused contract evidence,
not corpus replay, exhaustive transformation coverage, or native compatibility
proof.

The explicit synthetic KAT `python3 -m unittest -v verification.unit-replay.test_replay.ExpectationTests.test_synthetic_main_projection_paired_report_both_modes` checks actual `replay.main` stream and batch output through paired reporting, with the worker call stubbed in memory. It verifies valid typed assertion behavior and retention of observations for missing/null/invalid expectations. It does not execute or validate real producers, worker builds, process behavior, or general upstream compatibility; no suite credit. This KAT also covers malformed numeric (`ret: 2`) and container (`ret: [1]`) expectations: their exact raw values and successful synthetic observations survive projection, while assertion outcomes remain invalid and actual-pair equality remains unavailable. A prior test edit mistakenly expected a nonexistent `raw_ret` field; it was corrected to check the emitted `expected_raw` evidence.

显式合成 KAT `python3 verification/unit-replay/test_replay.py ExpectationTests.test_synthetic_main_projection_paired_report_both_modes` 在内存中 stub worker，验证 `replay.main` 的 stream 和 batch 实际输出经过 paired report。它覆盖畸形数字（`ret: 2`）及容器值（`ret: [1]`）：原始值和成功的合成观测均保留，但断言仍无效，实际配对比较不可用。一次测试修改曾误用不存在的 `raw_ret` 字段，已改为断言实际输出字段 `expected_raw`。本测试不执行或验证真实 producer、worker 构建、进程行为或一般上游兼容性，也不计入测试套件成绩。

### Expectation availability vs. measured actual (T-1893)

Replay keeps fixture assertions separate from adapter reliability. Missing,
null, unsupported-type, and malformed `ret` values yield
`assertion=invalid_expectation` and a specific `assertion_error`; they never
pass the fixture assertion. They do not overwrite `adapter_error`, so a
reliable observed boolean remains available to the paired report. Conversely,
actuals from unavailable or malformed adapter responses remain incomparable.
The targeted in-memory KAT exercises the stream and batch `main` paths with
canned worker responses and the same inert mango equality labels on both sides;
it drives the supplied byte snapshot through the feeder, checks native input
conversion, preserves raw expectations and assertion state in the report, and
checks replay counts. It distinguishes a reliable differing boolean actual
under equally invalid assertions from an absent actual (unavailable, not
`false`). The existing transformation KAT separately preserves empty output
bytes as distinct from absent output. This invalidates prior paired accounting
that treated invalid expectations as adapter errors. It does not invalidate
measured adapter bytes or prove engine compatibility.
No producer process, corpus, or real engine was run; this
verification-only KAT earns no suite or acceptance credit.
### Versioned retained-message observations (T-1938)

`--stage --retain-v1` adds `RETAINV1` records sourced from indexed safe Rust message-byte getters. The default stage output is unchanged. Fields encode transaction ordinal, occurrence position, observer transaction ID, stored rule ID/phase, and optional message/logdata/tag bytes (`-` means unavailable; empty hex means present-empty). For tags, `~` means a present empty vector, distinct from `-`; comma-separated hex entries preserve order, duplicates, and empty tag bytes. `convert_rust` validates occurrence/ID and transaction association and reports bytes separately from display text. It rejects malformed shapes and conflicting IDs; absent rows are never inferred. Targeted synthetic checks: `PYTHONPATH=verification/crs_offline python3 -m unittest verification/crs_offline/test_producer_conversion.py`. Hand-authored converter fixtures are contract tests, not engine evidence or suite credit; the producer stream remains a separate executable KAT.

### 版本化保留消息观测（T-1938）

`--stage --retain-v1` 增加由安全 Rust 消息字节 getter 索引读取的 `RETAINV1` 记录；默认 stage 输出保持不变。字段记录事务序号、出现位置、observer 事务 ID、已存储规则 ID/阶段及可选 message/logdata/tag 字节（`-` 表示不可用，空十六进制表示存在但为空）。标签字段中 `~` 表示存在但为空的向量，与 `-` 不可用不同；逗号分隔的十六进制条目保留顺序、重复项和空标签字节。`convert_rust` 校验出现位置、ID 与事务关联，并将字节与显示文本分开报告；畸形形状和冲突 ID 会被拒绝，缺失记录绝不推断。定向合成检查命令见上文。手写转换器夹具仅验证契约，不是引擎证据或套件成绩；producer 流另由可执行 KAT 验证。
# Fixed retained-fruit measured receipts

The additive opt-in `--stage --retain-v1 --load-receipts-v1` accepts only the fixed retained-fruit `RULES` bytes and its two GET transactions (`/fruit`, `/vegetable`). At the actual `Engine.load` call it checks the supplied bytes against the embedded fixture bytes and records the exact consumed bytes only after load succeeds. The stderr `RUST_RECEIPTS_V1` carries those bytes, one successful load-instance ID, the inline-profile identity derived from the same bytes, the public transaction IDs captured from the actual transactions, and their transaction-owned `rule_engine_mode_setting` / `rule_engine_mode` readbacks. It emits a startup receipt only after both transactions have matching readbacks. The report adapter binds this evidence only when caller-supplied inventory identity and profile declaration agree; the receipt does not assert an external file read or prove equivalence to another engine. Stdout and the default stream/schema are unchanged. KAT: `cargo build --locked -p modsec-unit-replay --bin modsec-unit-replay` followed by `cd verification/crs_offline && python3 -m unittest test_engine_stage_kat.StageKatTests.test_real_rust_producer_to_paired_report test_producer_conversion.ProducerConversionTests.test_rust_startup_receipt_is_measured_and_fail_closed`. This local synthetic control is not suite credit.

### Fixed textual transform actual-byte dispatch

The `transform-<name><TAB><input-hex>` component adapter also dispatches the
public Rust `base64Encode` and `hexDecode` transformations. It returns actual
output bytes as lowercase hex; input framing errors and unsupported names stay
distinct. The focused Rust KAT checks inert `apple` text in both directions,
empty input/output, unsupported dispatch, and malformed hex. Run only this target:
`cargo test --locked -p modsec-unit-replay --bin modsec-unit-replay`.
This is a component known-answer test, not replay of the official inventory or
an engine compatibility claim.
