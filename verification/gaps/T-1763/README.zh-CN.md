# T-1763 配对证据（作者测量）

此处为参与实现者的证据，不是独立验证。参与设计者测得的原生环境与范围见 `REPORT.md` / `REPORT.zh-CN.md`。完整夹具存档包括未修改的 `native.cpp`、精确物理规则文件、顺序输入 `inputs.tsv`、原生输出/重放、来源、许可证和源码声明。作者将原生程序重新构建并使用同一份检入的 `fixtures/exact-public-colon.conf` 和 `inputs.tsv` 运行；Rust 测试通过 `include_str!` 读取这些文件。结果保存在 `author-pair/`。

命令：

```
verification/gaps/T-1763/author-pair/run-native.sh
cargo test --locked -p modsec --test rule_logdata_colon_copy -- --nocapture
```

修复前结果通过将 `state.rs` 和 `evaluate.rs` 恢复为任务初始检出版本执行，之后恢复实现文件。原始命令状态和输出见 `author-pair/rust-exact-public-colon-before.*`。修复前，精确冒号夹具以 `State(MissingVariable("absent"))` 报错。修复后，精确公开命中规则的 `TX.copy = Some([])`；原生和 Rust 均按序保留/投递 917419、917420、917421、917422，前三项 logdata 为空，phase-3 存在性见证命中。未命中时 copy 不存在。Rust 保留记录、事件及观察者读回见 `author-pair/rust-colon-matrix.stdout`；每个小写冒号夹具的原始原生结果也在该目录。

仅使用合成水果标签及 `pass,log` 动作。未使用外部流量、安全策略场景、干预、网络、插桩或探测。已知限制：作者配对仅涵盖这些夹具和调用，不代表完整 ModSecurity 语义或其他无关源码版本。原生回调顺序与保留事件顺序分别报告；不声称跨通道回调时序。大写 `RULE:LOGDATA` 结果单独记录于 `RULE-LOGDATA-SETVAR-TX-001.md`，不得与小写别名修复混为一谈。
