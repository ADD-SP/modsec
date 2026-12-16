# Literal GLOBAL count unconditional-match evidence / 字面 GLOBAL 计数 unconditionalMatch 证据

This is an offline, in-process comparison for the literal `&GLOBAL:name` count family only. It uses synthetic fruit labels, pass/log actions, and no real or identifying data. No persistence backend, clock, session, intervention, or live traffic is involved.

本证据仅比较字面量 `&GLOBAL:name` 计数族，采用离线进程内测试、合成果实标签及 pass/log 动作，不含真实或可识别数据。不涉及持久化后端、时钟、会话、干预或在线流量。

## Shared minimal inputs / 共用最小输入

The native v3.0.17 consumer and configuration are `client.cpp`, `minimal.conf`, and `minimal-inputs.txt`; captured unmodified native output is `minimal.raw`. The original author form is also preserved (`original.conf`, `original-inputs.txt`, `original.raw`). The same rule text and URI fixtures are consumed by the Rust integration tests in `crates/modsec/tests/global_unconditional_count.rs` (the Rust test harness models the same absent, empty and populated namespace states directly).

原生 v3.0.17 消费程序与配置为 `client.cpp`、`minimal.conf` 和 `minimal-inputs.txt`；未修改原生实现的输出保存在 `minimal.raw`。作者原始规则形式也已保留。相同规则及 URI 输入由 Rust 集成测试消费；Rust harness 直接构造相同的缺失、空值及已填充命名空间状态。

## Reproduction / 复现

In the Appendix A environment, run `./reproduce.sh` for native v3.0.17. It compiles the unchanged public-API C++ client against `pkg-config modsecurity`, runs the original/minimal and boundary configurations, and captures stdout/stderr. Recorded source version: public ModSecurity v3.0.17. Rust command from the repository root: `cargo test -p modsec --test global_unconditional_count --locked` (stable Rust; workspace Cargo.lock). The executable native reproduction is environment-specific; Rust assertions permanently cover matching, count effects, two names, rebind, numeric controls, and unsupported TX count.

在附录 A 环境运行 `./reproduce.sh` 复现原生 v3.0.17。它以 `pkg-config modsecurity` 编译未修改的公开 API C++ 客户端，并运行原始、最小及边界配置，保存标准输出和错误。Rust 命令：`cargo test -p modsec --test global_unconditional_count --locked`（stable Rust，使用工作区 Cargo.lock）。原生复现依赖指定环境；Rust 永久断言覆盖匹配、计数效果、双名称、重新绑定、数字控制及不支持的 TX 计数。

## Observable result / 可观察结果

Native raw outputs show unconditional matching for absent count 0 and present-empty/populated count 1; copied decimal values and retained message label/data follow those counts. Rebinding to a fresh namespace restores count 0. Numeric `@eq 0/1` controls agree, `@eq 2` does not match. Additional general text controls consume the decimal count, not the scalar label. Rust behavior and boundary tests pass; raw native outputs are retained alongside each configuration.

原生原始输出显示：缺失时计数为 0、显式空值及已填充值计数为 1，unconditionalMatch 均匹配；复制的十进制值及保留消息标签/数据反映该计数。重新绑定到新命名空间后计数恢复为 0。数字 `@eq 0/1` 控制一致，`@eq 2` 不匹配。额外通用文本控制消费十进制计数而非标量标签。Rust 行为和边界测试通过；每个配置均附原始原生输出。

Raw native outputs are observations, not an independent Rust verification claim. No other count family is asserted supported.
