# FFI 边界

## XML 主体的线程模型

`XmlBody` 独占一个 libxml2 文档，并且有意设计为既非 `Send` 也非
`Sync`。每个解析后的主体必须留在创建它的线程中。本项目不依赖
libxml2 未明确保证的跨线程迁移能力。应用可以在多个工作线程中并发解析和
使用彼此独立的主体，每个线程各自持有一个。`Engine` 和 `Ruleset` 仍满足
`Send + Sync`，`Transaction` 仍满足 `Send`；事务保留的是输入字节，而非原生
XML 解析器或文档。

封装层使用不透明文档指针，并且每个文档恰好释放一次。XPath 上下文和结果
仅在查询期间存在，并在查询返回前释放。XML 解析会禁用网络实体加载。Rust
代码不使用 `unsafe impl` 声明原生文档可跨线程安全使用。

## YAJL JSON 解析器

JSON 封装要求系统安装可链接的 YAJL 2.1 兼容库。它使用静态回调表分配原生
解析器，并将 Rust 回调状态保存在稳定的堆分配中；该状态在
`yajl_free` 完成后才释放。解析器配置会禁用注释。输入仅在
`yajl_parse` 调用期间借用；零长度输入仍会以非空地址和长度零调用 YAJL。
YAJL 错误缓冲区按原生所有的 NUL 结尾字符串处理，并通过
`yajl_free_error` 释放。空句柄或配置失败会返回错误；这不代表保证可从进程级
内存耗尽中恢复，也不保证诊断文本。解析失败前已产生的参数仍可读取。完成后
不得继续使用解析器。

YAJL 2.1 的公开分配器回调契约由 malloc/realloc/free 回调和不透明上下文组成。
本封装提供匹配的 libc 回调：YAJL 不提供旧分配布局，因此不能使用 Rust
`std::alloc::realloc`。零字节 malloc 规范化为一字节；零字节 realloc 保留非空
分配（空指针则分配一字节）。YAJL 2.1 未检查首次分配是否为空，因此真实 libc
分配失败时回调会终止进程。这不是可恢复错误的承诺；格式错误仍按普通解析错误
处理。unsafe 清单：`crates/modsec/src/json_body.rs` 中的分配器回调、JSON 事件
回调及 `JsonBody` 原生调用；XML 原生边界位于
`crates/modsec/src/xml_body.rs`。每个对象均须接受 §2.2 专项审查；本文不替代
该审查。
