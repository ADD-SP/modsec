# UPDATE-MSG-001：将 `RULE:msg` 声明读回与更新后的事件消息分离

## 原始与最小反例

合并后对照探针在公开评论 #7759042268 中报告了此既有差异；被测 Rust 主线为 `5500bfd96500299f674d00ca514cbc9d8c4005fe`。Rust Engine 与未修改的 ModSecurity v3.0.17 使用同一物理输入。最小夹具为 `UPDATE-MSG-001.conf`：

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq HEAD" "id:86700,phase:1,pass,log,setvar:tx.note=%{RULE:msg}"
SecRuleUpdateActionById 86700 "msg:'guava-message=%{REQUEST_METHOD}'"
SecRule &TX:note "@eq 1" "id:86701,phase:1,pass,log,msg:'note-present',logdata:'note=[%{TX:note}]'"
SecRule TX:note "@rx ^$" "id:86702,phase:1,pass,log,msg:'note-empty'"
SecRule TX:note "@streq guava-message=HEAD" "id:86703,phase:1,pass,log,msg:'note-guava'"
```

输入事务：方法 HEAD、URI `/orchard/quince`、HTTP/1.1、Host `orchard.invalid`；无请求体或响应；依次处理连接、URI、Host 和请求头。更新语句位于规则声明之后。

## 原因与修复

修复前，编译过程通过覆盖 `Rule.message` 应用 `SecRuleUpdateActionById msg`。同一字段也用于 `RULE:msg`，因此本应影响运行时事件消息的更新泄漏到了声明时变量读取。修复新增独立的 `action_update_message` 运行时覆盖字段。`RULE:msg` 仅读取 `message`；规则未声明消息时，事件消息采用最后一个匹配的更新。显式声明优先级、更新文本顺序和普通事件消息宏展开保持不变。这是通用的元数据/运行时状态分离，并非针对夹具输入的特例。

## 修复前后观测

修复前（主线 `5500bfd96500299f674d00ca514cbc9d8c4005fe`，公开评论 #7759042268，同一夹具）：事件 86700 消息为 `guava-message=HEAD`；TX note 是非空字符串 `guava-message=HEAD`；下游 86701 数据为 `note=[guava-message=HEAD]`，且触发 86703。原版 v3.0.17 则为事件 86700 消息 `guava-message=HEAD`、事件数据为空；TX note 存在但为空；86701 数据为 `note=[]`，触发 86702，而不触发 86703。

修复后（Rust 当前实现及原版对照）：TX note 存在但为空；事件顺序为 86700 消息 `guava-message=HEAD`、86701 消息 `note-present` 且数据 `note=[]`、86702 消息 `note-empty`；86703 不触发。原生公开 API 输出为 `load=4 error=`，并恰有上述三条 `message=... data=...` 记录。Rust 永久回归 `updated_runtime_message_does_not_become_rule_msg_metadata` 断言实际 TX 值、事件 ID/消息/数据顺序以及第四条事件缺失。原测试目标还保留显式消息优先级和重复更新顺序测试。

此差异在 PR #803 之前的主线上已存在，不归因于 #803。#803 的 `logdata` 和标签修复彼此独立，仍由既有回归覆盖。

## 可执行源文件、版本与命令

- 共用物理规则文件：`verification/gaps/UPDATE-MSG-001.conf`（Rust `include_str!` 测试和 C++ 客户端共同读取）。
- 完整原生客户端：`verification/gaps/UPDATE-MSG-001-native.cpp`；读取指定文件并调用公开 ModSecurity C++ API，不含产品插桩。
- Rust 测试：`crates/modsec/tests/action_update.rs` 中的 `updated_runtime_message_does_not_become_rule_msg_metadata`。
- 官方参照源代码/运行库：ModSecurity 3.0.17（`pkg-config --modversion modsecurity` 输出 `3.0.17`；已安装 `/opt/modsecurity-3.0.17`，未修改）。官方归档校验和见项目任务书。

在仓库根目录复现：

```sh
cargo test -p modsec --test action_update --locked updated_runtime_message_does_not_become_rule_msg_metadata
c++ -std=c++17 verification/gaps/UPDATE-MSG-001-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/update-msg-native
/tmp/update-msg-native verification/gaps/UPDATE-MSG-001.conf
```

Rust 定向测试结果：1 通过、0 失败（过滤 26 项）。原生编译成功，按上述内容输出三条有序记录。原生 stderr 含常规的未设置日志回调诊断/警告，其中唯一 ID 不确定；以上事件投影未包含该 ID。

## 范围与剩余事项

本记录仅覆盖无害的合成 pass/log 标签及普通带引号启动更新。不声称所有更新位置、阶段、审计接收端或消息变换均已完全对齐。未使用干预、过滤、新模式开发、对抗/漏洞工作、插桩或网络流量。更广泛的 #803 矩阵及局限见公开评论 #7759042268 和 `verification/gaps/UPDATE-LOGDATA-001/`；其 logdata 与标签范围仍独立。未新增 FFI、unsafe 代码或依赖。
