# 清单严格来源绑定

`inventory_report.py` 默认仍使用旧路径。受控的实测 Rust 运行可传入 `--strict-rust-source-binding`；API 等价参数为 `report(..., strict_rust_source_binding=True)`。该路径从清单中的来源条目读取 `raw_case` 并调用 `adapt_rust_batch_strict`，要求 `original_record` 完全匹配。它不会把断言提升为观测。缺失来源条目或不匹配的生产者记录，沿用报告现有失败状态，不能作为可用观测。

这是第一阶段的辅助集成，不是实际套件报告，也不构成兼容性结论。它只读取明确传入报告的输入；本变更不运行套件、不添加夹具。严格调用要求生产者记录含 `original_record`；旧格式仍为旧格式，不会被重新标记。缺失的 native 证据仍保持缺失。参见 §5.5：确认差异后须在验证 Gap 记录中保留来源条目、观测结果、复现命令和状态。

建议本地检查：`python3 -m unittest verification/reference-regression/test_inventory_report.py verification/reference-regression/test_stage_projection.py`。
