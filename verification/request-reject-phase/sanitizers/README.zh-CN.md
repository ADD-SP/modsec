# 公开接口原生组合夹具

现有请求体测试程序中的 `native_composition` 模块仅使用安全公开接口与未修改的合成 Geo 数据库。覆盖数据库跨线程所有权转移、工作线程打开/查询/析构、8 个线程各 64 次共享查询、未命中与打开错误；共享规则集的 Reject/ProcessPartial 边界及超限提交；提交后借用事务转移；第二阶段空值/前缀 GEO 和两种检测器，以及第三阶段 GEO/TX/检测器与析构。

普通复现命令：`cargo test -p modsec --test request_body_contracts native_composition --locked --offline`。
`run.sh` 对两个原生桥与内置检测器 C 源启用 ASan+UBSan，链接到 Rust 测试程序，记录符号后运行测试。插桩使用独立目标目录，保留继承 Rust 参数，仅记录允许的构建元数据。

这是实现者提供的证据，不是独立 Safety 结论。Rust 本身与系统 libmaxminddb 未插桩。TSan、Miri、穷尽调度、原生分配失败与其他输入仍为 HELD。仅使用普通合成数字地址与惰性检测器阴性字节，不是检测能力或攻击夹具。
