# T-1811：普通字符串操作数中的缺失匹配宏

- 类别：语义差异。
- 状态：实现及定向回归已加入；固定主线独立复验待完成。
- 范围：普通字符串操作符 RHS 操作数中的 `%{MATCHED_VAR}` 和 `%{MATCHED_VAR_NAME}`，包括 TX 值操作数；若没有成功的前置链成员提供上下文，则宏展开为空字节。执行器不得伪造或保留匹配上下文；已有成功且经过转换的链上下文必须继续有效。
- 根因：操作数宏展开将缺失匹配上下文当作运行时 `MissingVariable` 错误，而 v3.0.17 的普通字符串操作数路径会将其展开为空字节。
- 原生证据：参与设计者提供的夹具包 artifact `449c8b7d-9736-414b-b84f-e6eef275b950`，SHA-256 `a4fe210aa9fd95b86ffa37bea95b861643dae38fb85332af3744cac33ce06917`。包含 155 份配置、共享的本地良性水果输入、原生公开 API 源码、v3.0.17 原始输出，以及有序宿主/保留消息和 TX 观测。已在本地执行 `bash run.sh`；八行请求分别创建全新事务。缺失操作数时，`streq` 仅匹配存在的空值；空 RHS 的 `contains`、`beginsWith` 和 `endsWith` 匹配所有存在值（包括空值），但不匹配不存在的目标。空展开可与前后缀字节组合。phase 1 和 phase 2 行为一致。此前独立规则或链中的命中、未命中、空值不会成为操作数上下文。
- 保留初始 Rust 失败证据：修改前，`cargo test -p modsec --test dynamic_string_operands --locked` 对新增的 `absent_matched_operand_reference_expands_empty` 预期失败，因为执行返回 MissingVariable；旧回归也预期独立/单独场景报错。修改后此目标通过。定向回归检查缺失值与名称、存在空值和不存在值、前后缀组合、宿主消息/logdata 与 TX 回读、phase 2 操作符行为、新事务隔离、先前链上下文，以及成功转换后的链续接不回退。
- 实现：`State::expand_operator_operand_with_request` 接受调用点指定的缺失匹配宏策略。仅字符串操作数 RHS 启用空展开；数值、自定义、正则及其他上下文保留原行为。实际匹配上下文仍来自目标（例如 `TX:fruit` 的空值匹配后，日志仍保留真实变量名和空值）。
- 相邻残余差异单独保留且不在范围内：受保护的 count 操作数（`&TX`/计数操作符）、受保护的 regex 行为、持久集合、自定义操作符，以及 `TX-CHAIN-STRING-OPERAND-001.md` 记录的普通 TX 链上下文。原生拒绝的非法加载用例（字面量空赋值、缺少参数的 `@streq`）属于不同加载行为，不计为事务。
- 当前实现修订的命令：`cargo test -p modsec --test dynamic_string_operands --locked`（17 项通过），`cargo test -p modsec --test tx_chain_operand --locked`（2 项通过）。发布前仍须完成配对 Rust 复验、干净锁定构建、工作区回归、Clippy 和 nightly 格式检查。
- 未改动 FFI、unsafe、依赖、计数、正则、持久集合或自定义操作符。
