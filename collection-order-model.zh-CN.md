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
物理出现项不会去重，
也不会与原始拼写和值分离。出现项链表由 `BTreeMap` 按相等键和桶索引，
因此加法哈希碰撞不会导致桶内线性扫描。重哈希只重连已有索引，最后反向
遍历输出投影。存储为 O(名称总字节数 + 出现项数)；每项地图操作需
O(log n) 次比较（另计字节比较成本），几何增长使重哈希遍历摊销 O(n)。
合法空输入返回空顺序。

观测到的增长链以 reserve(10) 的 11 桶起步，负载因子为 1。记录的增长链
适用于已测 64 位参考环境。32 位观测不可用，因此不声称与 GNU 32 位等价；
若策略值无法表示，Rust 实现通过 checked conversion 返回不可用，而非猜测
顺序。尚未针对其他 GNU 版本进行测量。

旧 CXX bridge 已移除。审计头序列化现在与规则侧头投影共用
`collection_order::indices` 后端，不再保留按大小限制的并行顺序近似。受影响的本地边界对象包括
`header_bridge::ffi::header_indices`、生成的 CXX 借用切片/所有权向量转换、
结果解码器和 native `header_indices`。公共后端 `collection_indices` 被元数据
投影、保留的 logdata、响应模式排序、斜杠候选排序、请求/头名称投影以及头
目标更新和宏消费者共用。这是可达性清单，不是 §6.4 独立 Safety 证据；本次
未修改其他引擎 FFI 边界。

最终实现检查点 `faeb4d411b4a78b46bfb91368ac22dce750a6057` 的以下检查通过：
`cargo test --workspace --locked`，`cargo test -p modsec --test request_fields
--locked`（148 项通过），`cargo test -p modsec --test early_response_headers
--locked`（90 项通过），`cargo test -p modsec --test request_count --locked`
（162 项通过），`cargo test -p modsec --test target_update --locked`（113 项
通过），`cargo test -p modsec --test phase1 --locked three_independent_transactions`
（1 项通过），`cargo build --locked -p modsec`，
`cargo clippy --locked -p modsec --all-targets -- -D warnings` 和
`cargo +nightly fmt --all -- --check`。新增两个模型测试前，库目标 286 项通过；
之后模型过滤测试两项均通过。这些测试不能证明顺序完全等价。模型策略仍需
独立的完整测量序列比较，并需要独立代码审查和 §6.4 Safety 审查。
