# 重新求值响应体阶段

`Transaction::process_response_body` 默认仍只运行一次。若宿主有意重复调用原生 v3 阶段入口，可调用 `reprocess_response_body`；它复用事务借用的响应输入和当前事务状态，不会重新附加或修改字节。此选择性接口不表示阶段五具有可重复的终结契约；`process_logging` 保持不变且仍只运行一次。原生重复调用一致性（包括命中/未命中/新事务和后续 TX 读回）仍待验证，见 `verification/gaps/REPEAT-PHASE-LOG-001/REPORT.md`。

运行 `cargo test --locked -p modsec --test phase_call_observer` 执行针对性 Rust 回归。测试检查默认只执行一次、显式重复调用的 TX 递增及后续阶段五读回，并验证借用的源字节未变。这是 Rust API 回归证据，不是原生兼容性结论。

宿主也可在最终确定前显式调用 `Transaction::evaluate_logging()`。每次调用都会使用保留的借用投影和事务状态执行普通阶段五规则；随后只调用一次 `process_logging()` 最终确定审计资格。求值调用不会发布审计事实。附件在通常处理边界关闭，最终确定后不得重开阶段。观察器逐次报告调用；先前执行失败仍为终止状态。此 Rust API 调用序列不代表原生重复最终确定行为。
