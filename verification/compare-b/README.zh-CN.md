# compare-b：批量 Lexer 语义比较器

这是一个独立、无第三方依赖的 Rust 2024 验证 CLI，用于比较两批规范化 Lexer 观测结果。它只是验证基础设施，不代表正式兼容性结论，也不是官方 ModSecurity oracle。工具对提供的语义类别、字节、顺序、字节偏移、行列位置及有序诊断记录作精确比较，不解释或归一化 Token 名称。

## 输入约定

每个 UTF-8 文件由逐行的制表符分隔记录组成。空行和以 `#` 开头的行忽略。批次至少须包含一个用例；空文件和仅注释文件会被拒绝。每个唯一用例以 `case<TAB>ID<TAB>STATE` 开始，STATE 为 `complete`、`incomplete` 或 `fault`。Token 记录格式为 `token<TAB>CATEGORY<TAB>HEX_BYTES<TAB>START<TAB>END<TAB>LINE<TAB>COLUMN`；诊断记录将 `token` 替换为 `diag`。字节字段使用 ASCII 十六进制（空值表示零字节）；偏移是原始源文本中的零起始、半开字节区间；行和列为正的一起始值。记录须按观测顺序输出。诊断按顺序比较类别、字节内容和位置。类别和 ID 不支持制表符或换行符。

两端必须采用相同的显式语义类别与位置约定。缺失用例或任何语义字段不相等均为差异（退出码 1）。若任一端将用例标为 incomplete 或 fault，该用例报告为 INDETERMINATE，而非相等或差异（若无其他差异则退出码 2）。输入格式错误或 I/O 错误退出 65；用法错误退出 64；全部相等退出 0。用法为 `compare-b LEFT RIGHT [EVIDENCE_DIR]`；指定证据目录时，比较前会复制原始规范化观测文件为 `left.observation` 和 `right.observation`。

## 局限

当前不含参考实现或 Rust Lexer 的适配器，调用方须独立完成规范化。工具不会依据源文本校验偏移，因为源字节由各生成端提供，未在此重复保存。工具不能证明插桩无影响、未覆盖用例兼容或工具形式正确。证据副本保留原始规范化观测文件，但不包括源码、配置或构建来源；这些须另行记录。不完整/故障状态有意不视为语义差异。

## 开发

运行 `cargo test --manifest-path verification/compare-b/Cargo.toml`。测试覆盖二进制字节和位置、错误/重复输入、语义差异及不完整状态处理。
