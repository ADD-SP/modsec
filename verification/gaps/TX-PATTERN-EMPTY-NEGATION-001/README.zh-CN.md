# TX 模式选择器在空选择上的否定匹配

- **编号：** TX-PATTERN-EMPTY-NEGATION-001
- **类别/状态：** 语义差异 / 已在 Rust 检查点 `9c4c48d93c2659905a44ab921fe8b67dfc7331bc` 修复；作者参与的修复后原用例重放已记录；独立审查待完成。
- **范围：** `RuleCondition::TxRegex`；普通 `application/x-www-form-urlencoded` 请求体解析成功，并非根因。
- **发现：** 作者在任务基线 `6907992099217c43808b291374b9a6d70a0b0ede` 复现；获准的原始 CRS 来源为 af4996c059bb1bdfc269f685b5c816d33027f242，仅使用 REQUEST-920 ordinal 0/id 1/stage 0。未查看或运行该文件的其他用例。
- **修复前观测：** 原用例在基线上：Rust 成功解析 `ARGS_POST` `test=value`，请求体处理器为 `URLENCODED`，处理器错误为 false；阶段返回为 headers `Continue`、body `Deny { status: 403 }`；保留消息为 920180 phase 1、922110 phase 2 和 949110 phase 2。另行记录 920420 原始预期条件通过。Native v3.0.17 仅保留 920180 phase 1，headers/body/logging 均成功，并读出 `ARGS_POST` `test=value`；原始预期条件也通过。920180 与未修改源及两个客户端均未提供 Content-Length 有关，不是差异。完整作者报告、原始所选夹具、固定 profile 和原始输出保存在 `evidence/pre-fix/`；修复后的精确重放保存在 `evidence/fixed-native-rust/`。
- **基线检查：** 作者另行在历史基线 `b89299cfadfd5285fc33b4433b5ee2bbbef4adfd` 重放 Rust，结果与修复前任务基线相同；尚未确立该历史基线上的 native 对照。这不是独立复验。
- **Native 复测来源说明：** 保留的 fixed native 客户端仅使用已安装 v3.0.17 公共 API 和固定配置，不读取 Rust 检出版本。本轮重新编译运行结果为 `load=854`、两阶段均无干预、`form=test=value`、仅消息 920180 phase 1、`expected_no_920420=1`（命令：`c++ -std=c++17 -Wall -Wextra -Werror verification/gaps/TX-PATTERN-EMPTY-NEGATION-001/evidence/fixed-native-rust/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2426-native && /tmp/t2426-native`）。该 native 观测可作为两个 Rust 版本对照时共同使用；未针对历史 SHA `b89299…` 构建独立 native，因为其源码版本不影响未修改的外部 native 库/客户端。历史 Rust 复测另有记录。以上均为作者测量，不是独立验证。
- **根因：** Rust 的 TX 模式选择器在没有选中任何 TX 键时仍对 `false` 应用 `negate(false, true)`，将缺失误作匹配。正确语义要求存在候选项；否定只适用于已选中的值。CRS 源码层面归因于一个否定的模式选择器尚属合理推测，未通过插桩测得原用例的候选项，故不作确定性声明。
- **无害回归：** `crates/modsec/tests/phase1.rs::negated_pattern_selected_tx_regex_does_not_match_an_empty_selection` 使用合成 `TX.fruit=apple` 与不匹配任何键的模式；否定正则不得在空选择上匹配。既有测试仍覆盖选中的空值及非空值。命令：`cargo test -p modsec --test phase1 tx_regex --locked`。
- **修复：** 按模式选择的否定字符串求值要求存在具体候选值；实现保留已集成主线对整组 TX 聚合、`UnconditionalMatch`/`NoMatch` 及其他操作符的分支。生产代码不识别测试 ID、请求体或预期结果。
- **§6.4 清单：** 生产差异仅修改 `crates/modsec/src/evaluate.rs` 的 `RuleCondition::TxRegex`，并新增安全 Rust 集成测试。本改动未新增或修改项目自有 `unsafe` 函数、代码块、`unsafe impl`、FFI 封装或 unsafe 契约；此为作者差异清单，并非 Safety Agent 报告。
- **限制：** 未使用在线流量、服务器、任意外部资源、hook 或策略变体。原始断言结果本身不证明兼容。作者在 `9c4c48d93c2659905a44ab921fe8b67dfc7331bc` 对精确原始用例进行修复后公开 API 重放；在实测通道内此前额外第二阶段差异消失：双方均解析 `test=value`、请求体阶段继续处理、仅保留相同第一阶段消息，并分别满足原始缺失条件。当前任务头 `9f88852cc315d1ff526f9706fa410701a5c2ada2` 与被测修订仅有证据文档差异，不影响 evaluator 或回归。该结果不是独立复验、完整 harness 证明或 §6.4 安全证据，仍需审查。

