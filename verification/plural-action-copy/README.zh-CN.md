# T-2656 作者对照

状态：已实现，待独立复验。基线
`ce2ace480e65aad1dc8fee13a05b2c7f72cf98b9`；代码与测试检查点
`ea33226baf342c0351ebef746fffc6605c8eeb71`。以下是作者观察，不是独立兼容性或安全放行结论。

## 范围与结果

十份本地合成配置分别复用规则集创建 POST/GET/POST 独立事务，与未修改的
v3.0.17 在加载接受、阶段继续且无干预、有序回调及保留规则 ID/消息/数据上相符。
../tx-pattern-order/plural/ 的两份原反例使用已有原版证据与修复后新 Rust 输出也相符。
没有外部流量、畸形 HTTP、检测器测试或原版插桩。

复数宏复制首个选中名称；单数宏仍复制最后成功候选。反序改变胜者；重复更新不改变；
保留原拼写；大写模式不区分大小写匹配裸键；限定名称或空选择不执行动作。
另含 whole-TX、指定键及首候选被操作符过滤的控制例。输入旁保留原版原始输出，
rust.out 包含十二份配置，comparison.out 列出实测相符项。只将 Rust 缺省 logdata
的 None 对应为原版空字符串，忽略语言包装格式而不忽略消息字节或事件顺序。
原版 intervention=false 时 status=0 表示无干预，不是宿主发出的 HTTP 状态；
对应 Rust Continue。

## 复现与环境

仓库根目录运行的完整命令见同目录 README.md 的代码块；依次使用 pkg-config、
现有 native.cpp 公共 API 客户端、tx_pattern_order Rust 示例、五项定向消息测试、
65 项 TX 标签控制、§2.1 GET/POST/GET、nightly fmt 与指定 Clippy 命令。
环境为 rustc/cargo 1.100.1、nightly rustfmt 1.12.0（2026-12-11）、x86_64 Linux GNU；
继承目标 -D warnings，Cargo.lock 不变。原版 pkg-config 与运行时均为 3.0.17。
官方压缩包 SHA-256：
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50。
既有原版控制还保存在制品 e1226bf6-9416-4f36-b341-94dd927cefaa。

上述 5、65、1 项定向测试通过，fmt 与 Clippy 通过；未跑整个工作区。
create_container(clean=true) 禁用预热及共享 sccache，运行
cargo build -p modsec --locked 通过。该容器只检出基线，故构建前逐字节复制
检查点的两份 Rust 改动文件；完整环境、编译日志与哈希在制品
b7fc6aa3-f905-4cca-80b5-cf98c2fc32ac。evaluate.rs 的 SHA-256 为
7f0c2ddfb95119318e04bcf887a29a120ada392f88e533e6edb8e5ea34988917；
测试文件为 acc806f19d054a5077612b5fcbc07b8d6ca338bfa65fb9f7390474243e9ea4b3。

额外运行完整 message_logging 目标得到 250 项通过，1 项已有失败：
debug_log_level::invalid_or_out_of_scope_debug_levels_are_rejected 在第 96 行
因接受 "13" 失败。在临时容器将两份源码恢复为未修改基线，单独运行同一过滤测试
仍退出 101。基线证据制品 4179d66c-d500-4e02-82e3-9a02507c9ac3。
未弱化断言，也未修改无关的 debug-level 加载。

## §6.4 清单与可达性事实

修改的安全函数 modsec::evaluate::request_headers 在普通正向单模式或 whole TX
动作阶段保留已有的自持有 Option<(Vec<u8>, Vec<u8>)，而不再清空。
间接受影响的安全函数包括 modsec::evaluate::apply_assignment 及
modsec::state::TransactionState::{set_plural_matched,
expand_bytes_with_context_inner_and_plural_fallback}；宏现在读集合投影而非单数后备。
签名、所有权、生命周期、trait 实现及依赖均未改变，也未新增 unsafe 对象。

项目 unsafe 仍限于 modsec::detector::{detect_sqli,detect_xss} 调用既有 C 桥。
函数、契约及调度未改，投影/赋值本身不调用它们；但任意后续规则可能将修正后的 TX
字节交给包括检测器在内的操作符，因此下游数据流可达，本次未独立测试。
PCRE2 仍通过未改的依赖安全 API 使用。无 unsafe fn/impl/block、裸指针所有权、
FFI 包装或调用者义务的增改。这仅为实现清单，不是安全裁决；
独立范围评估与证据仍由审查者及 Driver 安排。未宣称全面兼容，也未关闭 Gap。

## 同步主线后的验证

已无冲突合入当前主线 ef6e9b41b427c1f2c9091473ac29f71cad4be730，
合并检查点为 36deb0bccfef384018bedfbaf4b6df2beb8d3671。主线另行修正了上述
debug-level 断言，T-2656 没有修改该行为。合并后 254 项 message_logging、
65 项 TX 标签控制和 §2.1 测试全部通过，fmt 与 Clippy 通过；
十二份对照的 Rust 输出与比较结果逐字节不变。第二个 clean=true 容器使用
本地 Git bundle 检出该精确合并 SHA，工作区干净，不使用预热或共享 sccache，
锁定构建受影响 crate 通过；完整日志制品：
61b38652-2a9d-4fe4-a880-1862b3a0f7a3。随后仅更新文档，不改变已测源码。

## 实际合并冲突的解决（2026-12-18）

GitHub 因实际冲突拒绝合并此前已获批准的 head 后，已合入主线
c55a45ed62fbd589c927dbda9f6dbe2d0707fcea，合并检查点为
c10db92cd38697645c25cbc6f842dc5bb22588ed。唯一冲突是
matched_vars_names_message.rs 中相邻新增的测试；保留了复数 TX 顺序回归及
主线原始查询模式/消息目标回归，分别保留测试标记。生产代码自动合并保留两条
投影条件。相对此主线，生产差异仍仅为 request_headers 中的
ordinary_tx_projection 及其条件；上述 §6.4 清单与可达性对该差异不变，
不代表新 head 已通过独立安全核验。

上述精确检查点的 job-0000000000004727 使用前述命令全部通过：
message_logging 265 项、label_semantics tx_ 65 项、§2.1 1 项；
nightly fmt 和锁定依赖的 modsec 全目标 Clippy 均通过。完整日志制品：
aafcd217-a4b2-4384-b991-c9d616c7fadc。
另一个 clean=true 容器（无预热/共享 sccache）通过本地 Git bundle 检出精确
检查点，工作区干净，cargo build -p modsec --locked 通过；版本、环境及完整
构建日志制品：1f02a418-81aa-4d03-845f-fd08a7e74d15。
PR 差异未改变依赖或 unsafe 契约。随后仅更新此双语报告；请求增量独立审查和
新 head 的独立安全核验，Gap 独立复验仍待完成。
