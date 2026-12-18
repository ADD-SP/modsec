# T2840 集成后续

代码和测试版本：`6b0e784991e99ad40ef956d3803de1182ca9c1bc`。
已集成主线 `dc536386006fdfc4109e6bc54229b15a894605eb`，包含 T2839/#1374。
实际冲突涉及 redirect 求值、表示注释和双语文档。普通 redirect 继续展开受支持的
事务、匹配值和规则元数据宏，并在 NUL 处截断返回文本。更新 redirect 保留
T2839 的有界请求宏及非 UTF-8 强类型错误。两条路径均不解析或访问目标。

合并后的 `expand` 标志选择更新路径，不表示普通 redirect 不展开。
SecRule 和 SecAction 的普通构造器都选择普通路径。永久 action-update 测试
已加入声明 drop、绝对 redirect 以及被更新 redirect 覆盖的普通 TX 宏 redirect。

## 分项检查结果

继承 Cargo 配置、锁定依赖、官方输入不变。无 RUSTFLAGS 覆盖、插桩或外部流量。

| 命令 | 配置与范围 | 结果 |
|---|---|---|
| `cargo test -p modsec --test message_logging redirect_host_outcome --locked` | 热缓存受影响测试 | 10 项通过 |
| `cargo test -p modsec --test target_update action_update --locked` | 热缓存受影响测试 | 54 项通过 |
| `cargo build -p modsec --locked` | 无预热、无共享 sccache 的干净容器，检出上述精确版本 | 通过；artifact 973832fc-3aa7-405a-86fd-2eb47c88a771 |
| `cargo test --workspace --locked` | 集成版本，完整工作区回归，含 §2.1 | 通过；job-0000000000004952；artifact c672eaa0-38df-4c2a-82cd-5a83c678f1de |
| `cargo clippy -p modsec --all-targets --locked -- -D warnings` | 受影响 crate 全部目标 | 通过；同一 job；artifact 4f43ad37-8741-4697-87f4-bcef36700ffe |
| `cargo +nightly fmt --all -- --check` | 工作区 | 通过；同一 job；artifact 966f0716-e69e-4f09-b73f-2f0b8a8c1f35 |

README 的原生构建和固定矩阵命令现执行 69 例，包括 18 个普通/SecAction 声明
与 pass/allow/redirect 更新的组合。全部 69 例的加载及干预、状态码、目标投影
与安装的原版 v3.0.17 公开 API 相同。原始输入、命令、源码哈希和输出见
`evidence/integrated-host-results.json`（另存 artifact
17224a0b-4f02-48ed-8507-8df7bea6c649）。
先前原始成对证据对未改动的普通路径仍有效；矩阵也重复了这些原始规则文本。
这不代替完整原始事务，也未判定其全部断言。

首次集成构建发现 SecAction 构造器缺少标志；在上述成功检查前已修复。
没有弱化测试预期。

## Review 和 Safety 回应

Review 6407096945 对前一版本未发现有界阻塞问题，但不是本次集成的结论。
Safety 评论 7834811182 明确不是完整放行。间接 detector 和 GeoDatabase 路径
需要独立的当前 head 报告：安全 detector 包装和桥接，以及 GeoDatabase 的 lookup、
析构、Send/Sync 和事务 lookup。此处未改变 unsafe 对象、ABI、契约或依赖。
普通宏展开读取已填充的 GEO 值，不打开数据库。新增 redirect 准入可使已有
操作符组合能够加载。作者回归通过不能代替独立安全验证，由 Driver 路由请求。

原始 redirect 的消息和 debug 差异仍保存在 README 与开放的 Gap 中。
不声称完整兼容，也不自行关闭 Gap。
