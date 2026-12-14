# 原生参考值运行器

此适配器直接调用未修改的 ModSecurity 3.0.17 安装库，不调用本仓库的 Rust 实现，也不接收期望值字段。每行输入包含四个以十六进制编码的字节字段（kind、name、argument、value），可保留控制字节和空字段。输出为库计算的匹配结果及（对转换操作）实际变更后的值。运行 `python3 verification/unit-inventory/run_reference.py` 可编译并执行已知答案检查及控制字节往返检查；检查中的期望值只用于断言，不会传入运行器。

官方 `test/unit/unit.cc` 对每个 fixture 建立 `ModSecurityTestContext` 和 transaction。操作符测试构造 `RuleWithActions`、`RuleMessage`，在 transaction 上求值；fixture 的 `capture` 开启时还读取 TX:0。转换函数也接收 transaction。当前适配器不复刻这些上下文：操作符用两参数 API 调用，transaction 为 null，无法观测 capture；依赖 transaction 的查询及转换不能代表官方结果。相关用例必须标记为 **unsupported/inconclusive（不支持/不确定）**，不得当作通过或语义差异。官方 `make check` 的 verdict 与本适配器的比较 verdict 是不同结果。

检查 fixture 清单可运行 `python3 verification/unit-inventory/extract.py`。仅使用本地合成输入，不向网络发送流量。此工具仅用于测试，不修改或插桩官方安装。
