# DEFAULT-CROSS-PHASE-FALLBACK-001

- 类别：语义差异；状态：本次修复，仍待独立原生实现确认。
- 范围：仅 phase 1 的 SecDefaultAction 提供转换时，显式 phase 2 普通 SecRule 的转换选择。
- 来源：公开 issue #934，评论 7777725335；复现关联提交 `c1cf2c5da29f114ba5bfc58114d4d85ac825e2ee`。
- 预期/原生观测：phase 1 默认转换不会隐式转换 phase 2 普通规则。
- Rust 原观测：即使显式选择 phase 2，仍追加 phase 1 转换作为回退。
- 回归：`crates/modsec/tests/default_transform_phase_selection.rs`，规则 ID 188201/188202。无本地转换时 `pAtCh` 不匹配小写 `patch`；phase 2 本地 `t:lowercase` 规则匹配。测试也确认 phase 1 不执行。
- 根因/修复：移除未来转换选择中的 phase 1 回退；保留精确阶段槽与局部转换。
- 验证：`cargo test -p modsec --test default_transform_phase_selection --locked`；相关既有测试 `implicit_phase_default_transform`、`tx_transformations`、`ordinary_transformations`。
- 限制：成对原生 v3.0.17 观测及完整场景矩阵仍待独立记录；不声称差分验证已完成。
- §6.4：未新增或修改项目自有 unsafe 对象。
