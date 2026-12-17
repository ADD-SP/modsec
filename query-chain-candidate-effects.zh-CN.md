# 查询链成员的候选值效果（FAST，实测范围）

本文记录普通正向 `ARGS_GET:fruit` 链成员的一项有限兼容性观察，不代表其他选择器、负向操作符、`multiMatch`、转换后的捕获、自定义/持久化动作或一般捕获时序。

## 结果

对于重复参数 `fruit=pears&fruit=plums`，带锚定捕获的 pass/log 链规则会观察到两个匹配候选。基线 Rust 实现仅产生一次标量递增，并仅用 `plums` 赋值；未修改的 ModSecurity 3.0.17 参考实现产生两次递增，并按出现顺序反向追加两个捕获值（`seed-plums-pears`）。子规则只执行一次，取得与首个处理匹配对应的捕获值（`pears`）；后续子规则不匹配也不会撤销先前可观察到的候选效果。无匹配时保留初始值。回归还检查开启请求体访问时的第二阶段可见性、已保留消息不变及事务隔离。

原生实现与基线 Rust 的 BEFORE 测量及可检查的复现输入、客户端、命令、版本记录和原始未修改输出见 [`verification/gaps/T2079-query-chain-candidate-effects/evidence/`](verification/gaps/T2079-query-chain-candidate-effects/evidence/)。该材料来自参与设计的成员，并非独立审查。实现提交新增共享集成测试模块 `crates/modsec/tests/chained_rules/query_candidate_effects.rs`。

## 复现与边界

`evidence/reproduce.sh` 接受仓库路径和证据目录，临时构建记录的基线 Rust 客户端及针对已安装 `pkg-config modsecurity` 的 C++ 客户端，并使用相同夹具路径和有序输入运行两端。版本、确切命令、SHA-256、原始输出说明及局限见 `evidence/REPORT.md`。当前版本的 AFTER 对照另行记录于 PR/证据更新；不得将 BEFORE 测量误作修复后确认。

仅使用合成的无害水果标签。未使用真实策略、语料、流量、干预 API、插桩、安全或漏洞测试。实现不涉及 FFI、unsafe 代码或依赖变更。
