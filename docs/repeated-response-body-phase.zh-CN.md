# 重新求值响应体阶段

`Transaction::process_response_body` 默认仍只运行一次。若宿主有意重复调用原生 v3 阶段入口，可调用 `reprocess_response_body`；它复用事务借用的响应输入和当前事务状态，不会重新附加或修改字节。此选择性接口不表示阶段五具有可重复的终结契约；`process_logging` 保持不变且仍只运行一次。原生重复调用一致性（包括命中/未命中/新事务和后续 TX 读回）仍待验证，见 `verification/gaps/REPEAT-PHASE-LOG-001/REPORT.md`。

运行 `cargo test --locked -p modsec --test extension_regressions phase_call_observer::phase_four_reprocessing_is_opt_in_and_reuses_borrowed_body` 执行针对性 Rust 回归。测试检查默认只执行一次、显式重复调用的 TX 递增及后续阶段五读回，并验证借用的源字节未变。这是 Rust API 回归证据，不是原生兼容性结论。

宿主也可在最终确定前显式调用 `Transaction::evaluate_logging()`。每次调用都会使用保留的借用投影和当前事务状态运行真实的普通阶段五求值器；规则效果和消息不会合成。两次显式求值后再调用一次 `process_logging()`，因此会按顺序运行三次求值器。随后只调用一次 `process_logging()` 最终确定审计资格。求值调用不会选择或发布审计事实，求值和最终确定均不会自动分派到审计 sink。附件在通常处理边界关闭，最终确定后不得重开阶段。阶段观察器逐次报告每次调用，包括状态错误。最终确定后尝试求值会返回类型化的阶段顺序状态错误；先前执行失败仍为终止状态。此 Rust API 调用序列不代表原生重复最终确定行为。
