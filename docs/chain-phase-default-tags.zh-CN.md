# 规则链中的继承默认标签

编译器会先将阶段最终生效的 `SecDefaultAction` 标签应用到每个物理规则成员，再组合成功规则链的消息。由于链标签按叶节点到起始规则的顺序保留，继承标签会按成员重复出现，并保留顺序和重复值。独立规则仍只应用一次阶段默认值。未完成的规则链不会保留链消息。

范围内的复现和完全相同的共享输入位于 `verification/native/chain-phase-default-tags/`。运行 `verification/native/chain-phase-default-tags/reproduce.sh`，使用已安装 ModSecurity v3.0.17 的公开 API 编译客户端，并观察两个本地独立事务。运行 `cargo run --locked -p modsec --example chain_phase_default_tags -- verification/native/chain-phase-default-tags/chain-min.conf` 使用 Rust 公开 API。Gap 记录 `CHAIN-PHASE-DEFAULT-TAGS-001` 保存输入哈希、命令、修复前后 Rust 原始输出及原生输出。

这仅覆盖一个双成员、第 2 阶段的合成水果标签案例，不代表完整兼容性。多个默认值、本地重复标签、声明位置、普通独立规则和无默认值控制、未完成链及其他链形态均须按记录补充回归或独立观测；本文不对未经测量的原生行为作出结论。相邻的 `CHAIN-MESSAGE-METADATA-001` 记录了独立测量的无默认值行为。标签顺序不做归一化。Rust API 结果不意味着与原生 API 形态等价。

同团队参与设计者在任务基线执行的源代码特征测试（并非独立复验）保存在
`verification/native/chain-phase-default-tags/characterization/`，包含 17 组共享配置、客户端、原始输出和命令。测量涵盖双/三成员链、重复或多个默认及本地标签、第 1/2 阶段、默认位置、独立规则/无默认控制、匹配、成员未匹配、运行时不完整前缀及新事务。原始完整 `early.conf` 和 `late.conf` 无法取得；同类位置变体是新构造配置，不冒充原始文件。具体范围、结果和原生/API 观察限制见报告。固定主线上的独立复验仍待完成。
