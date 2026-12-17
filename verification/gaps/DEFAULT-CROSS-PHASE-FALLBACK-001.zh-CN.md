# DEFAULT-CROSS-PHASE-FALLBACK-001

- 类别：语义差异；状态：已在集成变更中修复，并针对最小用例与未修改的已安装 v3.0.17 成对对照。
- 范围：仅 phase 1 的 SecDefaultAction 提供转换时，显式 phase 2 普通 SecRule 的转换选择。
- 来源：公开 issue #934，评论 7777725335；复现关联提交 `c1cf2c5da29f114ba5bfc58114d4d85ac825e2ee`。
- 预期/原生观测：phase 1 默认转换不会隐式转换 phase 2 普通规则。
- Rust 原观测：即使显式选择 phase 2，仍追加 phase 1 转换作为回退。
- 回归：`crates/modsec/tests/default_transform_phase_selection.rs`，规则 ID 188201/188202。无本地转换时 `pAtCh` 不匹配小写 `patch`；phase 2 本地 `t:lowercase` 规则匹配。测试也确认 phase 1 不执行。
- 根因/修复：移除未来转换选择中的 phase 1 回退；保留精确阶段槽与局部转换。
- 成对证据：`verification/gaps/DEFAULT-CROSS-PHASE-FALLBACK-001/` 保存共享的 `rules.conf`、`input.txt`、Rust 公共 API 回归、C++ 公共 API 客户端、命令、版本和原生输出。两端读取同一物理规则与输入文件。已安装原生版本为 v3.0.17；`/opt/modsecurity-v3.0.17.tar.gz` 的 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。两端在请求头阶段均无匹配，请求体阶段仅本地转换规则 188202 匹配；188201 不匹配。
- 回归命令：`cargo test -p modsec --test default_transform_phase_selection --locked`。相关 Rust 回归：`late_default`（前置普通规则、显式 phase 2 不泄漏、缺少默认的错误及本地重置）、`implicit_phase_default_transform`（隐式调度、链控制及声明前后物理夹具）、`default_action_crs`、`phase1` 和 `action_update`。
- 范围/限制：成对用例覆盖报告的普通显式阶段跨阶段回退及仅本地转换控制。更广变体由所列 Rust 回归覆盖；本次不声称每个变体均有原生对照，也不声称广泛兼容性。`native-log.txt` 中非确定性原生唯一 ID 不作比较；稳定输出保留可观察规则 ID 与阶段边界。
- §6.4：未新增或修改项目自有 unsafe 对象。
- §6.4：未新增或修改项目自有 unsafe 对象。
