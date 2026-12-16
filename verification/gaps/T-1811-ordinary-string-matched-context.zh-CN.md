# T-1811：普通字符串操作数中的缺失匹配宏

- 类别：语义差异。
- 状态：实现及配对作者复验已加入；固定主线独立复验仍待完成。
- 范围：普通字符串操作符 RHS 操作数中的 `%{MATCHED_VAR}` 和 `%{MATCHED_VAR_NAME}`，包括 TX 值操作数；若没有成功的前置链成员提供上下文，则宏展开为空字节。执行器不得伪造或保留匹配上下文；已有成功且经过转换的链上下文必须继续有效。
- 根因：操作数宏展开将缺失匹配上下文当作运行时 `MissingVariable` 错误，而 v3.0.17 的普通字符串操作数路径会将其展开为空字节。
- 原生证据：参与设计者提供的夹具包 artifact `fccb93fd-ab96-4b82-a2fd-6a9ed59bfc45`，SHA-256 `1fa67a0a4d82fbd440ef6e9d040b3502d470dd21142023826f7fdcba4a2a2a13`。175 份配置包含冻结的 155 个原始用例及 20 个前后缀补充用例，共享本地良性水果输入、原生公开 API 源码、v3.0.17 原始输出及有序宿主/保留消息和 TX 观测。已本地运行 `bash run.sh`、`bash run-supplement.sh`、`python3 summarize.py`、`python3 assert-outcomes.py`，1400 个全新事务及五阶段返回均通过。缺失操作数时，`streq` 仅匹配存在的空值；空 RHS 的 `contains`、`beginsWith` 和 `endsWith` 匹配所有存在值（包括空值），但不匹配不存在的目标。空展开可与前后缀字节组合；phase 1、phase 2 以及补充的 phase 3-5 均有观测。此前独立规则或链中的命中、未命中、空值不会成为操作数上下文。
- 保留初始 Rust 失败证据：将相同的 175 个规则文件和输入文件复制到 `c6ce68c014edaf7f5fddd542d9fc7151c1df1bed` worktree，执行 `cargo test -p modsec --test t1811_string_operand_fixtures --locked`，首次独立 `MATCHED_VAR` 处返回 `State(MissingVariable("MATCHED_VAR"))` 而失败。新实现用相同文件及命令执行 1400 行，并与原生摘要中的消息 ID 和 TX 读回一致。定向回归也检查缺失值与名称、存在空值和不存在值、前后缀组合、宿主消息/logdata 与 TX 回读、phase 2 操作符行为、新事务隔离、先前链上下文，以及成功转换后的链续接不回退。
- 实现：`State::expand_operator_operand_with_request` 接受调用点指定的缺失匹配宏策略。仅字符串操作数 RHS 启用空展开；数值、自定义、正则及其他上下文保留原行为。实际匹配上下文仍来自目标（例如 `TX:fruit` 的空值匹配后，日志仍保留真实变量名和空值）。
- 相邻残余差异单独保留且不在范围内：受保护的 count 操作数（`&TX`/计数操作符）、受保护的 regex 行为、持久集合、自定义操作符，以及 `TX-CHAIN-STRING-OPERAND-001.md` 记录的普通 TX 链上下文。原生拒绝的非法加载用例（字面量空赋值、缺少参数的 `@streq`）属于不同加载行为，不计为事务。
- 当前实现修订的命令：`cargo test -p modsec --test t1811_string_operand_fixtures --locked`（175 配置 × 每项 8 个全新事务，与原生摘要一致），`cargo test -p modsec --test dynamic_string_operands --locked`（17 项通过），`cargo test -p modsec --test tx_chain_operand --locked`（2 项通过），`RUSTFLAGS='-D warnings' cargo build --workspace --locked`，`cargo test --workspace --locked`（包括 175 案例和 doctests），`cargo clippy --workspace --all-targets --locked -- -D warnings`，以及 `cargo +nightly fmt --all -- --check` 均通过。Rust 配对回放比较五阶段结果、有序宿主消息 ID 和六项 TX 快照与原生摘要；定向回归另比较消息/logdata 文本及转换后链续接。没有宣称与完整原生 observations 每个字段逐字节一致。固定主线独立复验和审查仍待完成。
- 未改动 FFI、unsafe、依赖、计数、正则、持久集合或自定义操作符。
