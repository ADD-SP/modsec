# Include 来源诊断

`Engine::load_file` 会将语法解析器提供的可靠字节偏移映射回声明所在的物理文件。偏移按 UTF-8 字节计数，并对应原始文件内容（包括 CRLF 和多字节前缀）。对于续行声明，当整条声明确实来自同一源文件时，会通过逻辑行到物理字节的映射转换解析器偏移。无法取得或存在歧义的映射仍为 `None`；API 不会伪造跨文件范围。此功能不改变语法、Include 展开或配置行为，也不承诺与 ModSecurity 原生列号完全一致。

生成式字符串解析器直接使用 PEG 的源码字节偏移（EOF 诊断会限制在源码长度内），不会通过行列字符数重新计算。可离线运行 `cargo test -p modsec --lib statement::tests::sec_rule_errors_keep_peg_byte_offsets_after_utf8_and_line_endings --locked`，检查 ASCII 与多字节目标后的不完整操作符、LF/CRLF 和尾随语法。测试还会计算旧的字符列映射，并断言 UTF-8 情况下其位置早于 PEG 字节偏移。有效 `SecRule` 结果仍借用原始目标、操作符和动作范围。

对于普通本地 `Include` 读取失败，可选择使用 `Engine::load_file_with_diagnostics` 和 `Engine::load_with_source_and_includes_with_diagnostics`。它们返回 `SourceFailure`：`error` 保持原有 `SourceError`（包括失败的子路径及原始 `std::io::Error`），`include` 提供请求该文件的源及从 1 开始的物理行号。根文件打开失败时 `include` 为空。现有加载方法继续保留 `Result<_, SourceError>` 签名和行为，并有意舍弃附加上下文。是否捕获读取回执不影响诊断、读取顺序或全有或全无的结果。
