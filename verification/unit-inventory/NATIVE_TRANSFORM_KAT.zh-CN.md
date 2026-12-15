# 合成原生转换 KAT

`test_native_transform_kat.py` 是单独、显式调用的固定水果合成数据入口。它调用映射后的 `replay_cases` 生产函数及本地 `reference_runner` 二进制，测试原生 `lowercase` 和 `none` 转换分派。覆盖空输出、缺少预期输出、原生错误/不可用输出，以及缺少操作符参数的区别。实测有效但预期不匹配时报告为可靠断言失败，与观测不可用明确区分。

仅运行此入口：`python3 -m unittest verification/unit-inventory/test_native_transform_kat.py`。静态范围：导入 `run_reference.py` 仅定义函数及常量；本测试不调用其 `main`、不遍历夹具目录、不读取源夹具，也不消费先前报告或输出。 `setUpClass` 使用配置的本地 ModSecurity 源代码编译本地验证二进制；测试输入为内嵌合成字符串。这是范围有限的原生生产器 KAT，不是 Rust 配对、语料验证或兼容性声明。
