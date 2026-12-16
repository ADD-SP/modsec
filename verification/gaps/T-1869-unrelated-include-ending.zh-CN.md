# T-1869 — 无关 Include 结尾与终端标签

- **类别/状态：** 已确认回归；已有定向实现和回归覆盖，独立审查及成对证据待补。
- **观察到的基线：** 固定主线 `#928`，SHA `7776923463`。合成用例中，先 Include 一个 CRLF 结尾、仅含注释的 `empty.conf`，随后 Include 含续行和未闭合引号 `msg:'feijoa-95!` 标签的终端子文件，根文件最终 Include 使用 LF。Rust 错误地追加了较早的无关结尾；原生 ModSecurity 3.0.17 和两个历史 Rust 修订 `c99a0014`、`49b00c41` 均未追加。
- **原因/修复：** 终端标签的结尾恢复必须沿包含源的祖先链进行；较早兄弟 Include 标记不是包含来源。PR #937 将恢复范围限制于该祖先链。现有子/中/根文件结尾矩阵保留在 `final_unterminated_continued_action.rs`。
- **回归：** `earlier_unrelated_include_ending_is_not_appended_to_terminal_child_label` 保留真实 `feijoa-95!` 标签，验证全新 GET 事务及不匹配的 POST，并在最终 LF Include 前加入 CRLF 的 `empty.conf`。`unrelated_earlier_include_endings_do_not_contaminate_terminal_labels` 增补注释、空文件、LF/CRLF 和无根结尾变体。
- **实现者检查：** 当前作者检出执行 `cargo test -p modsec --test final_unterminated_continued_action --locked`，15 项通过。此结果不等于所要求的独立成对对照。
- **未决范围：** 较早连接文件的加载/控制/注释差异是独立观察；此处不推定具有相同根因。仅在独立复现后补记 #890/#928 精确证据。§6.4 无受影响 unsafe/FFI 对象：生产变更为安全 Rust。
- **限制：** 本记录不声称已进行原生引擎成对运行。仅使用提供的源码树和临时良性合成夹具；未使用外部路径或规则集。
