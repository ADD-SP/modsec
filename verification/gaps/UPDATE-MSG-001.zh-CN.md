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

## 无 log 对照及审查边界

审查 #6364856750 询问无 `log` 时更新消息是否仍可观察。配对控制文件 `UPDATE-MSG-001-nolog.conf` 与原文件规则完全一致，仅将 86700 改为 `nolog`。未修改的原生 3.0.17 使用同一客户端时仅输出 `message=note-present data=note=[]` 和 `message=note-empty data=`；不暴露 86700 事件，下游规则确认 TX note 为已存在的空值。Rust 回归 `nolog_updated_message_is_not_an_event_but_rule_readback_is_still_empty` 断言相同投影。复现命令：

```sh
c++ -std=c++17 verification/gaps/UPDATE-MSG-001-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/update-msg-native
/tmp/update-msg-native verification/gaps/UPDATE-MSG-001-nolog.conf
cargo test -p modsec --test action_update --locked nolog_updated_message_is_not_an_event_but_rule_readback_is_still_empty
```

观察到原生 stdout 为 `load=4 error=`，随后是上述两条记录。warning 回调只报告 86701 和 86702；`nolog` 下不记录 86700。因此 `nolog` 抑制事件时，消息更新不会创建事件；此前表述仅适用于记录的事件，不代表无视日志控制仍生成事件。审查提及的 `GLOBAL` 改动属于既有工作：任务实际 fork base 为 `31ea36d47fb93e34157cec3e4884525aa57e32cd`；`git diff 31ea36d..HEAD` 仅涉及消息实现和证据文件，不含 GLOBAL 改动。更宽的 `5500bfd..HEAD` 范围包含本任务 fork 前已集成的无关 GLOBAL 提交；这些并非本作者新增或修改，也未回退。


另使用同一原生程序测量省略 log 和默认动作控制。对于 `UPDATE-MSG-001-default.conf`（规则 86700 未设置 `log` 或 `nolog`），原生 stdout 完全如下：

```text
load=4 error=
message=guava-message=HEAD data=
message=note-present data=note=[]
message=note-empty data=
```

与显式 `log` fixture 一致。对于 `UPDATE-MSG-001-default-nolog.conf`（前置 `SecDefaultAction "phase:1,pass,nolog"`，目标规则未显式设置日志动作），原生 stdout 为：

```text
load=4 error=
message=note-present data=note=[]
message=note-empty data=
```

两种控制的命令分别是 `/tmp/update-msg-native verification/gaps/UPDATE-MSG-001-default.conf` 和 `/tmp/update-msg-native verification/gaps/UPDATE-MSG-001-default-nolog.conf`；stderr 独立保留，运行库为 pkg-config 报告的 ModSecurity 3.0.17。Rust 测试 `omitted_log_uses_default_logging_and_default_nolog_suppresses_update_event` 断言两种事件列表及 TX 值。证据表明普通省略 log 使用可观察/记录的默认行为，而显式或继承的 `nolog` 会抑制更新规则事件。


另在同一个物理文件 `UPDATE-MSG-001-repeat-split.conf` 上独立测量重复/拆分更新顺序：两条更新位于规则 86710 前，另两条位于其后。原生 v3.0.17 的精确 stdout：

```text
load=4 error=
message=post-last=HEAD data=
message=present data=note=[]
message=empty data=
```

86710 的 C++ warning 记录也包含 `msg "post-last=HEAD"` 及空 data；86713 未匹配，因为 `RULE:msg` 仍为空而不是更新前文本。Rust 回归 `repeated_split_message_updates_are_last_write_wins_but_rule_msg_stays_declared` 断言相同有序事件元组和 TX 值。复现命令：`/tmp/update-msg-native verification/gaps/UPDATE-MSG-001-repeat-split.conf`。这补充了 `action_update.rs` 中更新前/后排序控制，验证所述场景，不代表穷尽所有排列。

## 范围与剩余事项

本记录仅覆盖无害的合成 pass/log 标签及普通带引号启动更新。不声称所有更新位置、阶段、审计接收端或消息变换均已完全对齐。未使用干预、过滤、新模式开发、对抗/漏洞工作、插桩或网络流量。更广泛的 #803 矩阵及局限见公开评论 #7759042268 和 `verification/gaps/UPDATE-LOGDATA-001/`；其 logdata 与标签范围仍独立。未新增 FFI、unsafe 代码或依赖。
