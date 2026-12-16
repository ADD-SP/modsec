# T1539-NOMATCH-PUBLIC-001 — 公开 SecLang 操作符选择

- 类别/状态：语义差异；本次已修正，等待独立复验。
- 范围：仅限公开 `SecRule` 操作符选择。直接 `StringOperator::NoMatch` 和 UNIT 回放的 `noMatch` 操作保持不变。
- 发现来源：合并后的 PR #802，提交 `ed790850fe2d8992abd427058f2dec7fe7f65290`，公开评论 [7758182715](https://github.com/ADD-SP/modsec/pull/802#issuecomment-7758182715)，其中保存了原始配对证据包及精确夹具。配对客户端将同一物理夹具分别交给 Rust 和未经修改的本地 ModSecurity v3.0.17。
- 参照：官方 ModSecurity v3.0.17 Linux 版本，`/usr/local/lib/libmodsecurity.so.3`；官方源码包 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。源码检查未在 `seclang-scanner.ll` 找到 `noMatch` 词法符号；内部操作符实例化不代表公开语法注册。

## 四规则区分输入

引擎开启、请求体访问开启、审计关闭，事务为 `GET /textile-check`、`Host: synthetic.local`、`X-Textile: @noMatch linen`：

```apache
SecRule REQUEST_HEADERS:X-Textile "@noMatch linen" "id:815391,phase:1,pass,log,msg:'negative textile',setvar:TX.label=rejected"
SecRule REQUEST_HEADERS:X-Textile "!@noMatch linen" "id:815392,phase:1,pass,log,msg:'positive textile',setvar:TX.label=accepted"
SecRule TX:label "@streq accepted" "id:815393,phase:2,pass,log,msg:'accepted readback'"
SecRule TX:label "@streq rejected" "id:815394,phase:2,pass,log,msg:'rejected readback'"
```

原始配对报告中的五规则夹具另有普通 method/URI 控制规则（ID 815390、815395）；上面是四条区分规则。另测双值（`@noMatch linen`、`satin`）、缺失/空 header 和新事务。

## 观测及修正

原始公开配对报告中，label 输入的原版有序 ID 为 `815390,815391,815394,815395`；修正前 Rust 为 `815390,815392,815393,815395`。原版记录负向 textile 规则和 phase-2 rejected 回读；修正前 Rust 记录了取反规则和 accepted 回读。两个 header 值时，原版还会记录 815391，修正前 Rust 不会。两端均无干预，说明仅比较状态码会漏掉差异。

根因：Rust 将所有以 `@` 开头的名称都当作显式操作符，包括 `@noMatch`；v3.0.17 公开扫描器未注册该名称，因此带引号文本按隐式 Rx 模式处理。此修正仅在受支持内置操作符或已注册扩展存在时才识别显式操作符；仅针对已实测的此名称。不对夹具标签或 ID 做特殊判断，也不把未知名称作为操作符接受。永久测试覆盖匹配/不匹配标签、多值、空/缺失值、取反、有序日志和后续 TX 读取。修正后 Rust 对单值、双值、空值、缺失值分别预期为 `815390,815391,815395,815394`；`815390,815391,815392,815395,815393`；`815390,815392,815395,815393`；以及仅控制规则。

直接组件的常量假行为仍由 `operators::tests::no_match_uses_the_shared_constant_false_predicate` 和 UNIT 回放测试 `no_match_component_dispatch_uses_shared_operator_for_fruit_bytes` 覆盖。

## 复现

- Rust 永久复现：`cargo test -p modsec --test unconditional_match --locked unregistered_nomatch_spelling_is_a_public_regex_operand`。
- 原始 native/Rust 配对源码、共同夹具、输入、原始输出、构建信息和命令见 PR #802 评论 7758182715。上面的四规则是公开最小核心，不应称为此前六规则场景。
- Rust 修正前结果及 native 参照结果如上；本次 Rust 修正后结果由回归测试验证。原版参照源码/客户端未修改。未执行真实流量、语料或插桩。
