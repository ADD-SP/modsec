# 未知的带限定符消息变量族

普通保留的 `msg` 模板在规则加载时拒绝未注册的变量族，包括裸引用（`%{NECTAR1972}`）、冒号限定（`%{NECTAR1972:leaf}`）和点号限定（`%{NECTAR1972.leaf}`）。这与公开对照 #972 评论 7782014056 中未修改的 ModSecurity v3.0.17 安装版本所观察到的加载阶段一致。内置变量族、已知变量族中不存在的成员，以及通过 `EngineConfig` 注册的变量仍可加载；注册 provider 在执行时解析。此校验针对保留消息模板，不影响无关动作赋值。

回归源码位于 `crates/modsec/tests/load_syntax/duration_text_admission.rs`，经 `configuration_loading::load_syntax` 纳入 `rule_origin` 集成测试二进制。定向复现：`cargo test --locked -p modsec --test rule_origin load_syntax::duration_text_admission::unknown_qualified_message_families_fail_at_load_without_rejecting_registered_keys -- --exact` 和 `cargo test --locked -p modsec --test extension_regressions registered_variable_logdata::`。

实测范围为加载准入和 Rust 注册 provider 控制用例。修复前反例的 native 原始观测及完整源码、夹具、命令附录保存在公开 PR #972 评论 7782014056；其中记录安装版 v3.0.17 拒绝两种限定写法，而当时 Rust 版本接受并在后续阶段失败。本变更不声称已重新运行修复后的 native 对照，也不声称覆盖更广兼容性范围。
