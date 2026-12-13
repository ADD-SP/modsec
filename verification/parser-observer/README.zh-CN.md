# Parser observation CLI

此离线批处理工具仅导出原始观测结果；不执行比较、规范化、缩减或参考实现插桩。每个物理输入行（LF 分隔）为一个用例，每个用例输出一行 JSON。空 stdin 表示空批次；末尾 LF 会产生最后一个空用例。模式为 `lex`、`parser` 和 `ast`（`parser` 是解析结果视图）。源码字节以十六进制编码，因此可保留任意字节和诊断，不进行 UTF-8 解码。

依赖有意指向外部检出：`/opt/tasks/T-014/crates/modsec-syntax`，固定源码版本为 `e8693d494c5632630346086f8bebb86ee37e1a9b`。构建前用 `git -C /opt/tasks/T-014 rev-parse HEAD` 核验来源。不得替换为其他解析器实现。

构建/运行：`cargo run --manifest-path verification/parser-observer/Cargo.toml -- lex < cases.bin`。测试：`cargo test --manifest-path verification/parser-observer/Cargo.toml`。
