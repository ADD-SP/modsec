# Header-order bridge ownership and fallibility

The private CXX bridge synchronously borrows immutable flattened header-name bytes and offsets. Rust allocates and initializes the exact-size index vector before crossing the bridge, then transfers that owned vector through the generated shared `HeaderOrder` value. Native code writes only within that allocation; it does not grow a Rust vector or retain input pointers. `Ready` with zero indices is a successful empty projection. `Unavailable` is distinct and is decoded to `None` at the Rust boundary. Callers retain their existing distinct fallbacks: header collections and plural header-name users use insertion order, while plural metadata selection remains unavailable and follows its pre-existing caller behavior.

C++ preserves the host C++17 `unordered_multimap` implementation, hash/equality, reserve policy, insertion order, iteration and reversal. This is host-library-specific ordering, not a platform-independent guarantee. Catchable C++ exceptions are contained locally as `Unavailable`; exception text is not transported. Rust allocation exhaustion is not made recoverable, and this does not claim universal exception/failure safety. Rust-owned output allocation now occurs before native work and is initialized, so allocation timing differs. No public API behavior or dependency version is intentionally changed.

Affected project-authored FFI objects on this change: the generated CXX `ffi::header_indices` declaration and its C++ implementation, plus safe Rust `decode_order` and `variables::collection_indices` call path. The project-authored C++ exception boundary is also affected. No unsafe Rust function, block, or impl is added. Existing `cxx` 1.0.195 / `cxx-build` 1.0.195 and C++17 toolchain remain; no dependencies are added. The existing locked dependency admission and licensing/advisory/source records in `crates/modsec/DEPENDENCIES.md` apply. This preserves standard-library-only native linkage and does not link libmodsecurity.

# 头顺序桥接的所有权与失败处理

私有 CXX 桥接同步借用不可变的扁平化名称字节和偏移量。Rust 在跨越桥接前分配并初始化精确大小的索引向量，再通过生成的共享 `HeaderOrder` 值转移该向量的所有权。原生代码仅写入该既有分配，不扩展 Rust 向量，也不保留输入指针。`Ready` 且索引为空表示成功的空投影；`Unavailable` 则在 Rust 边界解码为 `None`。调用方保留原有不同回退：头集合和复数头名称用户使用插入顺序；复数元数据选择仍保持不可用，并遵循原调用方行为。

C++ 保留宿主 C++17 `unordered_multimap` 实现、哈希/相等规则、reserve 策略、插入顺序、迭代和反转。这是宿主库特定顺序，不是跨平台保证。可捕获的 C++ 异常在本地转换为 `Unavailable`，不传输异常文本。这不会使 Rust 分配耗尽变为可恢复，也不声称普遍异常/失败安全。Rust 所有的输出分配提前到原生工作之前并初始化，因此分配时机有所变化。不有意改变公开 API 行为或依赖版本。

本次受影响的项目自有 FFI 对象：生成的 CXX `ffi::header_indices` 声明及其 C++ 实现，以及安全 Rust `decode_order` 和 `variables::collection_indices` 调用路径。项目自有 C++ 异常边界亦受影响。本次未新增 unsafe Rust 函数、块或 impl。继续使用现有 `cxx` 1.0.195、`cxx-build` 1.0.195 与 C++17 工具链；未新增依赖。适用既有 `crates/modsec/DEPENDENCIES.md` 中锁定依赖准入、许可/公告/来源记录。继续仅链接标准库，不链接 libmodsecurity。
