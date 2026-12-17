# T-1869 — 无关 Include 结尾与终端标签

- **类别/状态：** 已确认回归；已有定向实现和回归覆盖；下方已直接提供成对证据，独立审查仍待完成。
- **观察到的基线：** 固定主线 `#928`，SHA `7776923463`。合成用例中，先 Include 一个 CRLF 结尾、仅含注释的 `empty.conf`，随后 Include 含续行和未闭合引号 `msg:'feijoa-95!` 标签的终端子文件，根文件最终 Include 使用 LF。Rust 错误地追加了较早的无关结尾；原生 ModSecurity 3.0.17 和两个历史 Rust 修订 `c99a0014`、`49b00c41` 均未追加。
- **原因/修复：** 终端标签的结尾恢复必须沿包含源的祖先链进行；较早兄弟 Include 标记不是包含来源。PR #937 将恢复范围限制于该祖先链。现有子/中/根文件结尾矩阵保留在 `final_unterminated_continued_action.rs`。
- **回归：** `earlier_unrelated_include_ending_is_not_appended_to_terminal_child_label` 保留真实 `feijoa-95!` 标签，验证全新 GET 事务及不匹配的 POST，并在最终 LF Include 前加入 CRLF 的 `empty.conf`。`unrelated_earlier_include_endings_do_not_contaminate_terminal_labels` 增补注释、空文件、LF/CRLF 和无根结尾变体。
- **实现者检查：** 当前作者检出执行 `cargo test -p modsec --test final_unterminated_continued_action --locked`，15 项通过。此结果不等于所要求的独立成对对照。
- **未决范围：** 较早连接文件的加载/控制/注释差异是独立观察；此处不推定具有相同根因。仅在独立复现后补记 #890/#928 精确证据。§6.4 无受影响 unsafe/FFI 对象：生产变更为安全 Rust。
- **限制：** 本记录不声称已进行原生引擎成对运行。仅使用提供的源码树和临时良性合成夹具；未使用外部路径或规则集。

## 参与设计者的成对证据（非独立验证）

完整的源码证据包已提交至 [`verification/evidence/t1869-paired/`](../evidence/t1869-paired/)，包括 `README.md`、`commands.sh`、源客户端、生成器、验证器、夹具清单、规范化对比和摘要，以及每个限量原始 stdout/stderr 文件。生成器只使用自己的临时 `/tmp/t1869-evidence`；脚本从所列两个提交构建，使用离线 Cargo 和未修改的本机 ModSecurity 3.0.17。相同本地生成夹具分别经由 before `68004842b952cd1e899bf5acdd670fe30ef3293b` 与 after 精确测量 head `e5d5f7646585fd05264f712f79c1e8055876fc10` 的 Rust 公开 API 及原生实现运行。60 个配置（58 接受、2 拒绝），每个客户端各产生 174 个全新事务；before 与原生观测相符 44/60，after 为 60/60。精确 `feijoa-95!` 用例原生/after 消息字节为 `6665696a6f612d393521220a`；before 多出 `0d0a`。覆盖 12 个兄弟结束符控制、9 个 elderberry 子/父级用例、27 个 rambutan 子/中/根级用例，并包含声明/TX 读回和有意义的错误控制。从干净检出复跑命令：`bash verification/evidence/t1869-paired/commands.sh`。脚本按相对位置解析路径，校验复跑检出 `db1dc699de815a0e2ab85e10cf63a23e8b1a055e`（已校验生产源哈希） 及生产 `lib.rs` SHA-256 `9ff6adf6b10809c35759356b17b7cc8c170ff6b39aa0caba0b7a00154de8eb11`，使用可删除的 `mktemp` 构建目录，并通过离线 Cargo 运行未经修改的已安装 ModSecurity 3.0.17；需能访问记录的基线提交。`raw/` 保存记录运行输出，本身并非独立复跑。这是参与设计者证据，不是独立审查或验证。

局限：未重放历史 c99a0014、49b00c41 或 167db8bb；未覆盖内存 Include、phase 2/请求体/响应、持久状态、一般加载器等价性或完整审计/服务器日志。原生宿主日志回调无输出；未联网刷新安全公告，也未运行 cargo audit/deny。较早 joined-file 加载/控制/注释观察仍未解决，不假设具有共同根因。§6.4 无受影响 unsafe/FFI 对象：生产改动为安全 Rust ancestry traversal；仍须独立核查当前 head 的范围。仅使用本地无害合成夹具和临时目录。
