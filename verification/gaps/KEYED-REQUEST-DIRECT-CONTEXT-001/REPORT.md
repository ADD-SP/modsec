# KEYED-REQUEST-DIRECT-CONTEXT-001

## English

Status: corrected in this change; permanent public-API regression: `crates/modsec/tests/keyed_header_matched_name.rs::direct_keyed_union_retains_first_match_of_final_selector_group` and `interleaved_duplicate_labels_keep_the_matching_value_with_each_group`.

The original public observation and runnable paired sources/fixtures are in #816 comment [7759335859](https://github.com/ADD-SP/modsec/pull/816#issuecomment-7759335859), based on the original #798 public bundle [7758565028](https://github.com/ADD-SP/modsec/pull/798#issuecomment-7758565028). The independent public comparison used ModSecurity **3.0.17** and Rust integrated product `9057591bffae2a935bc97cf2cf050ba09b0b666a`, comparing prior Rust `24d831ca2c6fd559956a2f7c5d99d6c23cd53950` with #816-corrected Rust `9c687cf9732c271f05f656a219f0a5e7a64c8207`. Its complete source, physical common rule/input files, raw outputs and exact commands are in the cited public comment/artifact. This report preserves the discriminating direct-context observations rather than relying on TX-replay observations.

For the supplied ordinary keyed `REQUEST_HEADERS` union, native direct retained context is the first matching candidate within the final active selector group. In the unique A|B case the native direct name/value is `REQUEST_HEADERS:X-Pomelo` / `Jujube`, while old Rust retained `REQUEST_HEADERS:X-Guava` / `Feijoa`; B|A reverses that selection. With duplicate groups, A|B native direct is `REQUEST_HEADERS:X-Pomelo` / `Salak`, while old Rust is `REQUEST_HEADERS:X-Guava` / `Rambutan`; the reverse selector order likewise selects the other final group. The paired report records six mismatching direct rows per two-selector configuration (including reversed, unique-dual, and one-group cases). The current implementation selects using selector-group precedence while preserving the first matching value in that group. This does not alter the independently matching TX replay behavior.

Minimal reproducible rule and transaction (fruit labels are synthetic):

```apache
SecRuleEngine On
SecRule REQUEST_HEADERS:X-Fruit-A|REQUEST_HEADERS:X-Fruit-B "@streq apple" "id:14657,phase:1,pass,log,msg:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'"
```

Supply both interleavings `X-Fruit-A: pear, X-Fruit-B: apple, X-Fruit-A: apple, X-Fruit-B: pear` and its reverse. Expected public message and logdata are `REQUEST_HEADERS:X-Fruit-B=apple`; reversing selector order to B|A expects `REQUEST_HEADERS:X-Fruit-A=apple`. The Rust regression checks both physical input orders, both selector orientations, and both `msg` and `logdata`. Existing tests retain single keyed values, single selector duplicate orientations, mixed hit/miss, absent/lowercase spelling, and response controls; response implementation was not changed. Earlier #816 paired rows also cover none/lowercase, fresh/missing, positive/negative label controls and later TX reads.

Correction: direct `MATCHED_VAR_NAME`/`MATCHED_VAR` context for ordinary keyed request-header selectors advances by selector index; within a selector, it keeps the first successful candidate. Unkeyed, `*_NAMES`, chain, and response selection are intentionally outside this change. The previous interleaved regression had expected the first selector and was updated because that expectation contradicted the measured public behavior.

Reproduction commands:

