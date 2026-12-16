# RULE-MSG-READBACK-001：已声明 RULE:msg 读回时缺失 TX 的处理

- 类别：语义差异；状态：PR #831 已修复，等待独立验证。
- 范围：当前规则声明了含缺失 TX 引用的消息时，setvar RHS 中的 `%{RULE:msg}` 读回。仅限此读回展开；不改变 RULE 元数据声明语义，也不影响无关的强类型或未知变量错误。
- 发现版本：`0acdfbdfdde1b8d40b93e702baa5019db800317f`（上游残余 #820，评论 7759771969）。修复版本：`ab9403d92fbe29c100310429c71d58c6bd4851bb`。
- 同一物理配置：`fruit.conf`，由两个公开 API 客户端原样读取。原版客户端 `native.cpp` 使用未修改的 ModSecurity 3.0.17 C++ 公共 API；Rust 客户端 `crates/modsec/examples/t1445_measure.rs` 使用公开的 `Engine`、规则集和 `Transaction` API。

## 复现命令

仓库根目录执行，环境需在 `/usr/local` 安装 v3.0.17：

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 verification/gaps/RULE-MSG-READBACK-001/native.cpp -o /tmp/rule-msg-readback-native $(pkg-config --cflags --libs modsecurity)
/tmp/rule-msg-readback-native verification/gaps/RULE-MSG-READBACK-001/fruit.conf
cargo run --locked -p modsec --example t1445_measure -- verification/gaps/RULE-MSG-READBACK-001/fruit.conf
cargo test --locked -p modsec --test setvar_destination_macro rule_message_readback
```

输入仅在本机运行：合成 fruit、apple、pear 标签及 loopback 事务元数据；不发送网络流量。

## 实测结果、覆盖范围

未修改的原版与 Rust 修复版均成功加载相同文件。GET 时均产生 159601/159602，消息分别为 `fruit-` 与 `read=fruit-`；POST 时 159603 消息为空。Rust 返回 `Ok(Continue)`。修复前 Rust（父版本 `ab9403d^`）在 GET 和 POST 均为 `Err(State(MissingVariable("absent")))`。原始输出保存在 `native.raw.txt`、`rust.raw.txt` 和 `prechange-rust.raw.txt`。原版输出另含日志回调提示及唯一 ID，比较语义值而非时间/ID 文本。

永久回归 `rule_message_readback_projects_missing_tx_as_empty_without_losing_presence` 验证缺失 TX 展开为空、固定后缀保留（`fruit-`）、setvar 保存值且后续规则能读到；并覆盖已存在的空消息、未声明消息区分，以及相邻测试中的非空/字面量控制、logdata、后续更新、无匹配、新事务和错误路径。

尝试将空消息 `@exists` 检查加入同一配置时，Rust 因该算子尚不支持而拒绝加载，因此从共享对照配置移除；不宣称该边界与原版一致。空值/存在与未声明的差异由 Rust 集成测试覆盖。此为明确范围限制。

## 局限及后续

本记录不代表完整 ModSecurity 兼容性。范围仅为单项读回展开及控制。独立 §5.1 审查/复验待完成；其他 RULE 元数据行为以及无关 parser/empty-literal 情形不在本修复范围。保留本证据和永久回归。
