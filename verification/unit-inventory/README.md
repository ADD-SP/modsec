# ModSecurity 3.0.17 operator and transformation unit fixtures

This directory records the immutable upstream fixture inventory used by the
reference-side unit adapter. The authoritative originals are under
`test/test-cases/secrules-language-tests/{operators,transformations}` in the
pinned ModSecurity v3.0.17 source distribution (archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`). Do not
edit, filter, or normalize those source fixtures. `cases.jsonl` is a lossless
JSON-value extraction for convenient case-level inventory; `sources.json`
remains the legacy consumer format. Additional `discovery.json` records
per-root/file/case identity, hashes, relative paths, zero-based ordinals,
original JSON values/types and categorized read/parse/shape failures. Malformed
bytes are base64 retained. A bad file or case does not discard siblings. Root
enumeration errors and unresolved case denominators differ from an empty array.
`source_revision` is explicit metadata and is null if not supplied. This does
not claim complete upstream coverage. Regenerate from the unmodified source:

```sh
python3 verification/unit-inventory/extract.py \
  /opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests \
  --output verification/unit-inventory --source-revision v3.0.17-archive-sha256:f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50
```

Each case retains its original fields, including `input`, `param`, `name`,
`type`, `ret`, and `output` where present; source path and ordinal are added as
inventory metadata, not injected into the upstream expectation. Operators and
transformations are separate categories. The extraction intentionally does not
claim that a Rust implementation has run these cases: replay requires approved
public/component interfaces. Upstream currently has 29 operator fixtures
(3,955 cases) and 35 transformation fixtures (381 cases), 4,336 total.

## Paired terminal streams

`paired_report.py` accepts discovery JSON plus separate native and Rust JSON
streams. Each stream declares its `side`, producer (`modsecurity-unit-test-v1`
or `modsec-unit-replay-v1`), and source digest; rows may attest a distinct
source digest when spanning files. Both sides reuse the strict validators in
`project_outcomes.py`, then matching actual observations/bytes are compared.
Original fixture expectations and producer assertions remain separate; two
failed assertions do not imply equal actuals. Missing siblings, duplicate
identities, orphans and invalid attestations are not successful comparisons.
The report always starts from declared discovered cases, including when either
whole stream is absent or rejected. Additive `accounting` fields report the
case denominator, a one-for-one `declared_case_ledger` (full category/path/ordinal/
digest identity, discovery and pair dispositions, and observations matched by side;
empty observations remain empty when unavailable), unique identities, duplicate declared case rows,
source-case dispositions, paired/unavailable/ambiguous/missing-sibling counts and
unmatched records. Failed discovery sources remain visible as unresolved sources;
unexpected producer rows remain unmatched. A complete ledger is not necessarily
complete pairing.
An optional passive upstream-registration receipt may be supplied with
`--registration receipt.json`. It is distinct from source declaration and
measured observations. Acceptance requires complete provenance (archive,
harness/binary identity, feature flags, invocation and discovery status), an
exact path/SHA-256/original-ordinal entry for every declared position, no
duplicates or orphans, and a consistent aggregate count. Both registered and
explicitly unregistered positions must be enumerated. Any absent, partial or
mismatched evidence makes every registration status `unknown`; it never turns
a missing observation into a registration claim. The receipt is metadata
only; this consumer executes nothing. Existing callers remain unchanged.
The 4,336 extracted source positions versus the 4,329 historical headline
remains unresolved; no seven-omission claim is made.
Capture cases remain unsupported; native noncapture output is tracked in #517.

```sh
python3 verification/unit-inventory/paired_report.py discovery.json native.json rust.json --registration receipt.json -o paired.json
```

Prior extraction evidence establishes source discovery only. Prior project
outcome evidence validates a single Rust stream, not paired native-vs-Rust
behavior. No corpus replay is claimed.

## Synthetic native producer smoke (bounded increment)

Run `python3 verification/unit-inventory/run_paired_smoke.py --output-dir /tmp/fruit-run` for the bounded paired KAT. The output directory retains the exact fixture files, discovery ledger, raw native and Rust process observations, normalized producer streams, and paired report. Raw stdout/stderr are base64-encoded from the original process bytes, so invalid UTF-8 round-trips exactly; decoded text used for framing is not substituted for raw evidence. It creates two ordinary synthetic fruit files (both `fruit.json`, distinct paths), discovers them via `extract.py`, runs the native smoke and the actual public Rust `StringOperator::Contains` producer on those same bytes, and sends both measured streams through `project_outcomes` and `paired_report`. It asserts four bound rows per side, ordinals 0/1 under both paths, and actual-value equality. No official corpus is read. Existing report and unit test entry points are reused.

KAT limits: `fruit_kat.py` covers `contains`, `streq`, and `noMatch` on a small synthetic UTF-8 operator set. `test_paired_transforms.py` includes the focused measured-path KAT `test_measured_fixed_fruit_rows_bind_source_occurrence_and_wire_output`: it runs the actual fixed Rust lowercase/none fruit producer through `paired_report()`, covers equal repeated positions and checks detached output, source-case mutation, and mismatched expected output without promoting an assertion to a measurement. Run it with `python3 -m unittest verification.unit-inventory.test_paired_transforms.PairedTransformTests.test_measured_fixed_fruit_rows_bind_source_occurrence_and_wire_output` (and the whole focused module with `python3 -m unittest verification.unit-inventory.test_paired_transforms`). This uses only the reviewed fixed synthetic fruit smoke; it does not read official fixtures or claim suite/compatibility credit. `test_project_outcomes.py` covers absent, empty, valid, invalid and contradictory expected-byte attestations: unassertable source expectations preserve measured bytes; malformed producer attestations keep raw measured bytes and the source-based measurement comparison separate but mark the row unreliable. Missing measurements and adapter errors remain unavailable. These tool-contract KATs are not full-engine, upstream-corpus, or broad-compatibility evidence.

`test_paired_transforms.py` exercises `replay_entry` with an explicit in-memory lowercase feeder, then passes its replay rows to `paired_report.report` without rewriting provenance. Because the declared fixture has no readable source and replay returns `source_sha256=None`, the report must reject those rows as comparable; no sibling producer is fabricated. The separate fixed-fruit producer KAT above exercises the authenticated observed-output path end-to-end. Run `python3 -m unittest verification/unit-inventory/test_paired_transforms.py verification/unit-inventory/test_paired_report.py`. No subprocess or external fixture is used.

## Immutable synthetic paired KAT

Run `python3 verification/unit-inventory/fruit_kat.py [--output-dir DIR]` for a single-source, two-case `contains` comparison and an omitted-result control. The KAT captures the exact JSON bytes once, then uses those bytes' parsed values and digest for discovery and both local producers. Output evidence preserves raw Rust process bytes (hex), producer rows, discovery and paired/control reports. The control proves ordinal 0 remains comparable while ordinal 1 remains declared but unavailable; it cannot manufacture a positive comparison. This is a narrow adapter conformance check, not an upstream corpus or engine compatibility claim.

## 合成配对 KAT（单一不可变来源）

运行 `python3 verification/unit-inventory/fruit_kat.py [--output-dir DIR]`，执行两个 `contains` 用例及一个缺少结果的控制。脚本仅创建一份合成 JSON 字节流，发现记录及两个本地生产器均绑定该字节流的解析值和摘要。输出目录保存原始 Rust 进程字节（十六进制）、生产器行、发现记录及配对/控制报告。控制断言序号 0 仍可比较，序号 1 仍保留在声明清单中且不可用；缺失结果不得伪造成功。这只是有限的适配器一致性检查，不代表官方语料或完整引擎兼容性。

Legacy replay identity: compact historical inputs retain their versioned source/category/ordinal identity; projected inputs may carry explicit zero-based source ordinals. When using the snapshot-aware form, supply the exact captured source bytes alongside the SHA-256 and projection. Replay authenticates the digest and verifies every projected case at its original position, rejecting duplicate, invalid, mismatched, or unauthenticated positions rather than reindexing. Multiple positions from one snapshot are supported.
# Legacy paired smoke transport note

`run_paired_smoke.py` consumes the existing native four-column UNIT response
(`request-id`, echoed input hex, verdict, payload). It validates ordered
identity, digest, request echo, exact field count and empty operator payload
before constructing a measured row. Invalid transport is recorded as an
adapter failure; only valid unequal observations are disagreements. This
bounded fix does not change `fruit_operator_batch.py`, the producer, or #643.

## Retained projection snapshots

`project_outcomes.project` and `paired_report.report` return recursively detached metadata snapshots. Caller mutation of nested source/expectation records, producer rows, or receipt containers after construction cannot rewrite the retained original claims; ordering and occurrence ordinals remain distinct. Synthetic fruit-label tests cover an unchanged control, explicit versus absent expectations, and post-construction mutation. This is a report-boundary aliasing fix only; it does not alter producer evidence, convert expectations into observations, or validate unmeasured data.

## Fixed-SHA occurrence accounting

See [RECONCILIATION.md](RECONCILIATION.md) for T-2844 fixed-version reruns,
per-occurrence actual/assertion ledgers and the still-unknown original-harness
registration denominator. Historical residual counts are not current evidence.