```sh
cargo test -p modsec --test keyed_header_matched_name --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

At the author working revision, focused test passed (8 tests), workspace locked tests passed (including doc tests), all-target workspace Clippy passed with warnings denied, nightly formatting passed, and `git diff --check` passed. Public-source native result is the cited independent report; this author turn did not newly compile/re-run its C++ client, and does not claim a new live paired native execution. No coverage, random, official suite, or independent post-change review is claimed. No response code, FFI, unsafe, dependencies, policy/security logic or external traffic changed. Conclusions are bounded to ordinary keyed request headers and the supplied synthetic cases; they do not generalize selector ordering beyond measured behavior.

## 中文

状态：本次修正；永久公开 API 回归位于 `crates/modsec/tests/keyed_header_matched_name.rs::direct_keyed_union_retains_first_match_of_final_selector_group` 和 `interleaved_duplicate_labels_keep_the_matching_value_with_each_group`。

原始公开观察及可运行配对源文件/夹具见 #816 评论 [7759335859](https://github.com/ADD-SP/modsec/pull/816#issuecomment-7759335859)，其原始夹具来自 #798 评论 [7758565028](https://github.com/ADD-SP/modsec/pull/798#issuecomment-7758565028)。独立公开对照使用 ModSecurity **3.0.17**，Rust 集成版本为 `9057591bffae2a935bc97cf2cf050ba09b0b666a`，比较旧 Rust `24d831ca2c6fd559956a2f7c5d99d6c23cd53950` 与 #816 修正后的 Rust `9c687cf9732c271f05f656a219f0a5e7a64c8207`。完整源文件、两端共用物理规则/输入、原始输出和命令均见上述公开评论/证据包。本记录聚焦直接上下文差异，不以 TX 重放结果代替。

对于普通 keyed `REQUEST_HEADERS` 联合选择器，原版直接保留最终活动选择器组中的第一个匹配候选。唯一值 A|B 时，原版直接名称/值为 `REQUEST_HEADERS:X-Pomelo` / `Jujube`，旧 Rust 为 `REQUEST_HEADERS:X-Guava` / `Feijoa`；B|A 会反转选择。重复组中，A|B 原版为 `REQUEST_HEADERS:X-Pomelo` / `Salak`，旧 Rust 为 `REQUEST_HEADERS:X-Guava` / `Rambutan`；反向选择顺序同样选择另一末组。公开配对报告记录每种双选择器配置有六条直接结果不符（含反向、唯一双键和单组案例）。当前实现按选择器组优先级选择，同时保留该组首个匹配值；不改变已独立一致的 TX 重放行为。

最小规则及事务见英文段落代码块（仅使用合成果实名）。输入包括 `X-Fruit-A: pear, X-Fruit-B: apple, X-Fruit-A: apple, X-Fruit-B: pear` 及其反序。预期公开消息和 logdata 均为 `REQUEST_HEADERS:X-Fruit-B=apple`；选择器改为 B|A 时预期 `REQUEST_HEADERS:X-Fruit-A=apple`。Rust 回归覆盖两种物理顺序、两种选择器方向以及 `msg` 和 `logdata`。既有测试保留单 keyed 值、单选择器重复顺序、混合命中/未命中、缺失/小写拼写以及响应对照；未更改响应实现。早先 #816 配对用例还覆盖 none/lowercase、新事务/缺失、正负标签控制及后续 TX 读取。

修正只针对普通 keyed 请求头选择器的直接 `MATCHED_VAR_NAME`/`MATCHED_VAR` 上下文：按选择器索引推进，同一选择器组保留首个成功候选。无键、`*_NAMES`、链规则及响应选择不在此变更范围。此前 interleaved 回归错误地预期首个选择器；因与实测原版行为冲突，现已修订。

复现命令与英文一致。作者工作版本上，焦点测试 8 项通过、锁定 workspace 测试（含文档测试）通过、workspace 全目标 Clippy 禁警告通过、nightly 格式检查及 `git diff --check` 通过。原版来源结果引用已公开的独立报告；本轮未重新编译/运行 C++ 客户端，不声称本轮新增配对执行。未声称覆盖率、随机测试、官方全套测试或修复后的独立审查。未修改响应代码、FFI、unsafe、依赖、策略/安全逻辑，也无外部流量。结论仅限实测合成普通 keyed 请求头行为，不推广到未测选择器顺序。
