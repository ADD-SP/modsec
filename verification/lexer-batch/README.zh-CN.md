# 离线 Lexer 观测批处理 CLI

此隔离工具对 TSV 批次运行 T-006 的 `modsec-syntax` lexer。输入始终按字节处理；输出包含原始 token 字节的十六进制表示、半开字节跨度和词法诊断。本工具不比较结果、不作出判定，也不规范化输出。

## 可复现构建与运行

提取指定的 T-006 快照后运行：

```sh
verification/lexer-batch/build.sh /path/to/extracted-T-006 cases.tsv
```

脚本创建临时 Cargo 项目，注入显式 checkout 路径，并在结束后删除项目。本仓库不提交机器专属依赖路径。每个非注释输入行格式为 `case-id<TAB>hex-encoded-source-bytes`；ID 不得包含制表符。输出为 TSV：token 行包含 ID、记录类型、起止位置、token 类别及精确字节十六进制；诊断行包含 ID、记录类型、起止位置及 lexer 错误类别。跨度是各用例原始字节数组中的从零开始半开区间。允许空输入。

映射说明：lexer token 类别按原类别名称输出（`directive`、`word`、`quoted`、`whitespace`、`newline`、`comment`）；token 字节和诊断类别不作改写。底层 lexer 是有限扫描器，并非完整 ModSecurity lexer。其分类和错误仅为观测，不构成兼容性判断。CLI 不会在输出中另存原始输入；输入 TSV 是原始记录，应与输出一并归档。

可在路径可解析的 checkout 中运行测试与检查：

```sh
cargo test --manifest-path verification/lexer-batch/Cargo.toml
cargo fmt --manifest-path verification/lexer-batch/Cargo.toml -- --check
cargo clippy --manifest-path verification/lexer-batch/Cargo.toml -- -D warnings
```
