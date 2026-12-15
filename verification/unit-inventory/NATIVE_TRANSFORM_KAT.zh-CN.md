# 合成原生转换 KAT

`test_native_transform_kat.py` 是单独、显式调用的固定水果合成数据入口。它调用映射后的 `replay_cases` 生产函数及本地 `reference_runner` 二进制，测试原生 `lowercase`、`none`、`trim` 和 `length` 转换分派。另一个 KAT 将同一不可变、本地构造的快照输入交给 Rust `modsec-unit-replay` 生产器；保留源摘要和序号，检查字节输出及缺失预期，并且不为未知操作分配结果。覆盖空输出、缺少预期输出、原生错误/不可用输出，以及缺少操作符参数的区别。实测有效但预期不匹配时报告为可靠断言失败，与观测不可用明确区分。

仅运行此入口：`python3 -m unittest verification/unit-inventory/test_native_transform_kat.py`。静态范围：导入 `run_reference.py` 仅定义函数及常量；本测试不调用其 `main`、不遍历夹具目录、不读取源夹具，也不消费先前报告或输出。 `setUpClass` 使用配置的本地 ModSecurity 源代码编译本地验证二进制；测试输入为内嵌合成字符串。这是范围受限的双生产器合成 KAT，不是语料验证、未分派操作的证据或兼容性声明。
