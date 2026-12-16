# T-1767：已附加响应头的早期可见性

本记录描述第一阶段中范围受限的行为修正，不构成广泛兼容性声明，也不表示 Gap 已关闭。参与设计的成员 agent-4225 使用 ModSecurity v3.0.17 公开 C++ API、离线本地事务、无害合成水果标签及 pass/log 规则进行测量。精确源码、命令、生成夹具、原始输出、规范化输出、环境白名单、源码摘录、许可证和局限均保存在 `native-original/` 与 `native-paired/`。两个只含源码的归档解压前已验证 SHA-256：`d61507ac54cddea81f5d4f71e9bdd981c297474d4944eae7f52aea79b8c380a7` 和 `8b10bece34921b66c312a4b9f3f8f939fe957a0942340303277415c34be3722d`。

## 原生实测

参照为上游 ModSecurity 3.0.17，本地发布归档 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`；实测日期为 2026-12-16。允许记录的版本：g++ 14.2.0、Python 3.13.5、运行库 libmodsecurity 3.0.17。精确复现：在装有该本地库的 `kon-modsec:swarm-v2` 镜像中执行 `cd native-original && sh reproduce.sh`；配对扩展夹具执行 `cd native-paired && sh reproduce.sh`。第二套夹具额外断言总数/具名数的 TX 复制。命令仅以 `-std=c++17 -Wall -Wextra -Werror` 编译所存的无害独立客户端、运行规则并执行语义断言。无流量、插桩、正文、安全测试或生产依赖。输入仅使用回环标签，不创建 socket。响应回调参数只用于推进阶段 3，没有观察标量值。

原生精确输入按顺序附加 `X-Fruit: apple`、`Content-Type: text/plain`、`X-Fruit: pear`；另行测试空值。总数/具名数及名称数一致：阶段 1 前已附加时阶段 1/2/3 均为 3/2；阶段 1 后附加时为 0/0、3/2、3/2；阶段 2 后附加时为 0/0、0/0、3/2；未附加时为 0/0；附加空值时为 1/1。值为 `apple`、`pear`、`text/plain`，名称为 `X-Fruit`、`X-Fruit`、`Content-Type`。重复值保留同键次序，但原生 multimap 迭代结果对交错键并非全局插入顺序。各阶段 TX 复制后续读取一致，旧复制不变；这些夹具中的回调消息与公开保留规则消息一致。两个目录均保存全部原始输出和规范化断言。

较早的公开问题 #889 记录了预附加 `X-Note` 与 `Content-Type`：原生计数 2，Rust 早期计数 0（原生规则 981107/981207 对比 Rust 981106/981206）。本次更广的配对夹具支持按附加时机决定可见性的行为；测试明确断言阶段 1 和 2 之间附加只影响阶段 2，不追溯改变阶段 1。

## 原实现提交上的 Rust 证据

在源码检出 `3acef35345453dbc80c930cce1b6514f822405ca` 执行：

```
cargo test -p modsec --test early_response_headers --locked
```

结果为 `3 passed; 0 failed`：`attached_headers_are_available_to_phases_one_and_two_only_after_attachment`、`attached_collection_counts_follow_attachment_time_without_retroactivity`、`preattached_header_collection_is_visible_in_phase_one_and_empty_is_distinct`。第一个 Rust 测试通过安全事务 API 按配对原生输入的相同顺序提供三个字节头；第二个测试阶段时机及总数/具名数；第三个测试 builder 输入，并区分空切片与未附加。它们是引擎永久回归，并非原生 SecLang 夹具的逐字重放。不得混淆原生和 Rust 原始结果。原生修复前行为与修正后的 Rust 行为分别记录；本记录没有声称已采集 Rust 修复前后配对输出。

该检出上的 `cargo +nightly fmt --all -- --check` 通过。这些命令不代表干净构建、workspace、Clippy 或 §2.1 证据。继承的无关 `current_rule_dynamic_logdata` 严格测试失败归 T-1764 所有；保留该测试，本记录不将其视为已覆盖。

## §6.4 受影响对象清单（3acef353 候选版本）

本增量未新增或修改项目自写 `unsafe` 代码。因直接或间接处于读取/求值路径，需 Safety Agent 判定的路径：

* `crates/modsec/src/fields.rs`：`Request::with_response_headers`、`Request::response_headers`（安全借用存储及存在性）。
* `crates/modsec/src/variables.rs`：响应头变量求值、响应头/名称投影（`headers`、`header_names`）、具名和总数查询；`header_indices`、`collection_indices`；`modsec_header_indices` extern 声明及 unsafe 调用。对应原生入口/helper 位于 `crates/modsec/header_index_order.cpp`，并涉及既有构建集成及指针/长度/顺序 helper。相关 unsafe/FFI 对象为既有代码，但本次集合投影会间接触达。审查须跟踪可达影响，不能以功能测试推断安全。
* `crates/modsec/src/lib.rs`：`Transaction::attach_response_headers`、响应头安全 readback/计数器、阶段 1/2 求值和事务创建。builder 与事务 API 保留借用输入；本次未有意改变生命周期或线程约束。
* `crates/modsec/src/target_list.rs`：目标展开可解析响应头，间接到达相同变量投影。

既有 detector wrappers/extern 与 C shim 不在本次可达路径中，不列入受影响对象清单。

此清单是范围声明，不是 Safety 证据。本文不宣称任何 §6.4 结论。独立的当前提交报告必须逐项标识受影响 unsafe 函数/块/impl 并说明合法调用实测范围，或明确说明无适用对象；缺少审查结论将阻止合并。本文未声称更改响应标量/状态/协议/正文发布、tag 或 ById 范围，也未声称阶段 3+ 语义发生变化。

## 局限

仅声明上述普通文本标签、受支持的普通选择器/计数、两种附加途径和阶段 1/2 时机。原生记录观察到阶段 3 读取，但本更改不主张改变阶段 3+ 语义。未测试无效阶段顺序、字节边界、并发、无关标量、更广选择器或隐藏语料。此为参与实现一方的实测，不是独立验证或 Safety 审查。原生源码所附公开公告摘录不是当前完整审计，亦未测试任何公告行为。
