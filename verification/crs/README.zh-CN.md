# CRS 回归夹具适配器

此独立 Edition 2024 crate 使用 PyYAML `safe_load` 读取本地 OWASP CRS 回归 YAML 树（默认路径 `/opt/owasp-crs-4.31.0/tests/regression/tests`）。每个测试输出一条 JSONL 记录，包含 case-v1 请求/响应线路格式及独立元数据，保留测试标识、分阶段语义输入/输出和预期规则 ID。不进行网络访问，也不修改 YAML 原文件。规则暂以 `-` 表示，等待规则/配置夹具关联；在关联规则/配置并加入引擎实际结果前，记录明确标记为不可评估。

使用 `cargo run --release -- [fixture-directory]`。需要 Python 3 和 PyYAML 6.0.2。case-v1 字段顺序遵循 Driver 合约。值按 YAML 解码后的标量字符串 UTF-8 编码；请求头顺序遵循映射顺序。当前映射不构成兼容性结论。英文和中文文档成对维护。
