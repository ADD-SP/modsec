# T-1869 — 无关 Include 结尾与终端标签

- **类别/状态：** 已确认回归；已有定向实现和回归覆盖，独立审查及成对证据待补。
- **观察到的基线：** 固定主线 `#928`，SHA `7776923463`。合成用例中，先 Include 一个 CRLF 结尾、仅含注释的 `empty.conf`，随后 Include 含续行和未闭合引号 `msg:'feijoa-95!` 标签的终端子文件，根文件最终 Include 使用 LF。Rust 错误地追加了较早的无关结尾；原生 ModSecurity 3.0.17 和两个历史 Rust 修订 `c99a0014`、`49b00c41` 均未追加。
- **原因/修复：** 终端标签的结尾恢复必须沿包含源的祖先链进行；较早兄弟 Include 标记不是包含来源。PR #937 将恢复范围限制于该祖先链。现有子/中/根文件结尾矩阵保留在 `final_unterminated_continued_action.rs`。
- **回归：** `earlier_unrelated_include_ending_is_not_appended_to_terminal_child_label` 保留真实 `feijoa-95!` 标签，验证全新 GET 事务及不匹配的 POST，并在最终 LF Include 前加入 CRLF 的 `empty.conf`。`unrelated_earlier_include_endings_do_not_contaminate_terminal_labels` 增补注释、空文件、LF/CRLF 和无根结尾变体。
- **实现者检查：** 当前作者检出执行 `cargo test -p modsec --test final_unterminated_continued_action --locked`，15 项通过。此结果不等于所要求的独立成对对照。
- **未决范围：** 较早连接文件的加载/控制/注释差异是独立观察；此处不推定具有相同根因。仅在独立复现后补记 #890/#928 精确证据。§6.4 无受影响 unsafe/FFI 对象：生产变更为安全 Rust。
- **限制：** 本记录不声称已进行原生引擎成对运行。仅使用提供的源码树和临时良性合成夹具；未使用外部路径或规则集。

## 参与设计者的成对证据（非独立验证）

仅含源码的归档 `T1869-PR937-paired-source-only.tar.gz`，artifact `f04781f2-21c3-4160-9761-e60178dab220`，SHA-256 `aa11e9d42d864fd813256f217c29e874388cb0bf19ed8c05606a6411e9ef96a7`。在包含两个提交的检出中解压后运行 `bash /tmp/t1869-evidence/commands.sh`。README、脚本、清单、对比、摘要和原始输出保留了精确命令、字节哈希及观测。相同的本地生成夹具分别通过 before `68004842b952cd1e899bf5acdd670fe30ef3293b` 与 after `ebd2a4944cf974ecca9f1bed0858bc47e5c92e96` 的 Rust 公开 API，以及未修改的本机 ModSecurity 3.0.17 运行。60 个配置（58 接受、2 拒绝），每个客户端各产生 174 个全新事务；before 与原生观测相符 44/60，after 为 60/60。精确 `feijoa-95!` 用例原生/after 消息字节为 `6665696a6f612d393521220a`；before 多出 `0d0a`。覆盖 12 个兄弟结束符控制、9 个 elderberry 子/父级用例、27 个 rambutan 子/中/根级用例，并包含声明/TX 读回和有意义的错误控制。这是参与设计者证据，不是独立审查或验证。

局限：未重放历史 c99a0014、49b00c41 或 167db8bb；未覆盖内存 Include、phase 2/请求体/响应、持久状态、一般加载器等价性或完整审计/服务器日志。原生宿主日志回调无输出；未联网刷新安全公告，也未运行 cargo audit/deny。较早 joined-file 加载/控制/注释观察仍未解决，不假设具有共同根因。§6.4 无受影响 unsafe/FFI 对象：生产改动为安全 Rust ancestry traversal；仍须独立核查当前 head 的范围。仅使用本地无害合成夹具和临时目录。
