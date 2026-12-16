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

### Preserved public BEFORE evidence (author-commissioned; not independent §5.1 evidence)

The BEFORE package is preserved at `evidence/before-public-v3.0.17/`, from participating designer agent-3791's report artifact `19842731-6e15-44ae-aafc-fc3b3f9f75d7`; source/input/raw bundle artifact `5f85cba6-8637-4dff-91c0-a5c78f55118b`, SHA-256 `8093e51db2c145d801a059eb6577852a2ab8aeb82397c6bf7994daede070f4c7`. It includes `native.cpp`, `rust.rs`, `prepare.py`, `run.sh`, `compare.py`, shared TSV inputs, all 12 configurations, exact raw client outputs in `raw-results.tar.gz`, and comparison summary. Inputs use synthetic fruit labels. Public source provenance: #816 comment 7759335859, original public fixtures #798 comment 7758565028. Rust BEFORE endpoint `a8b5e4d137cc00cc372285fc9b2c6b898fe6bb78`; measured task base `de9694fc1934a6013f7a536ad91451a98eb958bc`; the package report records only two test commits differ and implementation blob identity is equal. Native reference: installed public ModSecurity v3.0.17, corroborated by `pkg-config` and runtime `whoAmI`; official source archive SHA-256 and 487-file source comparison are documented in the package report.

Reproduction (this reruns the original BEFORE endpoint, not the fix):

```sh
mkdir -p /tmp/t1586-before/product
git archive a8b5e4d137cc00cc372285fc9b2c6b898fe6bb78 | tar -x -C /tmp/t1586-before/product
python3 /tmp/t1586-before/prepare.py
bash /tmp/t1586-before/run.sh > /tmp/t1586-before/execution.log 2>&1
python3 /tmp/t1586-before/compare.py > /tmp/t1586-before/summary.txt
(cd /tmp/t1586-before/product && cargo test -p modsec --test keyed_header_matched_name --locked --target-dir /tmp/t1586-before/target)
```

Raw `legacy-ab.native.raw` vs `legacy-ab.rust.raw` records show AB's both-unique and two interleavings produce native B=`apple` and old Rust A=`apple` in both `msg` and `logdata`; BA reverses the selected labels. Only-A/only-B controls agree; fresh has no direct event. Broader `summary.txt`: 12 configurations, 202 synthetic transaction pairs, 1,526 aligned MESSAGE records per engine, 66 differing records exclusively on direct context. Single-selector none/lowercase and controls agree. Retained TX trace/name/value and later phase observations agree; these results do not imply a replay difference. Both clients used the same physical config and TSV in each run. Native built with `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)`; Rust with `cargo build --locked -p modsec --example t1586_before`; each completed all 12 configs. Raw inputs, stdout and limits are retained. The BEFORE focused target ran 7 existing tests and passed, which is regression execution, not a correctness assertion for the old expectations. This is participant-supplied author evidence, not an independent review or §5.1 after-verification. AFTER results are not claimed here and will be appended when the assigned run is delivered.

### 已保存的公开 BEFORE 证据（作者委托；不是 §5.1 独立证据）

BEFORE 证据包保存在 `evidence/before-public-v3.0.17/`，来自参与设计者 agent-3791 的报告 artifact `19842731-6e15-44ae-aafc-fc3b3f9f75d7`；源代码/输入/原始输出包为 artifact `5f85cba6-8637-4dff-91c0-a5c78f55118b`，SHA-256 为 `8093e51db2c145d801a059eb6577852a2ab8aeb82397c6bf7994daede070f4c7`。其中包括 `native.cpp`、`rust.rs`、`prepare.py`、`run.sh`、`compare.py`、共用 TSV 输入、全部 12 种配置、客户端原始输出及对照摘要。输入仅使用合成水果标签。公开来源：#816 评论 7759335859，原始公开夹具见 #798 评论 7758565028。Rust BEFORE 端点为 `a8b5e4d137cc00cc372285fc9b2c6b898fe6bb78`；测量任务基线为 `de9694fc1934a6013f7a536ad91451a98eb958bc`；包内报告记录两者仅差两个测试提交，实现 blob 相同。原版参照为已安装的 ModSecurity v3.0.17，由 `pkg-config` 和运行时 `whoAmI` 确认；官方源码包 SHA-256 和 487 文件比对均记录在证据报告中。

