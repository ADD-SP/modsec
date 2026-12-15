# 五条水果用例发现 KAT

此验证专用 KAT 在同一根目录下写入两个不同的本地不可变源文件：`operators/fruit.json` 中两条普通 `contains` 用例，以及 `transformations/fruit.json` 中三条 `lowercase`/`none` 用例（含空输入）。真实的 `extract.extract` 接口发现这两个类别；保留其原生的逐文件序号及类别/路径身份，并另保留 0–4 的合并全局顺序。精确源字节和 SHA-256 摘要与发现行绑定，真实的 `paired_report.report` 接口负责记录缺失流。不会执行 producer、引擎测试、库存扫描或访问官方用例。缺失观测保持不可用，不视为通过或相等。请在本目录运行 `python3 -m unittest -v test_fruit_batch_ledger.py`。
