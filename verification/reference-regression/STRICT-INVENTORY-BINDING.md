# Strict inventory source binding

`inventory_report.py` retains its legacy default. For controlled measured Rust runs, pass `--strict-rust-source-binding`; `report(..., strict_rust_source_binding=True)` is the equivalent API. The path takes `raw_case` from the inventory occurrence and invokes `adapt_rust_batch_strict`, which requires an exact `original_record` match. It does not promote assertions into observations. Missing source cases and mismatched producer rows remain unavailable through the report's existing failure disposition.

This is a supporting Phase 1 integration, not a real-suite report or compatibility claim. It reads only inputs explicitly supplied to the report; this change runs no suite and adds no fixture. Strict invocation requires producer records carrying `original_record`; legacy rows remain legacy and are not relabelled. Missing native evidence remains missing. See §5.5: a confirmed discrepancy must retain its source occurrence, observed outputs, reproduction command and status in the verification gap record.

From a clean checkout, build the measured Rust producer before running the
caller tests (the KATs inspect and bind the resulting executable):

```sh
cargo build --locked -p modsec-reference-regression-replay
python3 -m unittest verification/reference-regression/test_inventory_report.py verification/reference-regression/test_stage_projection.py
```

The Python command alone is not a clean-checkout recipe: it does not build the
producer binary. Tests also require the local native runtime inputs used by
the existing reference-regression harness; this document does not install or
fetch them. These commands execute only fixed synthetic fruit KATs and do not
run suite fixtures.

## Observable strict-mode disposition

The public `report` caller records a rejected strict source binding as
`invalid_binding_or_evidence` (with the adapter's reason), rather than as a
comparison, pass, or assertion result. In particular, a legacy Rust row that
lacks `original_record` is not upgraded: strict mode refuses it. The default
legacy call remains unchanged. A missing native row cannot yield a paired
comparison. These dispositions describe report availability, not engine
behavior. Synthetic positive/negative evidence belongs in the caller's focused
KATs; no suite fixture is read or executed here.

## Observable strict-mode disposition (中文)

公开 `report` 调用方会将严格源绑定拒绝记录为
`invalid_binding_or_evidence`（并保留适配器原因），而不是比较、通过或断言结果。
尤其是缺少 `original_record` 的旧版 Rust 行不会被升级：严格模式会拒绝它。
默认旧模式保持不变。缺少 native 行时不会生成配对比较。这些状态表示报告证据的可用性，
不代表引擎行为。本范围不读取或执行套件夹具。
