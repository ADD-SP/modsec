# SETVAR-QUOTED-COMMA-001

类别：语义差异。状态：部分修复；等待独立成对确认。

在修复前提交 `b165a357d308278fba68d2fad32cdace875f05be`（该问题亦存在于 `b81c27fb8c3ecfebc2548f05b2229c2c32609827`），Rust 解析器错误拒绝原生实现接受的单引号 setvar 动作分隔，例如 `setvar:'TX.label=Quince,setvar:TX.after=Pear'`。原生 v3.0.17 接受相邻赋值，并观察到 TX.label 为 `Quince`、after 为 `Pear`。相反，`setvar:'TX.label=Quince,Fig'` 因孤立动作而被拒绝。`msg` 和 `tag` 参数中的逗号不会一概遭拒；原生消息控制中未配对的尾部撇号可观察到。本记录仅涉及已展示的 setvar 动作列表逗号分隔及 message/tag 控制；不推断其他引号或转义行为。

修复：生成的 `action_list` 文法允许以引号开头的 setvar 在逗号处结束；编译阶段移除该动作未配对的开头单引号。其他动作仍使用通常的带引号值文法。回归覆盖相邻 setvar 接受、字面逗号孤立动作拒绝、message/tag 接受，以及既有未加引号撇号行为。历史成对源码、共享夹具摘要、原始修复前/后运行结果、命令、环境及双语记录存档于 artifact `f024930b-e872-4924-9475-5a3e1f00ba26`（agent-3893，34,982 字节）。存档中的修复后候选版本早于本次修正，因此并未独立验证本修正版本。

修正后提交 `22565c13c38161914be78f4e142f776b7d959751` 的本地检查：`cargo test -p modsec --test quoted_setvar_comma --locked`（3 项通过）；`cargo test -p modsec --test setvar_action_case --locked`（2 项通过）；`cargo test -p modsec --lib --locked`（269 项通过）；`cargo test --workspace --locked`（退出码 0）；`cargo clippy --workspace --all-targets --locked -- -D warnings`（退出码 0）；`cargo +nightly fmt --all -- --check`（退出码 0）。首次 workspace 测试发现 `phase1` 中旧的带引号逗号预期；已依据实测分隔行为更新并重新运行 workspace 成功。在精确当前 head `58473785739bd456fb0d1e8098bf0b343407fb50` 的干净锁定构建：`RUSTFLAGS='-D warnings' cargo build --workspace --locked`（job `job-0000000000002624`，退出码 0）。修正版本定向测试再次执行：`cargo test -p modsec --test quoted_setvar_comma --locked`（3 项通过）。以上是作者证据，不是独立确认。修正 head 的 native/Rust 成对比较仍未完成，特别是相邻 setvar 和 message/tag 后续控制及 TX 值回读；旧 artifact 不构成本版本证据。

## 修正 head 成对运行（候选仍失败）

在候选 `c121aa34e25ee61121ebea4545bb6c5531a17e69` 上，成对执行发现一个可观察差异，取代此前尚未验证的相邻 setvar 值结论：对于 `setvar:'TX.label=Quince,setvar:TX.after=Pear'`，未修改的 v3.0.17 公共客户端成功加载并读回 `TX.label=Quince`、`TX.after=Pear'`（保留尾部撇号）；Rust 成功加载但读回 `TX.after=Pear`。因此不得将现有实现视为修复完成。其他夹具结果包括：原生与 Rust 均拒绝孤立的 `...,Quince,Fig` 动作；message/tag 逗号夹具均可加载，原生消息和标签保留逗号值。本证据仅限这些夹具，不推断一般引号/转义行为。

成对复现包 `6c4cc9df-4f6d-4618-a06b-8a1f9fb193bc` 含双方公共可执行客户端源码、共享物理夹具源码及摘要、原始 native/修复前/候选输出、构建与回归日志、版本/环境和精确命令。基线为 `283f8484145e3108a89b9819ba70974e30f0bf80`，候选为上述 SHA。候选定向回归在新增明确的 `Pear'` 读回断言前通过；新增断言现保留此差异并失败。本证据为作者成对结果；修复后的独立确认仍未完成。
