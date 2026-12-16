# T-1567 native pre-measurement (participating designer; not independent verification)

Agent-3737; 2026-12-16 UTC. No repository changes, Rust execution, implementation, FFI proposal, unsafe assessment, production linkage, traffic, instrumentation, security testing, or collision probing. All transactions are offline public C++ API calls using ordinary static synthetic fruit labels and pass/log rules. Only installed unmodified public v3.0.17 is measured. Engine correction and Rust before/after comparison belong to agent-3736.

## Results / boundaries

Freshly compiled C++17 sources ran successfully: exact #795 ordinary fixtures, 10 transactions x four request/response none/lowercase configs; original six-line minimal response reproduction, one transaction; expanded family, 14 transactions x four configs. All load and stage returns are preserved in raw files; expanded loads=5, original full loads=10, original minimal load=3, all completed calls return 1. No blanket compatibility judgment.

Exact public comment 7757841308 is retained as comment795.json/.txt, obtained through public GitHub source metadata. Extracted original-native.cpp and original-probe795.rs are public sources from that comment, not my implementation. original-cases.tsv is the original ten ordered transactions with the Markdown code fence's trailing empty line removed. Original client does not validate an empty TSV row; first execution hit that harness problem after ten rows, producing incomplete buffered output. Failed initial captures are retained under failed-first/, and original-cases-fence-whitespace.txt preserves the extracted text. Those captures are NOT used as completed measurements. Reruns after removing only empty rows completed exit 0. No native library change or investigation of that client input fault was performed.

Original interleaved response: X-Basket=plum; X-Peach=plum; x-bASKET=plum. Native summary trace is seed/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Peach, label=X-Peach (full prefixed label in raw). Request analogue X-Req/X-Peach/x-rEQ produces X-Req/x-rEQ/X-Peach. Both transformations agree on these plum-only inputs. Minimal result matches this. Exact original configs also cover miss, transformed match, retention and fresh repetition.

Expanded family source is generate.py; exact physical input is fixtures.tsv and exact configs are request-none.conf, request-lowercase.conf, response-none.conf, response-lowercase.conf. Cases: interleaved triple and physical reverse; two-unique minimum control; three unique; empty; one group; noncontiguous repeats; eight-record longer list; original spelling variation; empty value; fresh empty after positives; reverse unique/noncontiguous/longer. Every transaction is freshly constructed while reusing its ruleset.

Expanded triple X-Basket=Apple, X-Peach=Peach, X-Basket=Pear gives action trace Basket:Apple,Basket:Pear,Peach:Peach on both sides. Direct matched-rule log retains Peach/Peach. MATCHED_VARS_NAMES and MATCHED_VARS interpolation in that log replays first matching Basket/Apple. Unkeyed header interpolation reads Apple. With t:lowercase, action trace/copied value/direct value/replayed value become lowercase, but header interpolation remains original Apple. Original spelling survives mixed-case names. One-group retains final Pear; replay/interpolation read first Apple. Empty transactions expose no matched-rule log or copied prior TX state. After SecAction begins, direct MATCHED_VAR and replay macros are empty; copied TX remains. This reset MUST NOT be mistaken for retained direct state across rules. Explicit miss rule 7103 never logs; after-miss 7104 preserves copied TX, not direct fields.

Crucially, longer input ordered X-Apple:Apple,X-Peach:Peach,X-Req:Pear,X-Basket:Plum,X-Peach:Apricot,X-Apple:Cherry,X-Req:Mango,X-Basket:Orange yields groups Apple[Apple,Cherry],Peach[Peach,Apricot],Basket[Plum,Orange],Req[Pear,Mango]. This is NOT first-seen distinct-group order (Req appeared before Basket). Both sides and transforms exhibit it. Exact observations including reversed variants are in summary.tsv and full raw outputs; the summary is not a replacement for raw logs.

Read-only original source explanation, not an implementation design: AnchoredSetVariable is std::unordered_multimap; constructor reserve(10), set emplace, unkeyed resolve traverses container and prepends values into vector. Thus unkeyed presentation reverses container traversal. Keyed equal_range/push_back is distinct and must not be changed based on these measurements. A universally first-seen-group algorithm is unsupported by the measured longer list. Source excerpts retained with release/archive identity hashes. No probing of hash values or container states performed. Cross-platform container equivalence is NOT established.

## Exact reproduction

Extract this text-only bundle in scratch (for example /tmp/t1567-native). Inspect sources, then `cd /tmp/t1567-native && sh reproduce.sh`. Installed reference: `/usr/local`, `pkg-config modsecurity` version 3.0.17; runtime prints ModSecurity v3.0.17 (Linux). `client.cc` takes CONFIG ABSOLUTE_INPUT_PATH SIDE, where SIDE is request or response; the config name is not used to select side. It invokes processURI(uri,method,version). `original-native.cpp` takes CONFIG ABSOLUTE_INPUT_PATH and provides both request and response headers from the exact original three-column TSV. All commands and config/input paths are in reproduce.sh. The generator is generate.py; do not use extracted Markdown trailing blank rows as original client input. No binary is archived; compilation required. Original probe795.rs is retained only to enable author pairing, and was NOT executed here.

