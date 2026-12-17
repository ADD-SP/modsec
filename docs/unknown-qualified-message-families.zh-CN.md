# 未知的带限定符消息变量族

普通保留的 `msg` 模板在规则加载时拒绝未注册的变量族，包括裸引用（`%{NECTAR1972}`）、冒号限定（`%{NECTAR1972:leaf}`）和点号限定（`%{NECTAR1972.leaf}`）。这与公开对照 #972 评论 7782014056 中未修改的 ModSecurity v3.0.17 安装版本所观察到的加载阶段一致。内置变量族、已知变量族中不存在的成员，以及通过 `EngineConfig` 注册的变量仍可加载；注册 provider 在执行时解析。此校验针对保留消息模板，不影响无关动作赋值。

回归测试位于 `crates/modsec/tests/duration_text_admission.rs`；注册 keyed provider 的运行时行为也由 `registered_variable_logdata` 覆盖。定向复现命令：`cargo test --locked -p modsec --test duration_text_admission` 和 `cargo test --locked -p modsec --test extension_regressions registered_variable_logdata::`。

实测范围为加载准入和 Rust 注册 provider 控制用例。修复前反例的 native 原始观测及完整源码、夹具、命令附录保存在公开 PR #972 评论 7782014056；其中记录安装版 v3.0.17 拒绝两种限定写法，而当时 Rust 版本接受并在后续阶段失败。本变更不声称已重新运行修复后的 native 对照，也不声称覆盖更广兼容性范围。
