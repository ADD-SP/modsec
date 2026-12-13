# 离线 Lexer 观测批处理 CLI

此隔离工具对 TSV 批次运行 T-006 的 `modsec-syntax` lexer。输入始终按字节处理；输出包含原始 token 字节的十六进制表示、半开字节跨度和词法诊断。本工具不比较结果、不作出判定，也不规范化输出。

## 可复现构建与运行

使用确切的 T-006 修订 `ef0dffc82d6ac680745c5335b09d096334155df3` 后运行：

```sh
verification/lexer-batch/build.sh /path/to/extracted-T-006 cases.tsv
```

若存在 `.git` 元数据，脚本要求精确匹配该 Git 修订，并始终根据固定 SHA-256 摘要校验暂存的 `crates/modsec-syntax` 文件树。该文件树摘要也支持校验非 Git 源码归档。任何 crate 文件被修改、缺失或增加都会在编译前被拒绝。脚本创建临时 Cargo 项目，注入显式 checkout 路径，并在结束后删除项目；本仓库不提交机器专属依赖路径。每个非注释输入行格式为 `case-id<TAB>hex-encoded-source-bytes`；ID 必须是可打印 ASCII（不得含制表符、控制字符或空格）。输出为 TSV：token 行包含 ID、记录类型、起止位置、token 类别及精确字节十六进制；诊断行包含 ID、记录类型、起止位置及 lexer 错误类别。每个已接受用例最后输出 `ID<TAB>end-case` 行，包括不会产生 token 或诊断行的空输入。格式错误的行会使批次以包含行号的错误退出。跨度是各用例原始字节数组中的从零开始半开区间。允许空输入。输出采用流式写入；若后续行格式错误或发生 I/O 错误，之前完整输出可能已写出。对任何非零退出都应将输出视为不完整/不可信并保留退出状态；CLI 不回滚或原子发布输出。

可复现工具链固定为 Rust/Cargo/Clippy `1.100.1`（`rustc 1.100.1 (20ddd0171 2026-11-25)`、`cargo 1.100.1 (3acc79c0c 2026-11-05)`、`clippy 0.1.100 (20ddd01716 2026-11-25)`）以及 rustfmt `nightly-2026-12-12`（`rustfmt 1.12.0-nightly (cb1dc3302d 2026-12-11)`）。脚本会检查已安装版本并使用 `--locked`；已提交的 `Cargo.lock` 会复制到临时项目。运行脚本前请安装对应工具链/组件。`check.sh` 还会运行正常的暂存批次并核对精确输出，同时测试格式错误输入和 stdout 写入失败路径。

映射说明：lexer token 类别按原类别名称输出（`directive`、`word`、`quoted`、`whitespace`、`newline`、`comment`）；token 字节和诊断类别不作改写。底层 lexer 是有限扫描器，并非完整 ModSecurity lexer。其分类和错误仅为观测，不构成兼容性判断。CLI 不会在输出中另存原始输入；输入 TSV 是原始记录，应与输出一并归档。

使用相同的显式提取 checkout 运行测试与检查（已提交 manifest 的相对依赖仅为占位）：

```sh
verification/lexer-batch/check.sh /path/to/extracted-T-006
```
