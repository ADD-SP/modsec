# 终止位置普通文本 tag 字面量的加载

- 状态：本 PR 已实现；独立审查及集成主线复验待完成。
- 类别：加载/保留文本兼容性差异。范围仅限符合物理终止边界条件、位于末尾且缺少闭合单引号的普通文本 `tag:'label`。这不是对一般带引号动作的宽松处理。
- 首次公开报告：PR #937 评论 7780515251；公开复现记录列出集成端点 `08b492a0ae3730a224f4b44a91793a8619e6b618` 及两个更早端点，并记录 34 个相应的 Rust 加载拒绝。精确原始输入如下：

```apache
SecRuleEngine On
SecRule REQUEST_METHOD \
 "@streq PATCH" "id:97603,phase:1,pass,log,tag:'basket.note-68!"
```

- 原始来源及结果：上面的输入逐字保存在公开评论中，本记录并未重构它。评论报告未修改的 v3.0.17 原生实现接受该规则，保留规则 ID 97603 及 tag 字节 `6261736b65742e6e6f74652d36382122`（`basket.note-68!"`）；并观察 PATCH 命中、POST 未命中及新的 PATCH 命中。原 Rust 结果为加载拒绝（`invalid action list`）。作者提供的纯源码原型重放保存在 artifact `0b21507f-64bd-40e8-8bfa-667760575ea0`；其 `baseline-original.log` 记录该拒绝。本 PR 的永久回归通过 `Engine.load` 重放原例，并检查静态标签及事务读取。
- 实现：生成 PEG 的 `terminal_tag` 识别完整普通动作前缀后的末尾 tag；仅当标准动作解析失败时，编译器才尝试此窄解析器，并沿用既有物理结束条件；恢复的 tag 按顺序追加在先前 tag 之后。若更早的闭合 tag 阻止 PEG 识别前缀，解析器逐个尝试逗号/tag 边界，并要求此前内容是完整动作列表。没有针对规则 ID、期望标签或测试名的特殊处理。复用既有 lexer/parser 和编译/元数据路径。
- 重构变体（并非存档原例的一部分）：直接续行 LF/CRLF、终止 EOF/LF/CRLF；child/middle/root 三层 EOF/LF/CRLF 组合；前置无关 sibling；重复且闭合 tag 及其顺序；相邻畸形动作/标签控制。回归检查静态元数据/读取、全新 PATCH/POST/PATCH 事务及 pass/log 行为。共享集成目标 `final_unterminated_continued_action` 保留 #937 的未终止 message 控制。
- 修复前后自测：指定修复前版本上的 `cargo test -p modsec --test rule_origin --locked` 尚无该 tag 矩阵；修复前原 Rust 拒绝见上文。本实现运行该命令共 9 项测试（含 4 个新矩阵测试），全部通过。精确命令：`cargo test -p modsec --test rule_origin --locked`。设计者配对证据 artifact `c6a07476-6ed1-41fe-9caf-b27cebc3a87c` 保存在 `verification/gaps/terminal-tag-literal-001/`。53 个配置/119 个物理文件中，新编译原生 v3.0.17 接受 53/53；作者 head 接受 45/53，八个差异列于 `summary.json`（六种先前 sibling 终止符组合及两个更早标签前缀）。共同接受项的保留标签顺序一致；输入字节、原始输出、命令、来源和源代码均已保存。原始输入按字节重建，原生及作者 head 均接受。此为参与设计者证据，不是独立审查。解析器修复后，`cargo test -p modsec --test rule_origin --locked` 运行 11 项全部通过，包括从当前源经 `Engine.load_file` 加载全部 53 个配置及一/两个更早闭合 tag 的顺序和新事务检查。该 Rust 复测不是新的原生配对运行。
- 局限：不能据此推定其他动作形式、空白/转义/带引号标签变体、拼接文件后缀行为、全部加载错误或完整 v3.0.17 兼容性。未修改 unsafe 或 FFI 生产对象；§6.4 受影响对象为空。

## 当前检查点检查

当前实现检查点：`e97275639d64a6eea32b18c3256a0210b16f6262`。

- `cargo test -p modsec --test rule_origin --locked`：11 项通过，包括测量的 53 个文件加载重放以及前缀顺序/全新事务回归。
- `cargo test -p modsec --lib --locked`：270 项通过。
- `cargo test -p modsec --test final_unterminated_continued_action --locked`：15 项通过；保留既有未终止 message 控制及续行覆盖。
- `cargo test -p modsec --test transaction_readback --locked`：13 项通过（相关公开元数据/读取接口）。
- `cargo build -p modsec --locked`：通过。
- `cargo clippy -p modsec --all-targets --locked -- -D warnings`：通过。
- `cargo +nightly fmt --all -- --check`：格式修复提交 `e9727563` 后通过。

以上为作者自测，不是独立审查或新的原生兼容性测量。未修改生产 unsafe/FFI 对象。

### 修复后的新鲜配对重放

为补齐审查指出的源码构建配对证据，本轮使用修复后的 Rust 源码及本地未修改的 v3.0.17 分别新鲜构建，并对相同的 53 个合成夹具根文件（119 个物理文件）运行；包含原例、direct-prefix-1/2 及此前六个 prior-sibling 差异。适配器源代码、原始 stdout/stderr、构建输出、精确清单、命令、库/源码哈希和比较摘要均保存在 `terminal-tag-literal-001/post/` 与 `source/`。未运行归档的辅助脚本或可执行文件。

两端均接受 53/53；均产生 560 条 message 记录和 740 条 tag 记录；在每个配置的四个新事务及所测阶段中，有序 message/tag 记录完全一致。原例和八个先前拒绝的残余用例现在均保留相同有序 tag 字节，包括物理 LF/CRLF 后缀。该源码构建的配对重放仅解决这些有限夹具用例；未比较所有宿主可见结果，也不代表更广泛的兼容性结论。
