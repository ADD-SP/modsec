# UPDATE-LOGDATA-001: action-update logdata and declaration readback

## English

**Measured behavior (unmodified ModSecurity v3.0.17):** `SecRuleUpdateActionById ... logdata` supplies retained event `m_data` when the target omitted declaration-time `logdata`; the last textual update wins, and supported request macros expand per matched transaction. It does **not** become `RULE:logdata` declaration metadata. For an omitted declaration, `setvar:tx.captured=%{RULE:logdata}` followed by public TX readers observes a present empty value. An explicit rule `logdata` declaration remains authoritative for both event data and that readback, regardless of update position/order.

The original counterexample `omitted.conf` only showed that the expected nonempty TX reader did not fire; that alone could not distinguish absent from empty. The minimal positive discriminator is `matrix/fixtures/omitted-split-first-last.conf`: it positively checks `&TX:captured @eq 1` and `TX:captured @rx ^$`, while distinct missing/first/last/declared readers do not fire. It also checks updated event `m_data`, runtime expansion (GET and POST), an adjacent declaration/readback, unmatched PUT, and fresh transactions. The paired explicit-declaration control remains `rules.conf`.

Native C++ public API source, all 25 exact native fixtures, unfiltered output, environment, fixture hashes, assertions, and bilingual participant measurement are retained under `matrix/`. Native and Rust consume the same physical fixture. Reproduce the native positive discriminator from the repository root:

```sh
pkg-config --modversion modsecurity # 3.0.17
c++ -std=c++17 verification/gaps/UPDATE-LOGDATA-001/matrix/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/update-logdata-native
/tmp/update-logdata-native "$PWD/verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-split-first-last.conf"
```

The measured native run loaded 9 directives successfully and produced GET/POST `m_data=last=<method>` plus messages 42402 (`value=[]`) and 42403 (empty reader); missing reader 42401 and first/last/declared readers did not fire. PUT missed the target and fired the missing reader, while adjacent 42407/42408 remained correct. The exact raw matrix is in `matrix/raw/`; `matrix/README.md` records the full 25-fixture/100-transaction observation, provenance and limits. For the Rust case run `cargo test -p modsec --locked --test action_update measured_omitted_update_has_event_data_but_rule_logdata_readback_is_present_empty`.

Only ordinary offline synthetic fruit-labelled pass/log rules and local transactions were used. No chains, interventions, security testing, traffic, instrumentation, or production libmodsecurity linkage. Measurement is participant evidence, not independent review. See the matrix report for exact compiler/runtime/source details and explicit limits; no wider compatibility claim is made.

## 中文

**未修改 ModSecurity v3.0.17 的实测行为：** 对未声明 `logdata` 的目标，`SecRuleUpdateActionById ... logdata` 会提供保留事件的 `m_data`；文本中最后一次更新生效，支持的请求宏按命中事务展开。但它**不会变成**声明期 `RULE:logdata` 元数据。对于省略声明的规则，执行 `setvar:tx.captured=%{RULE:logdata}` 后，后续公开 TX 读取观察到的是“存在但为空”。显式声明的规则 `logdata` 对事件数据及该读取均保持优先，不受更新位置/顺序影响。

原始反例 `omitted.conf` 只显示预期的非空 TX 读取器未触发，单凭这一点无法区分缺失与空值。最小阳性区分用例为 `matrix/fixtures/omitted-split-first-last.conf`：它明确验证 `&TX:captured @eq 1` 和 `TX:captured @rx ^$` 命中，而不同的缺失/first/last/declared 读取器不触发。它还检查更新后的事件 `m_data`、运行时宏展开（GET/POST）、相邻声明及读取、未命中的 PUT 和新事务。配对的显式声明控制为 `rules.conf`。

`matrix/` 保留 C++ 公共 API 源码、全部 25 个原生精确夹具、未过滤输出、环境、夹具哈希、断言及双语参与者测量。同一物理夹具由原生与 Rust 消费。从仓库根目录重现原生阳性区分用例：

```sh
pkg-config --modversion modsecurity # 3.0.17
c++ -std=c++17 verification/gaps/UPDATE-LOGDATA-001/matrix/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/update-logdata-native
/tmp/update-logdata-native "$PWD/verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-split-first-last.conf"
```

原生测量成功加载 9 条指令；GET/POST 的 `m_data=last=<method>`，并产生 42402（`value=[]`）及 42403（空值读取器）。缺失读取器 42401 和 first/last/declared 读取器均不触发。PUT 未命中目标并触发缺失读取器，相邻 42407/42408 仍正确。完整原始矩阵见 `matrix/raw/`；`matrix/README.md` 记录全部 25 个夹具/100 个事务的观察、来源及限制。Rust 用例命令：`cargo test -p modsec --locked --test action_update measured_omitted_update_has_event_data_but_rule_logdata_readback_is_present_empty`。

仅使用普通离线合成果实标签 pass/log 规则及本地事务；未使用链、干预、安全测试、外部流量、插桩或生产 libmodsecurity 链接。本次测量是参与者证据，不是独立审查；准确编译器/运行时/源码细节及限制见矩阵报告，不作更广泛兼容性声明。
