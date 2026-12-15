# 合成转换配对报告

`paired_transforms.py` 与 `test_paired_transforms.py` 将仅用于测试的原生转换
分发器和 Rust unit-replay 转换适配器的实测输出配对。每次报告调用只写入一次
私有源文件，内容为固定标记；三个固定的 `lowercase`/`none` 水果输入明确列于
`CASES`。每行保留来源标识和序号、来源及输入 SHA-256、两侧独立的期望状态、原始
期望值、实际输出字节（十六进制；空字节串表示为 `""`）以及比较结果。实际输出
不会从期望值推导。Rust 传输失败保留 stdout/stderr 的 base64，并记为不可用而非
断言失败。

从仓库根目录仅运行此专用合成测试：

```sh
cd verification/unit-inventory
python3 -m unittest -v test_paired_transforms
```

原生测试模块仅作为库导入，其 runner 的 `main` 受入口保护。此测试不运行参考实现
CLI、库存脚本或官方夹具。这些固定 KAT 仅验证传输、期望及字节比较记录，不代表
兼容性结论、更广泛的转换覆盖或安全测试。
