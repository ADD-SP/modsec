# compare-a（独立比较器 A）

`compare-a` 是独立、无依赖的 Rust 2024 批处理比较器，用于比较规范化 Lexer 观测。它按顺序比较 Token 类别、精确字节、偏移量、行列位置，以及诊断（代码、字节、范围）。这是验证基础设施，不是 ModSecurity Lexer，也不代表兼容性结论。

## 输入约定

两侧输入均为 UTF-8 TSV，每行一条记录；空行及以 `#` 开头的行忽略。每个批次至少包含一个用例；空批次或仅含注释的批次属于格式错误（退出码 2），绝不视为相等。每个用例先有且仅有一条 `case<TAB>ID<TAB>STATE`。状态为 `complete`、`incomplete` 或 `fault<TAB>reason`，之后可有：

* `token<TAB>ID<TAB>CATEGORY<TAB>HEX_BYTES<TAB>START<TAB>END<TAB>LINE<TAB>COLUMN`
* `diagnostic<TAB>ID<TAB>CODE<TAB>HEX_BYTES<TAB>START<TAB>END`

偏移量为从零开始的半开字节范围；行列号为适配器提供的正数源坐标。十六进制允许大小写，空字节串有效。用例内记录顺序有意义。ID、类别、代码和原因不得包含制表符。适配器应另行保留原始观测，并记录产生这些字段时使用的规范化规则。

运行 `cargo run --offline -- <reference.tsv> <candidate.tsv> <evidence.txt>`。仅当所有用例均完整且相等时退出码为 0；存在差异或用例缺失时为 1；输入格式或 I/O 错误为 2；任一侧不完整或故障导致比较不可用时为 3。优先级依次为 `2`（输入/I/O 错误）、`3`（任一比较不可用）、`1`（存在差异）、`0`（全部相等）：即使同时存在语义差异和不完整/故障用例，无论用例顺序如何也返回 3。自动化不得将状态 3 计为成功。证据文件包含双方原始 TSV 和解析后的差异；为保证完整来源信息，还应保留适配器原始输出。

## 局限和测试

当前 Lexer 层不运行任一实现、不验证适配器正确性、不合并类别别名，也不缩减输入。只有标为 `complete` 的观测才可比较；部分 Token 列表不能证明等价。不支持 JSON 或流式处理。`cargo test --offline` 含顺序、位置、字节、诊断负例、格式错误、不完整及故障测试。

## 后续工作

增加来源清单和适配器 Schema，建立 ModSecurity/Rust 独立观测适配器，再实现保持层级的差分缩减。Parser、AST、规则编译须使用独立契约和比较器；事务比较不在本工具范围内。
