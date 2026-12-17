# Header-order bridge ownership and fallibility

> Historical record for the removed CXX implementation. The bridge and
> `header_index_order.cpp` were deleted in commit `d611f2c39`; current ordering
> is the safe shared Rust model documented in `collection-order-model.md`.
> This contract and object inventory are not current implementation or §6.4
> Safety evidence.

The private CXX bridge synchronously borrows immutable flattened header-name bytes and offsets. Rust allocates and initializes the exact-size index vector before crossing the bridge, then transfers that owned vector through the generated shared `HeaderOrder` value. Native code writes only within that allocation; it does not grow a Rust vector or retain input pointers. `Ready` with zero indices is a successful empty projection. `Unavailable` is distinct and is decoded to `None` at the Rust boundary. Callers retain their existing distinct fallbacks: header collections and plural header-name users use insertion order, while plural metadata selection remains unavailable and follows its pre-existing caller behavior.

C++ preserves the host C++17 `unordered_multimap` implementation, hash/equality, reserve policy, insertion order, iteration and reversal. This is host-library-specific ordering, not a platform-independent guarantee. Catchable C++ exceptions are contained locally as `Unavailable`; exception text is not transported. Rust allocation exhaustion is not made recoverable, and this does not claim universal exception/failure safety. Rust-owned output allocation now occurs before native work and is initialized, so allocation timing differs. No public API behavior or dependency version is intentionally changed.

Affected project-authored FFI objects on this change: the generated CXX `ffi::header_indices` declaration and its C++ implementation, plus safe Rust `decode_order` and `variables::collection_indices` call path. The project-authored C++ exception boundary is also affected. No unsafe Rust function, block, or impl is added. Existing `cxx` 1.0.195 / `cxx-build` 1.0.195 and C++17 toolchain remain; no dependencies are added. The existing locked dependency admission and licensing/advisory/source records in `crates/modsec/DEPENDENCIES.md` apply. This preserves standard-library-only native linkage and does not link libmodsecurity.

# 头顺序桥接的所有权与失败处理

> 此文档是已移除 CXX 实现的历史记录。该桥接和
> `header_index_order.cpp` 已在提交 `d611f2c39` 删除；当前顺序由
> `collection-order-model.zh-CN.md` 记录的安全共享 Rust 模型提供。本契约和
> 对象清单不代表当前实现或 §6.4 Safety 证据。

私有 CXX 桥接同步借用不可变的扁平化名称字节和偏移量。Rust 在跨越桥接前分配并初始化精确大小的索引向量，再通过生成的共享 `HeaderOrder` 值转移该向量的所有权。原生代码仅写入该既有分配，不扩展 Rust 向量，也不保留输入指针。`Ready` 且索引为空表示成功的空投影；`Unavailable` 则在 Rust 边界解码为 `None`。调用方保留原有不同回退：头集合和复数头名称用户使用插入顺序；复数元数据选择仍保持不可用，并遵循原调用方行为。

C++ 保留宿主 C++17 `unordered_multimap` 实现、哈希/相等规则、reserve 策略、插入顺序、迭代和反转。这是宿主库特定顺序，不是跨平台保证。可捕获的 C++ 异常在本地转换为 `Unavailable`，不传输异常文本。这不会使 Rust 分配耗尽变为可恢复，也不声称普遍异常/失败安全。Rust 所有的输出分配提前到原生工作之前并初始化，因此分配时机有所变化。不有意改变公开 API 行为或依赖版本。

本次受影响的项目自有 FFI 对象：生成的 CXX `ffi::header_indices` 声明及其 C++ 实现，以及安全 Rust `decode_order` 和 `variables::collection_indices` 调用路径。项目自有 C++ 异常边界亦受影响。本次未新增 unsafe Rust 函数、块或 impl。继续使用现有 `cxx` 1.0.195、`cxx-build` 1.0.195 与 C++17 工具链；未新增依赖。适用既有 `crates/modsec/DEPENDENCIES.md` 中锁定依赖准入、许可/公告/来源记录。继续仅链接标准库，不链接 libmodsecurity。

## Build policy and review inventory

Build and verification use the existing `Cargo.lock` with `--locked`; CXX build integration compiles this helper as C++17 using the host standard library. The pinned CXX crates are necessary for the existing safe generated bridge and its shared typed result; no alternative transport or new dependency is introduced. The public project dependency/advisory/license provenance remains the existing recorded evidence; this change makes no fresh audit claim.

For the published revision, the affected-object inventory is: `modsec::header_bridge::ffi::header_indices` (the CXX declaration in the existing `unsafe extern "C++"` block); C++ `header_indices` in `crates/modsec/header_index_order.cpp`; safe Rust `header_bridge::decode_order`; and safe Rust `variables::collection_indices`, with its existing safe callers `variables::headers`, `variables::header_names`, and `evaluate::plural_metadata_match`. No new unsafe function, unsafe block, or unsafe impl is authored; the bridge's pre-existing unsafe extern block is modified and its declaration has an adjacent SAFETY explanation. The independent §6.4 per-object evidence remains pending and is not replaced by this inventory.

## 构建策略与审查对象清单

构建和验证使用现有 `Cargo.lock` 并指定 `--locked`；CXX 构建集成以 C++17 编译该辅助代码，并使用宿主标准库。固定版本的 CXX crate 用于现有安全生成桥接及共享类型结果；不引入替代传输或新依赖。项目依赖/公告/许可来源仍依据既有记录；本次不声称进行了新的审计。

已发布修订的受影响对象清单：`modsec::header_bridge::ffi::header_indices`（现有 `unsafe extern "C++"` 块中的 CXX 声明）；`crates/modsec/header_index_order.cpp` 中的 C++ `header_indices`；安全 Rust `header_bridge::decode_order`；安全 Rust `variables::collection_indices`，及其既有安全调用方 `variables::headers`、`variables::header_names` 和 `evaluate::plural_metadata_match`。本次未编写新的 unsafe 函数、unsafe 块或 unsafe impl；修改了既有 unsafe extern 块，并在声明旁提供 SAFETY 说明。独立 §6.4 逐对象证据仍待完成，本清单不替代该证据。
