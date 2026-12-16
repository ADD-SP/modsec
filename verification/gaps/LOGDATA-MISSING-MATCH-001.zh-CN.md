# LOGDATA-MISSING-MATCH-001：缺失匹配变量不是处理错误

- **类别 / 状态：** 过时的兼容性预期；已修正回归测试；相关行为仍待独立集成确认。
- **观测 Rust 端点：** `436b261e285a5d19595efdd617663ae58f52d9e8`（仅修正回归断言之前）。
- **范围：** 无匹配上下文的 `SecAction` 使用 `logdata:'%{MATCHED_VAR}'`，随后执行 `setvar:TX.copy=%{RULE.logdata}`。不得推广到所有缺失变量或上下文。
- **永久回归：** `crates/modsec/tests/current_rule_dynamic_logdata.rs::secaction_missing_match_logdata_assignment_continues`。

## 精确输入

```apache
SecRuleEngine On
SecAction "id:975987,phase:1,pass,nolog,logdata:'%{MATCHED_VAR}',setvar:TX.copy=%{RULE.logdata}"
```

测试保留原规则文本和 GET 事务，断言 `Outcome::Continue` 且没有消息。参与设计的作者使用未经修改的 v3.0.17 公共 API 对此原样输入进行了测量。报告及原始观测保存在 PR #881 评论 `7767924118` 和任务制品 `T-1764-native-original-and-augmented-fixtures.tar.gz`（SHA-256 `024f0057f1d77be7cf037831f90fbbd3cee9368c787eb42c1f36167fad6203fb`）。该制品按数据检查，未执行其中内容。以下是参与者证据，并非独立验证。

## 证据与解释

配套测量使用上游 ModSecurity v3.0.17（`/opt/modsecurity-v3.0.17.tar.gz`，SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`）、C++ 公共 API、`g++ -std=c++17 -Wall -Wextra -Werror` 及 `pkg-config --cflags --libs modsecurity`。对 GET 加载原样输入，调用 `processURI`、`processRequestHeaders`、`processLogging`，并检查公共 TX 解析结果、保留消息和回调。加载及三次调用均成功；`TX.copy` 从缺失变为**存在且为空**；`TX:MATCHED_VAR` 仍缺失；没有保留消息或回调。因此旧的 `unwrap_err()` /“缺失 TX 变量 `MATCHED_VAR`”断言基于过时假设。赋值为空可观察，即使 `nolog` 不产生保留事件。

制品中的增强原始规则控制另外追加独立 readback 规则：`&TX:copy @eq 1`（ID 975988）和 `TX:copy @streq ''`（ID 975989）。GET 中仅 975988 被保留并回调（phase 1、`copy-present`、空 data）；streq 操作数不能证明匹配空字符串。单独的 `@rx ^$` 空成员控制则证明为空。原始 `SecAction` 输入没有被改写来制造这些观测。PATCH/GET 配套结果来自另一独立自定义夹具，不构成本用例的证据。

原生复现脚本编译临时客户端并运行本地合成夹具；制品含原始输出、源码和环境。未修改引擎、未发送实时流量、未插桩。相关公开报告还包括 PR #864 评论 `7767166715`（四例剩余复现）及 PR #881 评论 `7767924118`；不同夹具不得与本用例混为一谈。这些观测不能证明广泛兼容性，也不能替代合并后的独立对照。相邻但不同的赋值语义见 `TX-ASSIGNMENT-ABSENT-001.md`。

## 处理

原先严格认定缺失错误的断言已替换，而非改为两种结果皆可。精确原规则保留为永久回归，正向断言 `Continue`，并断言下游有序回读值存在且为空；`nolog` SecAction 本身不产生消息。其他上下文中的真实缺失值测试、无关插值保护及主要/回读控制仍保留。观测端点的聚焦测试目标通过 11/11。独立集成对照仍须另行完成。
