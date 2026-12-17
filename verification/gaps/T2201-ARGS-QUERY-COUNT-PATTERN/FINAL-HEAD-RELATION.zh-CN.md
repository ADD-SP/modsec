# 最终提交关系与检查结果

- 最终发布生产提交：`7e96c4d2d7ab369e5bfec688346fadba6211a670`。
- Designer 元数据修正后的源码比较提交：`6e00315210c26c17456fa6aae3f47fc9fd337369`。
- 记录命令 `git diff --ignore-all-space --exit-code 6e00315210c26c17456fa6aae3f47fc9fd337369 7e96c4d2d7ab369e5bfec688346fadba6211a670 -- crates/modsec/src/evaluate.rs` 退出码为 0。原始空白差异为 7 行增、7 行删，仅为 `.then` 闭包的 rustfmt 缩进；生产代码行为和测试文件均无语义差异。**不声称 Designer 在 7e96c4d 上执行了交互测量。** 该源码关系支持复用 6e00315 对应的生产行为观测；最终 head 的格式检查单独记录。

## 生产检查（分别记录）

| 命令 | 修订版 | 范围/结果 |
|---|---|---|
| `cargo test -p modsec --test request_count` | `6e00315210c26c17456fa6aae3f47fc9fd337369` | 27 项通过，包括模式计数元数据断言。 |
| `cargo test -p modsec --lib` | `6e00315210c26c17456fa6aae3f47fc9fd337369` | 278 项通过。 |
| `cargo test --workspace --locked` | `6e00315210c26c17456fa6aae3f47fc9fd337369` | 在继承的 `-p modsec --test target_update` 回归失败：`message_named_args_target_retains_added_candidate_metadata`；实际值 `ARGS_GET:original=apple`，预期 `ARGS:added=apple`。Workspace 在此失败停止，后续目标未运行。本变更未修改该测试或 ById 生产路径。 |
| `cargo clippy -p modsec --all-targets -- -D warnings` | `6e00315210c26c17456fa6aae3f47fc9fd337369` | 通过。 |
| `cargo +nightly fmt --all -- --check` | `7e96c4d2d7ab369e5bfec688346fadba6211a670` | 通过。 |

6e00315 的配对 Designer 报告及源码/原始数据保存在 `METADATA-AFTER-REPORT.md`、`metadata-after/` 和清单文件中。报告显示两个 GET 模式夹具各有 26/26 条完整有序观测与保留的原生输出相同，含 `regex(...)` 元数据和第二阶段 TX 回读。这是参与实现者证据，并非独立验证。不声称历史 BEFORE/AFTER 之间物理 inode 连续。继承的 workspace 回归仍失败，因此未请求合并。
