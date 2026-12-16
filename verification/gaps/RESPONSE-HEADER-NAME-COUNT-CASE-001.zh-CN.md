# RESPONSE_HEADERS_NAMES 正则计数：名称默认不区分大小写

- **类别/状态：** 语义差异；PR #976 实现修复。参与者配对测量在所记录的普通输入范围内一致；更广泛兼容性和独立确认仍待完成。
- **发现：** #968 合入后的源码 `e7d9167eed31c5f5a5ebca3d1a9c51c901f313f7`；公开 #968 评论 7781927531。
- **待测修复：** PR #976 head `e4be1b5857479c66be7547bc3bca6713af81cdf4`。先前 `ae5404fc8fbb9b64ea1d9ca6ea276beec3bc49f5` 的配对证据并非与此 head 源码等价，现已被取代。随后在精确 PR head 上重新构建并运行两端客户端。源码证据归档 ID `e55974ea-87ce-4518-abb3-86d47d6d0cbb`（SHA-256 `3432b15a767be105fcc630a0fedb235bde63fcbdecb28fbbbc580c3e299c961e`）。
- **规则/输入：** 公开评论中的 `ordinary.conf`、`ordinary.cases` 和 `ordinary.keys` 原样保存在 [`evidence/response-header-name-count-case-001.tar.gz`](evidence/response-header-name-count-case-001.tar.gz)。选择器 `&RESPONSE_HEADERS_NAMES:/^X-Lantern$/` 检查小写名称 `x-lantern=amber`；有序用例还包括精确名称命中、锚定近似名称不匹配、空值、重复出现（含空值）、缺失、延后添加和新事务。
- **修复前观测：** 未修改 ModSecurity v3.0.17 原生端计数为 1，Rust 为 0；39 个保留的 MSG/TX 快照中 5 个不同（小写名称阶段 1/2/3，以及延迟添加阶段 2/3）。其他六个计数控制均一致。
- **修复后配对结果：** 在精确 head `e4be1b5857479c66be7547bc3bca6713af81cdf4` 上，有序快照 **39/39 一致**。两端小写名称选择器计数均为 1；锚定近似名称和缺失均为 0；存在的空值计数为 1；三次重复（含空值）计数为 3。保留的结果还包括字面量选择器、总计数、消息、后续 TX 读取、添加时机和事务隔离观察。
- **参照环境：** 未修改安装版 ModSecurity v3.0.17；运行库 `/usr/local/lib/libmodsecurity.so.3` SHA-256 `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`；官方源码包 SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。Rust/Cargo 1.100.1；C++ 14.2.0；原生编译命令使用 `c++ -std=c++17 -Wall -Wextra` 与 `pkg-config --cflags --libs modsecurity`。产品 Cargo.lock SHA-256 `3521f3af5b8ee1bcf8b876ca85f2c63171c11e569a3f95b89534dbced5e43124`。
- **复现：** 源码证据归档 `e55974ea-87ce-4518-abb3-86d47d6d0cbb` 包括两端公开 API 客户端、相同物理夹具、客户端锁文件、原始 stdout/stderr、有序规范化观察、分析程序和命令清单。在指定的 `kon-modsec:swarm-v2` 环境恢复后，核对客户端使用的产品检出版本，运行清单中的原生和 `cargo run --locked` 命令，再运行 `python3 analyze.py`。配对命令均退出 0；分析器报告 39 个快照、零差异。精确源码、构建细节和哈希见归档 `versions.txt`。该精确 head 测量为参与者证据，而非独立验证；本报告不宣称普遍兼容或 Gap 已关闭。
- **PR head 单独回归：** `cargo test --locked -p modsec --test request_count`（24 项通过）；`cargo build --locked -p modsec` 通过。这些是 Rust 自测/构建，并非原生对照。
- **影响/限制：** 计数选择器的正则名称匹配现按默认不区分大小写处理，同时保留显式内联 PCRE 标志和字面量选择器。未处理另一项独立的 `RESPONSE_HEADERS` 值谓词差异。此变更未修改生产 unsafe 代码或原生排序辅助函数调用路径；当前 head 的影响分析不代表 §6.4 安全放行。未使用外部流量、真实策略、场景、插桩或 unsafe 探测。

- **§6.4 影响清单（精确 head e4）：** 生产差异仅修改 `crates/modsec/src/evaluate.rs` 中安全的 `RESPONSE_HEADERS_NAMES` 计数选择分支，并委托安全的 `target_list::Compiled::select`。没有新增或修改项目自有的 `unsafe fn`/方法、unsafe 块或 unsafe impl。此分支不进入 `variables::collection_indices`/原生排序 FFI 块或 detector FFI 块，也不改变其输入、不变量、生命周期或并发。因此此范围未发现受影响的 unsafe 对象。此项仅为影响分析，不代表其他对象的 §6.4 放行。