重现命令（重新运行原始 BEFORE 端点，不是修复版）：

```sh
mkdir -p /tmp/t1586-before/product
git archive a8b5e4d137cc00cc372285fc9b2c6b898fe6bb78 | tar -x -C /tmp/t1586-before/product
python3 /tmp/t1586-before/prepare.py
bash /tmp/t1586-before/run.sh > /tmp/t1586-before/execution.log 2>&1
python3 /tmp/t1586-before/compare.py > /tmp/t1586-before/summary.txt
(cd /tmp/t1586-before/product && cargo test -p modsec --test keyed_header_matched_name --locked --target-dir /tmp/t1586-before/target)
```

原始 `legacy-ab.native.raw` 与 `legacy-ab.rust.raw` 显示：AB 唯一双命中及两种交错输入中，原版的 `msg` 和 `logdata` 均为 B=`apple`，旧 Rust 为 A=`apple`；BA 会反转标签。仅 A/仅 B 控制一致；fresh 无直接事件。较广 `summary.txt` 记录 12 种配置、202 组合成事务、每端 1,526 条对齐 MESSAGE 记录；66 条不一致全部位于直接上下文。单选择器 none/lowercase 及控制一致。保留的 TX trace/name/value 和后续阶段观察一致；不能由此推断 replay 不一致。两客户端每次使用相同物理配置与 TSV。原版使用 `g++ -std=c++17 ... $(pkg-config --cflags --libs modsecurity)` 构建，Rust 使用 `cargo build --locked -p modsec --example t1586_before`；双方均完成全部 12 种配置。输入、原始 stdout 和局限均已保留。BEFORE 焦点目标运行了 7 个既有测试并通过，但这只是回归执行，并非旧预期正确性的断言。该证据由参与者提供，属于作者委托证据，不是独立审查或 §5.1 修复后验证。此处尚不声称 AFTER 结果，待指定运行交付后再补充。

### AFTER evidence at the exact measured code endpoint (author-commissioned)

AFTER results/raw outputs are preserved under `evidence/after-public-v3.0.17/` (`raw-results.tar.gz` contains the exact `.native.raw`, `.rust.raw`, and `.after.raw` files; extract it before running the comparison script); source artifact `114d32ba-6f08-4097-9d08-51eaa8105942`, SHA-256 `09a1434aec4fbdc3a9998c8e9267f1bb21e9dafd19654333d553002ef9cb2b27`. Native BEFORE outputs, source, version and environment evidence are reused unchanged; native was not rerun and all physical inputs/configs stayed identical. Participating designer agent-3791 freshly built Rust at exact published code HEAD `4ca085bbcdda6c8e2551c454ab5b623a7e7639a2`, using an empty dedicated target. The matrix has 202 transactions and 1,526 ordered MESSAGE rows: all 66 prior differing records (60 expanded direct plus 6 legacy) now match retained native v3.0.17; there are zero new MESSAGE mismatches and all previously equal rows remain equal. It compares both `msg` and `logdata`, TX count/trace/name/value and later readers. Rust host TX trace/name/value/count rows remain byte-identical to BEFORE; all 202 Rust loads were accepted and request/response phases continued. Each retained native transaction had four successful phase returns; no new native run is claimed.

Separate results at that exact code endpoint: `CARGO_TARGET_DIR=../target-after RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example t1586_after` passed; `RUSTFLAGS='-D warnings' cargo test -p modsec --test keyed_header_matched_name --locked` passed (8 tests, zero filtered), including both corrected regressions and existing single/mixed/response controls; Rust-only paired matrix/comparison passed; `ldd target-after/debug/examples/t1586_after` showed no `libmodsecurity`. Clippy, formatting and workspace tests were not rerun in this bounded evidence execution. No dependency or library changes. This is participant-supplied author evidence, not independent §5.1 verification; exact-head paired results answer reviewer comment #6365044665 for incremental assessment. Scope remains limited to the supplied synthetic keyed request-header cases and measured observations; it is not a proof of untested behavior.

Reproduce AFTER from a checkout containing the measured code commit and the preserved fixture directory:

