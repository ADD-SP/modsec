# 五条水果用例发现 KAT

此验证专用 KAT 将两条普通 `contains` 用例和三条 `lowercase`/`none` 用例（含空输入）的精确字节绑定到现有 `extract.extract` 发现结构。保留源字节、SHA-256 摘要、类别/路径/序号身份，并使用真实的 `paired_report.report` 接口。不执行 producer，不运行引擎测试或库存扫描，也不访问官方用例。缺失观测保持不可用，不视为通过或相等。请在本目录运行离线专项 KAT：`python3 -m unittest -v test_fruit_batch_ledger.py`。
