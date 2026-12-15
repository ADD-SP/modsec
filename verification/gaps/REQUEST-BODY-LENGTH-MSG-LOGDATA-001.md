# REQUEST-BODY-LENGTH-MSG-LOGDATA-001

- Category: scalar textual expansion discrepancy; status: fixed in Rust, regression-covered, native comparison reproduced.
- Scope: phase-2 `REQUEST_BODY_LENGTH` macro substitution in retained rule `msg` and `logdata` for synthetic ordinary `text/plain` requests. This does not change numeric target resolution.
- Root cause: generic macro resolution serialized the request-length selector's numeric zero as the string `0`. The v3.0.17 textual message formatter emits no characters for zero. The fix is limited to scalar macro expansion of `REQUEST_BODY_LENGTH == 0`; it does not alter the variable's numeric view.
- Discovery: public PR #542 comment 7744506164; assigned fixed-main comparison SHA `5f3b4721d8f5fb4dfd5c78354cf4752611483a13`.

## Preserved case and rule input

Installed unmodified libmodsecurity reports `pkg-config --modversion modsecurity` = `3.0.17`. The comparison uses this exact rule text and ordered body list from the public finding (the `mango` case is the positive control):

```apache
SecRuleEngine On
SecRequestBodyAccess On
SecRule REQUEST_METHOD "@streq POST" "id:98301,phase:2,pass,log,msg:'apple-%{REQUEST_BODY_LENGTH}',logdata:'length=%{REQUEST_BODY_LENGTH}'"
SecRule REQUEST_BODY "@streq mango" "id:98302,phase:2,pass,log,msg:'plum-%{REQUEST_BODY_LENGTH}',logdata:'length=%{REQUEST_BODY_LENGTH}'"
```

Three fresh synthetic POST transactions, in order: body `mango` (5 bytes), body `plum` (4 bytes), then empty bytes. Each has ordinary `Content-Type: text/plain`. The bodies are synthetic labels only.

## Actual observations

The unmodified native run was built and executed with:

```sh
pkg-config --modversion modsecurity
g++ -std=c++17 verification/gaps/T-1041-fruit-length-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1041
/tmp/t1041
```

`pkg-config` reported `3.0.17`; the probe reported `load=2`. For `mango`, retained messages were ID 98301 `msg=[apple-5] data=[length=5]` and ID 98302 `msg=[plum-5] data=[length=5]`. For `plum`, ID 98301 was `msg=[apple-4] data=[length=4]`; ID 98302 did not match. For the empty body, ID 98301 was `msg=[apple-] data=[length=]`; ID 98302 did not match. These are direct retained public `m_rulesMessages` observations; callback diagnostics are separate.

Rust regression: `cargo test --locked -p modsec --test request_body_length_macro`. On the corresponding three bodies, retained rule messages have the same IDs, `msg`, and `logdata`. An adjacent control confirms phase-2 `REQUEST_BODY_LENGTH @eq 0` still matches empty input and logs `numeric-zero`: the numeric view remains zero while the textual macro contributes no characters. The supplied empty-body case is present-empty, not an omitted body; no absent-body equivalence is claimed.

The native source is `verification/gaps/T-1041-fruit-length-native.cpp`; its exact rule text and case order are retained above and in the source. No production libmodsecurity use is involved. No lengths other than the measured 4, 5, and 0, other phases, other APIs, body origins or policies are inferred. This is a bounded paired observation, not independent verification or a general compatibility claim. No live traffic, security probing, malformed HTTP or corpus was used.

## 中文摘要

- 类别：标量文本展开差异；状态：Rust 已修复并加入回归，已在本机复现原版对照。
- 范围：合成普通 `text/plain` 请求中，阶段 2 的 `REQUEST_BODY_LENGTH` 在保留的规则 `msg` 与 `logdata` 中的宏替换；不改变数值目标变量的求值。
- 根因：通用宏解析器将数值零序列化为文本 `0`；v3.0.17 的消息文本格式化器对零长度不输出字符。修复仅针对 `REQUEST_BODY_LENGTH == 0` 的标量宏文本展开，不修改数值视图。
- 复现使用上方完整原始规则和顺序 `mango`（5 字节正向控制）、`plum`（4 字节）、空字节正文，均为独立 POST 事务和 `Content-Type: text/plain`。原版未修改库版本由 `pkg-config` 确认为 3.0.17；源代码、命令和原始观察见上文。
- 原版保留消息：mango 为 `apple-5` / `length=5` 和 `plum-5` / `length=5`；plum 为 `apple-4` / `length=4`，第二条规则不匹配；空正文为 `apple-` / `length=`，第二条规则不匹配。Rust 永久回归断言相同的规则 ID、`msg` 和 `logdata`。相邻控制断言空正文时数值选择器 `REQUEST_BODY_LENGTH @eq 0` 仍匹配，故文本空值与数值零有区别。
- 输入中的空正文是已存在但为空的正文；未声称其等同于未提供正文。仅覆盖实测的长度 0、4、5 和阶段 2；不推断其他阶段、长度、API、正文来源或策略。该结果是有限范围配对观察，不是独立验证或普遍兼容性结论。未使用实时流量、安全探测、畸形 HTTP 或语料库。
