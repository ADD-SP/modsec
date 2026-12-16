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

## T-1668 配对别名补充

参与者配对运行完整材料保存在 `../RULE-MSG-RETAINED-LOGDATA-001/evidence-t1668/`（仅源码归档 SHA-256：`a820a8c22808018366a5a184e025c85fe9f1ee83bf14daa6ade69446291c2871`）。包含两端公开客户端源码、186 个相同物理夹具、native/BEFORE/AFTER 原始 stdout、stderr 与退出状态、锁文件、精确命令和环境记录、规范化观测、逐夹具比较及断言。BEFORE 为集成 #861 的 `f24ff26208b1861fdd9dc94274d4beec6be1b164`，AFTER 为 `591d5909618a96cf384e333e04d53cc9b1314410`。558 次调用均以 0 退出；并核验来源字节与每个物理夹具一致。这是参与者证据，不是独立验证。

包含原始 #854 公开案例：#861 后直接保留的 `RULE.msg` 自引用在 BEFORE 已一致；普通赋值 `%{RULE.msg}` 再读回 TX 的行为在 BEFORE 为 `InvalidMacro`，AFTER 为 `copy=[feijoa]`。测量了字面量、模板、已存在空值、缺失和未声明消息，以及 SecAction/SecRule、未匹配和新鲜 PATCH/GET/PATCH 控制。186 个夹具规范化相等数从 BEFORE 113/186 增至 AFTER 133/186；21 项变化，其中 20 项改善，1 项从 `InvalidMacro` 变为更具体的 `MissingVariable`，没有相等转不等。剩余差异见证据报告，包括区分成员大小写及 RULE.logdata 缺失 TX 的行为；证据不支持全局折叠大小写或通用回退。本报告不构成独立验证完成或全面兼容性声明。

## T-1668 配对后续（参与实现者证据）

扩展的仅源码归档位于 `../RULE-MSG-RETAINED-LOGDATA-001/evidence-t1668/`，包含 `REPORT.md`、物理夹具清单、客户端、构建/运行脚本、原始输出及比较结果。同一物理输入由未修改的已安装 native v3.0.17 与 Rust BEFORE `f24ff26208b1861fdd9dc94274d4beec6be1b164` / AFTER `591d5909618a96cf384e333e04d53cc9b1314410` 执行，共记录 558 次调用。这是参与者测量，不是独立复验。Native 接受 186 个夹具中的 182 个，Rust 接受 184 个；规范化相等数分别为 BEFORE 113/186、AFTER 133/186；21 项变化中 20 项改善，没有从相等变不等。详细结果和例外见报告；进程退出码为 0 不代表语义成功。

赋值执行家族的公开宿主结果显示 `RULE.msg` 字面/模板/缺失控制：native 与修正后 Rust 分别复制 `feijoa`、`fruit-pear`、存在但为空。仅保留数据投影是另一操作，#861 后已经一致。大小写变体 `RULE.MSG` 有区别：native 返回存在空值，而 Rust 点号写法可返回强类型 `InvalidMacro`；不得全局忽略大小写。普通 `RULE.logdata` 赋值且 TX 模板缺失仍是独立观测差异（native 为空，Rust 为 `MissingVariable`），本修复未静默接受该差异。报告保留两种读回写法、SecAction/SecRule、fresh PATCH/GET/PATCH 控制及后续可观察结果。

永久 SecAction 回归位于 `setvar_destination_macro.rs`，断言点号与冒号选择器、字面元数据产生存在空值、缺失模板展开为 `-`、用 `&TX` 证明空值存在、下游消息/数据影响、SecRule 非空控制及新事务隔离。目标命令 `cargo test --locked -p modsec --test setvar_destination_macro` 在追加回归前的作者版本 aee5982567b869e572a7759b9f623faaaeebbec1 为 8 项通过；追加后的结果另在 PR 记录。仍需独立复验。

## T-1718 SecAction 赋值时 logdata 证据

同输入 Rust 修复前后及原生实现的定向对照保存在 artifact `9c32a171-378f-44ed-bfba-5d58010ae16e`（SHA-256 `650ce4e6ddd5fd51b73fda8d57138e565665d6aafea48dbf16738e7688b18937`）。其中 `PAIRED-REPORT.md`、源代码客户端、夹具、清单、原始结果及重放命令记录了确切输入和限制。基线与实现版本分别为 `f457f99a5c80714e79eedddd9388f4ca477da492` 和 `aee5982567b869e572a7759b9f623faaaeebbec1`；两侧分别使用独立锁定离线 target 目录及 `RUSTFLAGS=-D warnings`。原生 v3.0.17 证据未经修改，夹具字节按原样恢复；未保留原生运行时的 inode。报告明确区分宿主回调、有序保留消息、事务读回和强类型错误。

六个范围内普通 SecAction 点号/冒号用例（字面量、存在的模板、缺失模板）在修复后均将存在但为空的 `TX.saved` 写入，同时消息投递仍可观察声明的 logdata；规范化观测与原生一致。永久集成测试另断言实际空值与缺失、下游消息/logdata 效果、普通 SecRule 非空控制及新事务隔离。普通受保护 SecRule 的 `RULE:logdata` 缺失模板用例仍是单独记录的差异（Rust 为 `MissingVariable`，原生为空扩展），本 SecAction 专项变更不声称修复该问题。混合大小写成员/家族错误以及既有空消息投递行为也仍是独立范围。以上为参与设计者的作者证据，不是独立验证。