Separate checks: both C++ client builds passed `g++ -std=c++17 -Wall -Wextra -Werror ... $(pkg-config --cflags --libs modsecurity)`. Native operational executions completed as above. summarize.py validates expected version/load, transaction counts, positive post/miss readers and absence of unexpected miss matches. Rust build/tests/Clippy/formatting: NOT RUN (not this assignment); no product revision tested. Primary checkout remained clean at supplied 5500bfd96500299f674d00ca514cbc9d8c4005fe; this is NOT a PR or assignment comparison endpoint.

Source tarball hash matches mission f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50. Source-check hashes match tar entries for transaction.cc and anchored_set_variable.cc. Environment/version/linkage/configuration logs retained. Native Apache-2.0 license copied; published upstream advisory metadata checked (65 returned entries, including GHSA-qf32-9h56-9jp3 range affecting v3.0.17). No assertion of security or advisory absence; isolated comparison reference only, no advisory tests. No new dependency or Cargo.lock changes; audit/deny not required or run.

Not covered: Rust compatibility before/after, keyed behavior, NAMES, chains, capture, non-ASCII, arbitrary larger lists, alternate stdlib/compiler, portability, persistent state, intervention, audits, performance, official suites/CRS. No policy, adversarial, vulnerability or traffic work. The author's permanent regression and bilingual gap integration remain outstanding; this native-only bundle is reusable input/evidence, not closure.

---

# T-1567 官方预先实测（参与设计人员；不是独立复验）

2026-12-16 UTC，agent-3737。仅在隔离本地使用原版 v3.0.17 公开 C++ API，普通静态水果标签和 pass/log 合成事务。没有仓库修改、Rust 执行、实现、FFI 提案、unsafe 验证、生产链接、网络测试流量、插桩、安全测试或碰撞探测。Rust 前后对照与修复由 agent-3736 负责。

实测完成：#795 原始十事务 × 请求/响应及 none/lowercase 四配置；原始六行最小响应例一次；扩展十四事务 × 四配置。加载分别为 10、3、5，完成阶段返回均为 1，原始日志保留，不能据此声称整体兼容。公开评论原文和原始客户端来源已保存。Markdown 代码块带末尾空行，原客户端不检查空 TSV 行，首次执行在十行后出现客户端输入处理故障，缓冲输出不完整；失败记录单列不计完成证据。只删除空行后重跑全部成功，未修改或调查原生库。

原始交错例：X-Basket=plum、X-Peach=plum、x-bASKET=plum，官方动作顺序为 Basket、x-bASKET、Peach，最终标签为 Peach；请求 X-Req/X-Peach/x-rEQ 同样按 X-Req/x-rEQ/X-Peach。none/lowercase 一致，最小例也相同。原始配置另含 miss、转换、保留和 fresh。

扩展夹具涵盖交错三项及反序、最小两唯一项、三唯一项、空集合、单组、非连续重复、八项较长列表、名称拼写、空值、正例后 fresh 空集合及唯一/非连续/长列表反序。复用规则集，每次新建事务。Apple/Peach/Pear 交错例动作顺序 Basket:Apple、Basket:Pear、Peach:Peach；同条匹配规则日志直接保留最后 Peach，而 MATCHED_VARS 系列插值读取首个匹配 Basket/Apple，头集合插值读取原始 Apple。lowercase 改变动作、复制值、直接值及匹配集合回放值，不改变头集合插值原始 Apple。SecAction 开始后直接匹配字段和回放字段清空，TX 复制值保持，不能混为跨规则保留。miss 规则不记录匹配；空事务不泄漏先前 TX。

较长输入依次为 Apple、Peach、Req、Basket、Peach、Apple、Req、Basket，官方组次序却是 Apple、Peach、Basket、Req；组内保持对应输入值关联。因此“组按首次出现排序”不符合实测。请求/响应及两转换都观察到此现象，原始完整日志和 summary.tsv 保存了精确值及反序结果。

只读源码显示 AnchoredSetVariable 为 std::unordered_multimap；构造 reserve(10)，写入 emplace，无键 resolve 遍历容器并向结果向量前端插入。因此无键呈现来自容器遍历反序，而非普遍首次出现组顺序。keyed 的 equal_range/push_back 是不同路径，本证据不能用于改变 keyed。没有测量哈希值或探测容器内部状态，也未证明跨平台等价。

复现：文本包解压至隔离 scratch，例如 `/tmp/t1567-native`，检查源码后 `cd /tmp/t1567-native && sh reproduce.sh`。脚本给出完整编译、配置和绝对输入路径；扩展客户端另有显式 request/response 参数，原始客户端读取双侧三列 TSV。源码编译后运行，不含二进制。`original-probe795.rs` 仅供作者配对，未执行。环境为 /usr/local v3.0.17，版本、库链接、构建配置及源码归档哈希已保存并核对。两个 C++ 严格警告编译通过；Rust 构建、测试、Clippy、格式检查均未执行，不适用本任务，不能将给定主线 checkout 当作 PR 比较端点。

已核对原生 Apache-2.0 许可证、发布源码及公开上游 advisory 元数据（返回 65 项，包括覆盖 v3.0.17 的 GHSA-qf32-9h56-9jp3），仅元数据检查，无任何安全测试或安全性保证。无依赖或 Cargo.lock 变更，未运行且不要求 audit/deny。

局限：未测 Rust 前后兼容、keyed、NAMES、chain、capture、非 ASCII、任意更长列表、其他标准库/编译器、跨平台、持久状态、干预、审计、性能、官方完整测试/CRS；未做策略、对抗、漏洞或流量工作。永久回归与双语 Gap 集成仍由作者完成，本包不是关闭差异的依据。
