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
- **修复：** 通用 `TxRegex` 先在 `has_candidate` 为 false 时返回 false，再应用操作符否定。生产代码不识别测试 ID、请求体或预期结果。
- **§6.4 清单：** 生产差异仅修改 `crates/modsec/src/evaluate.rs` 的 `RuleCondition::TxRegex`，并新增安全 Rust 集成测试。本改动未新增或修改项目自有 `unsafe` 函数、代码块、`unsafe impl`、FFI 封装或 unsafe 契约；此为作者差异清单，并非 Safety Agent 报告。
- **限制：** 未使用在线流量、服务器、任意外部资源、hook 或策略变体。原始断言结果本身不证明兼容。作者在 `9c4c48d93c2659905a44ab921fe8b67dfc7331bc` 对精确原始用例进行修复后公开 API 重放；在实测通道内此前额外第二阶段差异消失：双方均解析 `test=value`、请求体阶段继续处理、仅保留相同第一阶段消息，并分别满足原始缺失条件。当前任务头 `9f88852cc315d1ff526f9706fa410701a5c2ada2` 与被测修订仅有证据文档差异，不影响 evaluator 或回归。该结果不是独立复验、完整 harness 证明或 §6.4 安全证据，仍需审查。
