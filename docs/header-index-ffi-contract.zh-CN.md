# Header-index 辅助函数：构建与指针契约

本文记录用于复现原生头部顺序的私有 Rust/C++ 边界。它不是公开 ABI，
不能替代 §6.4 证据，也不表示所有受支持目标均已独立验证。

## 构建与类型对应

`crates/modsec/build.rs` 使用 `cc` 构建依赖，以 C++17 编译
`header_index_order.cpp`。辅助函数链接宿主 C++ 标准库，不链接
libmodsecurity。两侧的 `modsec_header_indices` 均使用 C 链接。Rust 参数为
`*const *const u8`、`*const usize`、`usize`、`*mut usize`，返回有符号
`i32`；C++ 对应类型为字节指针数组、`const std::size_t*`、
`std::size_t`、`std::size_t*` 和有符号 `int`。Rust `usize` 对应目标的
`size_t`；这是目标 ABI 假设，不是跨架构断言。已检查的宿主构建为
Linux x86-64（指针及 `size_t` 均为 64 位）。构建脚本未固定编译器版本或
交叉目标 ABI。可用 `cargo build -p modsec --locked` 重现普通构建，用
`cargo metadata --no-deps --format-version 1` 和目标编译器/构建输出检查
构建配置。这些命令会编译并链接辅助函数，但不会将私有入口作为 ABI
测试调用。本次检出中，`cargo build -p modsec --locked` 通过；
`c++ -std=c++17 -fsyntax-only crates/modsec/header_index_order.cpp` 通过；
使用 `rustc --edition=2024 --emit=metadata` 对声明的指针/`usize`/`i32`
函数类型（并与 `std::ffi::c_int` 对照）进行不调用函数的类型检查，也已
通过。编译器为 x86_64-unknown-linux-gnu 上的 rustc 1.100.1 和 Debian C++
14.2.0。这些编译期检查不能证明运行时 ABI 兼容性。

## 调用契约与状态

当 `count > 0` 时，`names` 与 `lengths` 分别指向含 `count` 个元素、已
初始化、对齐且可读的数组；`output` 指向含 `count` 个 `usize` 元素、对齐
且可写的存储。每个 `names[i]` 均非空，并至少指向 `lengths[i]` 个可读且
已初始化字节。长度为零时也适用：C++ 会构造 `std::string(pointer,
length)`，因此调用方必须为零长度范围提供有效后备地址，不能假设空切片
的悬垂哨兵指针可用。安全 Rust 包装器为空名称使用有效期内的静态字节。
空名称不是以 NUL 结尾的字符串；字节范围由显式长度决定。

当 `count == 0` 时，当前实现不访问任何数组元素。当前 Rust 包装器仍传入
普通向量指针。此无访问行为来自源码分析，不表示其他实现或未来版本中
空指针也符合一般契约。

输入数组及每个名称字节范围在整个同步调用期间保持有效且不变。输出存储
可写，且不得与输入数组或名称字节范围重叠。返回后不保留任何指针。C++
在返回状态 `1` 前完整初始化 `count` 个输出项；其他状态下调用方必须忽略
所有输出项，包括异常发生前可能已写入的部分内容。C++ 在 `noexcept` 函数
内捕获标准及非标准异常并返回 `0`；不得让 C++ 异常或 Rust panic 穿越此 C
边界展开。安全包装器仅在状态为 `1` 且每个返回索引均小于
`names.len()` 时接受结果，否则回退到普通顺序路径。

实现没有另行规定最大数量或字节长度。数量和长度使用 `usize`/`size_t`；
调用方须确保可表示这些值，并为所声明范围提供实际存储。C++ 辅助函数内
的分配失败会被捕获并报告为失败；这不保证 Rust 在准备向量时发生分配
失败后仍可恢复。

## 证据边界

以上契约依据已检查的 Rust 声明/包装器、`build.rs`、C++ 实现，以及 PR
#962 报告的普通宿主构建和安全 API 执行。本文不声称直接调用私有 ABI、
强制触发异常、使用无效指针、运行 sanitizer，或通过 C++ 执行 Miri。尤其
是，编译不构成 ABI 兼容性的独立证明，普通成功调用也不验证失败路径。
包装器 unsafe 调用、外部声明及 C++ 辅助函数仍须完成当前逐对象 §6.4 独立
验证；本文不为这些对象解除阻塞。
