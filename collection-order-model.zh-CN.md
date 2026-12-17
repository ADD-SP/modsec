# 集合顺序模型

引擎使用独立编写的安全 Rust 模型，替代此前由 C++ unordered multimap
提供的物理出现项投影。兼容性目标为实测 x86_64 GNU libstdc++ 14.2；C++
标准本身及本模型均不承诺兼容其他库。GNU 策略常量由独立探针进行数值
观测；没有复制 GNU 源码实现或素数表。观测来源与有限比较数据保存在设计
artifact `a2b801c0-19ef-4829-a19e-e937706fdeb6` 和实验 artifact
`986dff46-a508-43ff-ac46-80f7e714af05`。

名称按字节串处理。哈希对 ASCII 折叠后的无符号字节求和，并以 wrapping
`u64` 运算，再按选定桶数取模；桶编号和策略阈值也使用 `u64`。此设计避免
所选策略随 Rust 目标指针宽度变化。分配前会对逻辑输入名称字节总量执行
checked sum，算术溢出时返回不可用。相等比较逐字节 ASCII 不区分大小写。
物理出现项不会去重，也不会与原始拼写和值分离。出现项链表由 `BTreeMap` 按相等键和桶索引，
因此加法哈希碰撞不会导致桶内线性扫描。重哈希只重连已有索引，最后反向
遍历输出投影。存储为 O(名称总字节数 + 出现项数)；每项地图操作需
O(log n) 次比较（另计字节比较成本），几何增长使重哈希遍历摊销 O(n)。
合法空输入返回空顺序。

观测到的增长链以 reserve(10) 的 11 桶起步，负载因子为 1。在支持的 32/64
位 Rust 目标上均使用该固定模型策略；32 位 GNU 参考不可用，因此不声称与
GNU 32 位等价。物理索引转为固定宽度策略计数时会检查；不可表示时返回不可用，
而非猜测顺序。尚未针对其他 GNU 版本进行测量。

本 A2 变更删除了旧 CXX bridge：项目自有对象
`header_bridge::ffi::header_indices`、生成的 CXX 借用切片/所有权向量边界及
解码器、native `header_indices` 均已从生产树移除。审计头序列化与规则侧头投影
现共用 `collection_order::indices`，不再有并行顺序模型。受影响的安全 Rust
可达路径包括元数据投影和保留 logdata（`evaluate::plural_metadata_match`、
`native_ordered_matches`）、响应模式排序（`native_order_indices`）、斜杠候选
排序、请求/头名称投影、头目标更新/宏，以及审计序列化（`native_header_order`）。
此处记录边界变化和间接消费者，不是独立 §6.4 Safety 证据。本次未新增 unsafe
代码或 FFI，也未修改其他引擎 FFI 边界。

在检查点 `f4ba83c1e5493adf6521e235c3a7d7ebd6845016` 上，针对已提交模型源代码
（SHA-256 `51718812d75f3a01017d6a96bd580f160bc5ad5b823ac53cb39c5ef010ff2f71`）
重跑了有限实验 artifact `986dff46-a508-43ff-ac46-80f7e714af05`（SHA-256
`9abfc53bc628c0f5ae8c224195b3e4a2ef64803c92655fe6e03b89f907c39e96`）。独立小型
驱动以 `rustc --edition=2024 -D warnings` 编译该源代码，运行全部 552 行保留输入；
`cmp` 验证完整有序输出同时匹配保留的索引模型和独立 GNU 参考输出。此处复用实验
固定输入和参考输出，是有限证据，不是新原生测量或完全等价证明。

在 `f4ba83c1e5493adf6521e235c3a7d7ebd6845016` 上通过：
`cargo test --workspace --locked`；`cargo test -p modsec --lib --locked`（289 项）；
分组测试 `request_fields`（148）、`early_response_headers`（90）、`request_count`
（162）、`target_update`（113）、`phase1 three_independent_transactions`（1）；
锁定依赖 `cargo build -p modsec`；锁定依赖 `cargo clippy -p modsec --all-targets
-- -D warnings`；以及 `cargo +nightly fmt --all -- --check`。证据仅覆盖已测
x86_64 GNU 14.2 参考行和已测试 Rust 路径。仍需当前 head 的独立代码审查及 §6.4
Safety 评估。
