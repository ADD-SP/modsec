# Prepared unit outcome projection

`project_outcomes.py` is a reporting-only join; it does not execute an engine or
the native reference. It joins discovery case positions to prepared JSONL
operator/transformation records by category, relative source path, and
zero-based ordinal. Original source and outcome objects remain embedded
separately. Missing positions and unmatched side rows are retained; multiple
side rows at a position are marked duplicate. Unresolved discovery records
remain in the ledger and are not manufactured into cases.

An operator row is marked `comparable` only with the exact producer source digest,
producer ID (category/path/zero-based ordinal), typed verdicts, no adapter error,
coherent assertion, and conversions that recompute from the original fixture
input and parameter. The row retains raw and typed expectation, actual observation,
assertion, and conversion bytes. The paired projection separately reports the
fixture expectation and replay assertion; it does not discard measured differences
when both assertions fail. Stale/missing digest,
missing/conflicting conversion evidence, transformations, malformed rows,
and unavailable outcomes cannot pass. When an outcome lacks a digest, an
explicit `--bindings` mapping from its nonempty row `id` to the exact relative
source path is required; it does not establish an ordinal, category, verdict,
or conversion evidence. Operators deliberately do not accept path-only bindings.
Previously captured operator JSONL without the digest/conversion contract is
unreliable and must be regenerated; earlier operator comparisons based on those
rows are invalidated. Transformation comparison semantics remain unchanged.

Input discovery is the nested JSON ledger emitted by `extract.py`: file records
under `files` contain case records under `cases`, whose identity carries the
relative path, digest, and ordinal. The projection retains original file and case
records, including unresolved entries. Example:

```sh
python3 verification/unit-inventory/project_outcomes.py discovery.json \
  verification/unit-replay/results/operators.jsonl \
  verification/unit-replay/results/transformations.jsonl --output projection.json
python3 -m unittest discover -s verification/unit-inventory -p 'test_project_outcomes.py'
```

Synthetic fruit-label KATs use a temporary metadata tree passed through the real
`extract.py` function and cover nested ledger projection, unresolved file/case
records, reordered rows, duplicate labels, missing and
orphan positions, wrong verdict types, stale digest, absent binding, and
conflicting/missing conversion evidence, paired opposite observed verdicts that
both fail their assertions, wrong ordinal, and malformed typed expectation.
This projection is not a rewrite of
VERIF-REF-REGRESSION-001 and claims no broader replay coverage.

Transformation records are validated independently: row ID, category/path/ordinal,
source digest, converted input bytes and SHA-256, conversion marker, original
expected value, expected bytes, measured output bytes, actual-equality boolean,
assertion and adapter status must cohere. Both byte outputs remain available;
equality does not replace the fixture assertion. A reliably measured wrong
output is `comparable` with equality false and assertion failure, not a pass.
Empty bytes differ from missing fields. KATs cover same/different wrong outputs,
empty versus absent, stale hashes, changed identity, malformed expectation,
duplicates and a valid later sibling. Schema/conversion changes invalidate
transformation projections; input-conversion changes also invalidate its hashes
and prior transformation replays, but not operator verdicts. Checked-in legacy
transformation results predate this schema and must be regenerated before join.
# Conversion provenance update

Operator replay rows now include `effective_input_sha256`, computed over the
exact bytes represented by `effective_input_hex`. The projector independently
reconstructs the upstream `unit_test.cc` input conversion and checks both fields;
`param` remains literal UTF-8 and is never passed through that conversion. A
malformed escape with no hexadecimal prefix is unresolved, not guessed. Empty
input is valid evidence only as the present empty hex string plus SHA-256 of the
empty byte sequence; absence is not equivalent. Older replay rows without this
digest are not comparable under the tightened contract and must be regenerated
before using them as conversion evidence. This does not change observed Rust
operator verdicts or claim that those verdicts match upstream.

## 使用说明（中文）

Operator 回放行新增 `effective_input_sha256`，对 `effective_input_hex` 所表示
的精确字节计算。投影器独立重建上游 `unit_test.cc` 输入转换并核对两个字段；
`param` 保持字面 UTF-8，不执行该转换。没有十六进制前缀的畸形转义属于未解决，
不得猜测。空输入只有在字段明确存在、hex 为空字符串且 SHA-256 为零字节摘要时才是
有效证据；缺失不等于空值。缺少此摘要的旧回放行不满足新的可比较契约，须重新生成后
才能用作转换证据。这不改变已观察到的 Rust operator verdict，也不宣称其与上游一致。

`declaration_view(discovery, outcomes=(), bindings=None)` is the reusable Python
view used by paired reporting. It preserves explicit sparse ordinals and the
captured file digest for known array positions, including unsupported siblings;
unknown-cardinality files remain unresolved file records, not invented cases.
Its denominator summary distinguishes measured-valid positions from
assertion-valid expectations. Synthetic KATs do not read official fixture data.

`declaration_view(discovery, outcomes=(), bindings=None)` 是配对报告复用的声明视图。
它保留稀疏显式序号及已知数组位置的原始文件摘要（包括不支持的兄弟元素）；
元素数量未知的文件仍作为未解析文件，不会推造用例。分母摘要分别统计测量有效性
和预期断言有效性。合成 KAT 不读取官方夹具数据。

### Transformation expectation denominator correction

For transformation rows, `expected_assertion_valid` is computed only from the
immutable declared source (`output` present and deterministically convertible).
Producer-echo agreement is recorded separately as `producer_assertion_valid`;
it cannot promote missing or malformed source expectations. Independently
authenticated measured bytes remain available for paired comparison, including
when the expectation is absent or malformed. The earlier transformation
assertability denominator observations from the pre-fix projection are
invalidated; regenerate those projection summaries before reuse. Historical
paired actual comparisons are not invalidated solely by this accounting fix.

针对转换记录，`expected_assertion_valid` 仅根据不可变的源声明计算（存在 `output`
且可确定转换）。生产端回显的一致性另记为 `producer_assertion_valid`，不能把缺失或
畸形的源预期升级为可断言。独立认证的测量字节仍可用于配对比较，即使预期缺失或
畸形。修复前投影产生的转换可断言分母证据失效；复用前须重新生成投影摘要。此账目
修复本身不使历史配对实际值比较失效。
