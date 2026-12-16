# RULE-MSG-DIRECT-001：动态当前规则消息谓词

**状态：** 已修复直接谓词；普通 `setvar` RHS 展开仍不支持，另行跟踪。本项不改变 tag 更新行为或外部日志。

## 复现与证据

未修改的 ModSecurity 3.0.17 安装与 Rust 引擎使用同一个物理文件 `RULE-MSG-DIRECT-001/fruit.conf`。原生客户端是仓库中的 C++17 公共 API 客户端；Rust 客户端是 `crates/modsec/examples/t1445_measure.rs`。原生端通过 `pkg-config modsecurity` 构建；Rust 端使用锁定的工作区依赖。

```sh
c++ -std=c++17 verification/gaps/RULE-MSG-DIRECT-001/native.cpp \
  -o /tmp/t1445-native $(pkg-config --cflags --libs modsecurity)
/tmp/t1445-native verification/gaps/RULE-MSG-DIRECT-001/fruit.conf
cargo run --locked -p modsec --example t1445_measure -- \
  verification/gaps/RULE-MSG-DIRECT-001/fruit.conf
cargo test --locked -p modsec --test rule_msg
```

`prechange-*.raw.txt` 是参与者保存的原始输出（基线源码版本 91d51f6e）；`native.raw.txt` 和 `rust.raw.txt` 是本工作区在修改后使用两个公共 API 客户端重新运行所得。唯一规范化后的输出差异是原生引擎与 Rust 的请求头阶段返回表示不同（`connection=1 uri=1 headers=1` 与 `Ok(Continue)`）；四个 GET/POST 事务中的消息顺序、标识、展开后的 message/logdata 一致。原生输出来自引擎日志回调，Rust 输出来自 `Transaction::messages()`；未增加插桩。

夹具覆盖 TX-backed 当前消息及操作数（144520/144521）、字面量当前消息（144523）、TX-backed 当前 logdata 对照（144522）、字面量 logdata 对照（144524）、缺失 TX 宏（GET 时为 `fruit-`）及新事务。`RULE:msg` 从当前求值规则声明的 message 模板按当下 TX 状态解析；不会选取前一规则的消息作为当前元数据。成对的修改前输出显示差异（Rust 未产生 144520/144521，而原生端命中）；修改后输出与原生端一致。参与者更完整的原始矩阵（包括 nolog、缺失元数据、先前规则元数据和写入顺序）保存在来源 artifact `0c83e0d6-87e2-4b1c-9f8e-fd682bfc2879`；本 PR 的直接规则范围由此夹具覆盖。本 PR 不实现也不声称支持 `%{RULE:msg}` / `%{RULE:logdata}` 的 `setvar` RHS。

永久集成测试还保留缺失 message 行为、selector 大小写不敏感、不可见前一规则消息及字面量命中控制。`RULE:logdata` 仅作对照，本次不修改。