## 与已集成主线的语义协调（PR #1167，`59b6b9314cae68526d387231de7963dc58978358`）

- **意图与依据：** 产品修复范围比早期草稿措辞更窄：在按模式选择 TX 的规则中，否定字符串谓词不能在没有任何被选 TX 操作数时成立。非空选择仍保持逐个具体候选值求否定并保留成功候选上下文的既有行为。依据是上文记录的原始 CRS 重放，以及回归 `negated_pattern_selected_tx_regex_does_not_match_an_empty_selection` / `negated_pattern_selected_string_predicate_is_evaluated_per_candidate`。
- **保留的主线行为：** 已集成主线实现区分整组 TX 聚合、模式选择的否定字符串谓词，以及 `UnconditionalMatch` / `NoMatch` 原有空选择处理；其他操作符仍使用既有 `negate(matched, negated)`。本次协调保留这些区别，不再把所有操作符的空选择一律改为 false。源代码沿革为本分支的实际集成提交 `02d90738b8513ed500ef37b7b68fdd0691651a92`（父提交为 `9ded5a080a0ebf97319c6bbcdb70bceaa75effc7` 和 `ee9369741b8fadff87a0c8de084e31a27372a552`）；较早获准主线快照为 `0b3f086930d544821b1391e8b4a2c5b409ed50e8`。`get_task` 记录的任务实际分叉点为 `6907992099217c43808b291374b9a6d70a0b0ede`；PR 沿革另确认集成父提交 `6fab4c29644c22ef87d93ae305dfe3add57f2f9f`。
- **影响与检查：** 现在的实现只改变模式选择的否定字符串谓词在空选择时的行为，并保留主线对其他操作符的结果。新增合成、惰性回归 `empty_pattern_selection_keeps_non_string_negation_semantics`，并分别运行该测试、既有否定字符串逐候选测试和“存在空值与缺失选择”的测试，命令均为 `cargo test -p modsec --test label_semantics <test-name> --locked`；各实际运行 1 项且通过。这些控制不是 CRS 用例。
- **独立且未修改的正向控制证据：** 支持本结论的主线集成后 Native/Rust 重放见 PR 讨论证据 [#7815746332](https://github.com/ADD-SP/modsec/pull/1167#issuecomment-7815746332)，仅限获准的原始用例，且不构成完整 harness 证明。作者侧证据及测量边界保存在 `evidence/after-main-integration/`；本次协调未使用新的 CRS 输入。

## 主线集成审查后续 — PR #1167，`30365462180eb40c2dcdbe8163ef06d20d2def67`

审查 #6398074349 指出，`@rx` 的表示是 `MethodOperator::Regex`，而非 `MethodOperator::String`；因此此前缩窄逻辑遗漏了触发已确认空选择回归的操作符。在通用 `TxSelected` 求值器中，pattern-selected negated regex 现与 negated string predicate 共用“必须有实际选中操作数”的保护及合格候选上下文投影。whole-TX 聚合及非字符串操作符既有的空选择语义仍保持独立；不是针对夹具的逻辑。

回归清单包含保留的负向用例 `negated_pattern_selected_tx_regex_does_not_match_an_empty_selection`，以及具体候选正向控制 `negated_pattern_selected_tx_regex_matches_a_concrete_nonmatching_value`；惰性非字符串控制 `empty_pattern_selection_keeps_non_string_negation_semantics` 确保集成主线语义未变。每项均在检查点单独运行。该检查点的其他精确结果：`tx_regex`（21 项通过）、`whole_tx`（3 项通过）及 §2.1 精确公共 API GET/POST/GET 回归（1 项通过）。该检查点的成对原始用例复测保存在 `evidence/current-head-303654621/README{,.zh-CN}.md`：Rust 与 native 在所列阶段、`test=value`、消息关联、无干预和原始判据上相符。此前受支持的同一未修改用例证据见 [PR 评论 #7815746332](https://github.com/ADD-SP/modsec/pull/1167#issuecomment-7815746332)；它不替代当前检查点的新复测。报告亦指出 `a870cd4…` 作者复测发现的中间 body 阶段差异。没有检查其他 CRS 事务。

缩窄语义后的首次 workspace 测试发现一项过时的合成断言：PR 早期版本预期空的 pattern-selected 数值 `!@eq` 为 false，但集成主线既有的通用“聚合后再取反”路径使该情况为 true。已修正测试预期以保留主线行为，同时仍覆盖其他操作符的缺失值与已存在空值差异。针对性用例及最终 `cargo test --workspace --locked` 均通过。最终检查点的构建使用独立空 target 和 `RUSTC_WRAPPER=`；workspace Clippy `-D warnings` 及 nightly fmt 也通过。未通过改变产品行为来满足旧断言。

本次不改生产 FFI/unsafe 对象；这是作者清单，不是 §6.4 Safety 证据。准确发现及解决方式见审查 #6398074349。
