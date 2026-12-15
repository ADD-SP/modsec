# Ordinary label public-API paired demonstrator

This fixed local example uses only `/fruit/apple` and `/fruit/pear`; it does not
accept runtime traffic, arguments, or network input. The shared benign fixture
is `fixtures.rules` (exact UTF-8 bytes, including final LF). Build the Rust
consumer from the repository root with `cargo run --locked -p ordinary-labels-rust`.
Build the unchanged v3.0.17 public-API consumer with
`g++ -std=c++17 verification/reference-regression/ordinary-labels/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ordinary-labels-native`,
then run `/tmp/ordinary-labels-native`. Confirm the installed library is 3.0.17
with `pkg-config --modversion modsecurity` before interpreting native output.
Both execute a no-match, match, fresh no-match, plus an independent rejected
load control; the rejected control creates no transaction. Native setup order
is `processConnection` then `processURI(uri, method, version)`.

The example is a demonstrator, not a comparison checker. It does not assert
cross-engine equivalence. The Rust API currently combines setup and processing
into `Request`; it has no public native-style processConnection or raw integer
phase return. Rust output captures the typed Outcome and message count. Native
sample reports raw return and initialized intervention, but does not capture
all native rule IDs/messages/log channels. Matched ID is available in Rust
Outcome. This first slice does not establish native message/log equivalence or
represent unavailable native fields as equivalent to empty values.

## 中文用法

此固定本地示例只使用 `/fruit/apple` 和 `/fruit/pear`，不接受运行时流量、参数或网络输入。
共享良性夹具为 `fixtures.rules`（精确 UTF-8 字节，含末尾换行）。在仓库根目录运行
`cargo run --locked -p ordinary-labels-rust` 构建 Rust 消费端。使用
`g++ -std=c++17 verification/reference-regression/ordinary-labels/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/ordinary-labels-native`
构建未修改的 v3.0.17 公共 API 消费端，再运行 `/tmp/ordinary-labels-native`。解释原生输出前，使用
`pkg-config --modversion modsecurity` 确认安装版本为 3.0.17。两者依次执行未匹配、匹配、全新未匹配事务，以及独立的加载拒绝控制；拒绝控制不创建事务。原生调用顺序为
`processConnection`，然后 `processURI(uri, method, version)`。

该示例仅用于演示，不是比较检查器，也不断言两引擎等价。Rust API 将设置与处理封装于
`Request`，没有公开原生式 `processConnection` 或原始整数阶段返回值。Rust 输出记录类型化
Outcome 和消息数量。原生样例记录原始返回值及初始化的 intervention，但未捕获全部原生规则
ID/消息/日志通道。Rust Outcome 可提供匹配规则 ID。此首个切片未证明原生消息/日志等价，也
未将原生字段不可用与空值等同处理。

## Recorded local output

With `pkg-config --modversion modsecurity` reporting `3.0.17`, the fixed native run
reported phase raw values `1, 1, 1`; intervention was absent for apple and
present with status 403 for pear. The Rust run reported `Continue`, `Deny { status:
403, rule_id: 6501 }`, `Continue`, with message counts `0, 1, 0`. Both rejected
`SecRuleEngine InvalidMode` without creating a transaction. These are recorded
outputs, not a universal parity claim. The native sample does not obtain matched
rule IDs or capture native messages/logs, so those fields are explicitly
unavailable, not empty. Rust tests verify outcome/message rule association,
swapped URI/rule tuples, and `None` versus `Some(empty)` optional observations.
The swapped-tuple and availability controls validate representation properties,
not native engine accessors.

## 中文记录

本机 `pkg-config --modversion modsecurity` 为 `3.0.17` 时，固定原生运行的阶段原始返回值为
`1, 1, 1`；apple 无干预，pear 有状态码 403 的干预。Rust 运行依次为 `Continue`、
`Deny { status: 403, rule_id: 6501 }`、`Continue`，消息数为 `0, 1, 0`。两边均拒绝
`SecRuleEngine InvalidMode`，且未创建事务。这些是记录的本机输出，不是普遍兼容性结论。
原生样例未取得匹配规则 ID，也未捕获原生消息/日志；这些字段明确为不可用，而非空值。
Rust 测试检查结果与消息的规则关联、交换 URI/规则元组，以及 `None` 与 `Some(empty)` 的区别。
交换和可用性控制验证表示属性，不验证原生引擎访问器。
