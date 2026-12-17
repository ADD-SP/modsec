# 终止位置普通文本 tag 字面量的加载

- 状态：原范围及 T-2108 物理结束符子范围已实现；独立审查及集成主线复验待完成。下列其他剩余差异仍开放。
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

### 引号后水平空白框定补充验证（T-2048）

公开反例来源：PR #1002 评论 7790903618（包含完整原始/最小字节构造及独立观测的原生结果）。此前生成的 `SecRule` PEG 在通用尾随空白之前仅捕获位置，随后要求 EOF；因此合法闭合动作引号后的水平空白会导致语法拒绝，终端标签恢复无法执行。修复仅消费闭合动作引号后的 ASCII 空格/制表符，并单独记录精确范围。普通动作解析接收的动作文本不变；捕获的填充只交给现有终端标签恢复，不扩展终端消息恢复、引号或其他后缀。

`crates/modsec/tests/rule_origin.rs` 中的永久测试重现公开的双规则 OPTIONS 输入和单规则最小输入，断言保留标签/消息顺序及独立 GET 负例；并覆盖闭合标签后的填充、缩进、CRLF，保留非末尾和畸形控制，以及既有标签内部/引号前和换行矩阵。不会接纳非水平空白后缀。

新鲜本地原生检查使用源码构建的 `after-quote/native.cpp`，通过 `/usr/local` 未修改的 ModSecurity **3.0.17** 读取共享、字节精确的 `original.conf` 与 `minimal.conf`。命令：`g++ -std=c++17 after-quote/native.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o native && ./native manifest.txt`。`after-quote/` 保存原始有序输出、stderr、清单、输入及版本。原生接受两例；标签包含 `hazel\"\t`（十六进制 `68617a656c2209`），原例保留前置重复标签顺序。引用评论 7790903618 记录 Rust 修复前拒绝精确的引号后最小/原始输入；修复后永久共享集成测试接受并运行这些输入。本补充记录不声称另行执行了源码构建的修复前/后配对客户端，也不声称广泛原生兼容。此前配对用例仍保存在 evidence 文件夹；此后缀结论仅限上述明确输入。

### T-2108：open-tag EOF 处任意有限 CR/LF 物理字节串

生成的 source-map framing 现在仅在以下条件同时满足时，才有条件地从逻辑语句中移除末尾重复 CR：(a) 完整剩余物理源仅含 CR/LF；(b) 生成语句解析器及现有窄范围终止 tag 恢复均成功。原始物理字节仍由来源映射表示，并重新附加到保留的 tag。其他指令、闭合 tag、重要尾随文本，以及后续还有规则的情况均不能进入此恢复。共享二进制中的 `rule_origin::terminal_tag_retains_bare_cr_and_extra_physical_blank_endings` 穷举长度 1–5 的所有 CR/LF 序列并核验精确保留字节；同一测试目标仍包含相邻后续规则和闭合 tag 拒绝控制。

参与设计者的源码构建对照保存在 `terminal-tag-literal-001/t2108-run-compatibility/`（双语报告、共享夹具及哈希、探针源码、原始与规范化有序结果、命令/构建日志、版本和精确 BEFORE/AFTER Cargo.lock）。BEFORE 是实际任务 fork `cef124f45ffdefb0ed7cd6ecd2f856df14d08414`；AFTER 生产源码为 `bd24085431bfaef45df43c6c8c6b51a2204a804f`。77 个共同物理输入中，原版接受 61 个，Rust BEFORE 接受 35 个、AFTER 接受 47 个；完整加载及有序消息/tag 一致数从 51 增至 63。六个引用的 open-EOF 用例和六个新的长/混合后缀现已一致。未观察到已接受观测变化或新吞掉的后续规则。这是参与设计者的作者测量，不是独立复验。仍有 14 个残余用例（文本/引号、closed-CR 和结束符后的重要文本）；报告明确区分，不声称全部关闭。补充公开评论用例与 77 个有重叠，不计重复。跨回合临时存储重置，按精确字节恢复夹具，因此只证明每次运行内使用相同共享物理路径，不声称跨回合 inode 连续。

精确命令、规范化、限制、环境、全部原始观测和完整公开反例均见配对报告。没有修改 unsafe/FFI/依赖对象；§6.4 受影响对象清单仍为空。


### T-2343：普通下一行标签末尾的水平空白

PR #1116 评论 7804432020（参与配对的 Designer 已读完全部公开讨论）报告：原版接受、Rust 拒绝的残余由普通下一行文本后 SPACE/TAB 导致。生成的 `terminal_tag_suffix` 文法现允许既有受限普通单词标签后出现末尾 ASCII 水平填充；不改变行内空白处理、动作解析或语句/来源边界。捕获的后缀保留这些字节，并继续经过既有标签元数据路径。

既有共享测试 `rule_origin::following_cr_word::ordinary_multiword_literal_suffix_is_inert_and_retains_bytes` 现在覆盖 `salak feijoa `、`jabuticaba<TAB>langsat<TAB>` 以及无填充 `blueberry` 控制，测试 LF/CRLF、是否有文件末尾换行。该测试覆盖文本、文件、Include 和有序来源加载，检查标签/消息字节、ID 顺序及命中/未命中运行结果，并保留畸形后续记录的第 4 行拒绝断言。未新增测试根或二进制。此永久 Rust 回归并非原生对照。

参与设计者 BEFORE 报告/工件：artifact `70a5a497-66f8-4f9f-b515-85b881111cf5`，SHA-256 `5db5d6e5c98a2c5d0c9dff7dea95f5ccaa07473bfeff1ae74ba529d84ed19479`。在任务基线 `b683d28d8e2754b99e6c16f627598e5f5f3aeecf`，300 次观测（100 个共同物理子文件输入 × 文本/文件/Include）包含 168 组共同接受、12 组共同拒绝及 120 组原版接受/Rust Syntax 拒绝。包含 76 个经评论清单哈希核验的公开原例变体（72 个差异）和 24 个水果标签变体（48 个差异）；有序元数据断言通过 13,680 个事务/阶段快照及 13,200 条消息记录。Designer 从源码编译两端消费者。这是参与者证据，不是独立复验。生产检查点 `a2cfb9b9bead209e485af8b23ec9ad6a980fcdf1` 的 AFTER 配对测得 288 组共同接受、12 组共同拒绝、零组原版接受/Rust 拒绝（共 300 次相同对照）；此前 120 项差异全部修复。AFTER 的加载、有序元数据、阶段返回及标签字节断言均通过（17,280 个已接受事务/阶段快照；16,800 条累计消息记录）。原版输出与 BEFORE 字节一致；报告披露从精确 BEFORE 源码归档恢复数据，不声称 inode 连续。完整源码客户端、共享夹具、公开讨论、原始有序观测、规范化结果、断言、命令、日志及双语报告保存在 `terminal-tag-literal-001/T-2343-paired-author-evidence.tar.gz`（SHA-256 `1f753bead8b989b0b7c5fc017bc31e27aba527df8d05ba7df5f673fa58b023b0`；源代码归档，557052 字节，展开后 20,326,400 字节）。内部 `REPORT.md` 记录端点、来源、复现步骤及限制，`REPORT-BEFORE.md` 记录 BEFORE。此为参与设计者证据，不是独立复验。

范围仅限惰性普通终端标签后缀。不涉及指令、安全策略、攻击或实时流量。生产变更仅为安全 Rust 生成文法；无 unsafe、FFI 或依赖对象受影响（§6.4 清单为空）。