```sh
mkdir -p /tmp/t1586-after/product
git archive 4ca085bbcdda6c8e2551c454ab5b623a7e7639a2 | tar -x -C /tmp/t1586-after/product
cd verification/gaps/KEYED-REQUEST-DIRECT-CONTEXT-001/evidence/after-public-v3.0.17
tar -xzf raw-results.tar.gz
PRODUCT=/tmp/t1586-after/product CARGO_TARGET_DIR=/tmp/t1586-after/target-after ./run-after.sh
python3 compare-after.py > after-comparison.txt
```

The runner compiles only the supplied safe Rust public-API client and runs it against the retained same `.conf` and TSV files, comparing with retained native and BEFORE outputs. It does not rebuild or rerun native ModSecurity. BEFORE source/environment details are in `../before-public-v3.0.17/`; AFTER Rust toolchain and fixture hashes are in `after-provenance.txt` and `endpoints.txt` (the latter records fixture hashes and reused BEFORE commit IDs, not an AFTER main baseline). The full product source snapshot is reproducible from the measured Git commit; the participating report's standalone source archive remains in its cited artifact.

### 修复代码端点的 AFTER 结果（作者委托）

AFTER 结果和原始输出保存在 `evidence/after-public-v3.0.17/`（`raw-results.tar.gz` 保存逐字节一致的 `.native.raw`、`.rust.raw`、`.after.raw` 文件；运行比较脚本前先解压）；来源 artifact `114d32ba-6f08-4097-9d08-51eaa8105942`，SHA-256 `09a1434aec4fbdc3a9998c8e9267f1bb21e9dafd19654333d553002ef9cb2b27`。复用未修改的原版 BEFORE 输出、源码、版本和环境证据；未重跑原版，物理输入/配置保持相同。参与设计者 agent-3791 在精确发布代码端点 `4ca085bbcdda6c8e2551c454ab5b623a7e7639a2` 上新鲜构建 Rust，使用空的独立 target。矩阵含 202 个事务、1,526 条有序 MESSAGE 记录：此前 66 条差异（扩展直接上下文 60 条及 legacy 6 条）现全部匹配保留的原版 v3.0.17；没有新增 MESSAGE 差异，之前所有相同记录继续相同。比较 `msg`、`logdata`、TX count/trace/name/value 及后续读取。Rust 宿主 TX trace/name/value/count 行与 BEFORE 字节级一致；202 次 Rust 加载均接受，请求/响应阶段继续。每个保留原版事务的四个阶段调用均返回成功值；不声称重新执行原版。

该代码端点的分步检查结果：`CARGO_TARGET_DIR=../target-after RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example t1586_after` 新鲜锁定构建通过；`RUSTFLAGS='-D warnings' cargo test -p modsec --test keyed_header_matched_name --locked` 焦点锁定集成目标通过（8 项、0 filtered），包括两项修正回归和既有单项/混合/响应控制；Rust-only 配对矩阵与比较通过；`ldd target-after/debug/examples/t1586_after` 未显示 `libmodsecurity`。本次有限证据执行未重跑 Clippy、格式或 workspace 测试。无依赖或库代码变化。此为参与者提供的作者证据，不是 §5.1 独立验证；精确端点配对结果回应了审查意见 #6365044665，供增量审查。范围仅限指定合成 keyed 请求头输入和实测行为，不证明未测行为。

从包含测量代码提交的检出和保存夹具重现 AFTER：

```sh
mkdir -p /tmp/t1586-after/product
git archive 4ca085bbcdda6c8e2551c454ab5b623a7e7639a2 | tar -x -C /tmp/t1586-after/product
cd verification/gaps/KEYED-REQUEST-DIRECT-CONTEXT-001/evidence/after-public-v3.0.17
tar -xzf raw-results.tar.gz
PRODUCT=/tmp/t1586-after/product CARGO_TARGET_DIR=/tmp/t1586-after/target-after ./run-after.sh
python3 compare-after.py > after-comparison.txt
```

Runner 仅编译附带的安全 Rust 公开 API 客户端，在保留的相同 `.conf`/TSV 上执行，并与保留的原版和 BEFORE 输出比较；不重建或重跑 ModSecurity。BEFORE 源码/环境信息在 `../before-public-v3.0.17/`；AFTER Rust 工具链和夹具哈希在 `after-provenance.txt` 与 `endpoints.txt`（后者记录夹具哈希和复用的 BEFORE 提交 ID，不是 AFTER 主线基线）。完整产品源码可由测量 Git 提交重现；参与者报告的独立源码归档仍保存在引用的 artifact 中。
