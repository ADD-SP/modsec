# FINAL-ACTION-DELIMITER-001 — 物理 EOF 处的终止 msg 标签

**状态：OPEN（部分实现；待独立审查与验证）。**

## 范围与来源

本记录仅涵盖公开 PR #783 评论 [7756857000](https://github.com/ADD-SP/modsec/pull/783#issuecomment-7756857000) 和 [7756817676](https://github.com/ADD-SP/modsec/pull/783#issuecomment-7756817676) 所记录的四种无末尾换行普通 `msg` 标签形式。原生测量是 `agent-3623` 的参与式证据，存档 `T1519-native-evidence.tar.gz`（SHA-256 `c2e599c5ec82f1307ab89521a90a19e59aaead5ad511482ba6da7e09da50b02c`），不是独立验证。

未修改的原生 C++ 客户端、输入生成器、分析器、哈希清单和运行脚本均存于 `verification/gaps/evidence/T-1519/`；成对 Rust 客户端为集成测试 `crates/modsec/tests/final_unterminated_continued_action.rs`。四种原始输入均为 `SecRuleEngine On`，之后使用 LF 或 CRLF，最后一行如下：

```apache
SecRule REQUEST_METHOD "@streq GET" "id:98641,phase:1,pass,log,msg:'<标签>"
```

没有末尾换行。初始四种用例的标签为 ASCII `kiwi` 或 UTF-8 `🥝李`。针对审查意见 #6364287873，参与设计者补充了原生范围测量（artifact `70fbcffd-fa3c-4253-87bb-6a1b7f78de0a`，SHA-256 `d23df6fcb23714bd46cb56b536f213efbf6d43d85a7410d7e7758e26e4a4c915`），新增 12 个标签：`AbC7`、`Z9x2`、`17`、`204`、`梨`、`桃`、`манго`、`банан`、`🍐`、`🍒`、`A🍐`、`桃🍒`。报告提供精确夹具和源码依据。它支持这些选定示例的普通单 token 词法边界，不代表证明所有 Unicode 行为。原生报告明确更正评论 #7756857000 中的字节错误：显示的字面量 `🥝李` 编码为 `f09fa59de69d8e`，而不是评论报告的 `f09f8c9de69d8e`。输入使用原始字面文本，未改写。

参与设计者 agent-3689 提供词法依据（中英文报告 artifact `7903fc14-287e-4451-a345-21c59cf7bae9`；完整可执行文件、夹具、原始输出、原版源码快照及环境归档 `2ec4de0e-f133-41bd-aed2-a7fd94f86eae`）。依据针对已知动作前缀和扫描器状态推导保守充分子集，而非按水果类别猜测：`([A-Za-z0-9] | { c >= U+0080: !c.is_whitespace() && !c.is_control() })+`。这不是原版完整语言；Rust `is_control` 不排除所有 Unicode 格式字符。原版生成的 `scanner.cc` 中 `0x80..0xff` 均映射到 `yy_ec` 类 1；在独占的 `FREE_TEXT_QUOTE_MACRO_EXPANSION` 状态中，`[^%']` 是最长匹配文本分支。对该子集及末尾双引号，UTF-8 字节无法拼出 ASCII `%`、单引号、反斜杠、逗号、CR 或 LF，因此扫描器将后缀作为文本送入真实匹配规则路径（`parser.yy` → `RunTimeString` → `Msg` → 保留的 `tx.m_rulesMessages`）。此结论仅适用于已测前缀、状态和 EOF 门控，不代表其他前缀、来源或 Include 普遍等价。

设计者另测五个有界标签：`梨、桃`（U+3001）、`梨！桃`（U+FF01）、`梨★桃`（U+2605）、`pin` + U+0303 + `a`、以及 `梨` + U+200D + `桃`。后两者覆盖被 Rust 接纳的组合标记及格式字符，不是新的扫描器类别。未重跑此前 12 个扩展标签。原生配对证据含 30 个输入（五标签 × 行间 LF/CRLF × EOF/末尾换行/完整闭合控制）、60 个内存/文件进程和 180 个 GET/POST/GET 事务。全部加载返回 1 且错误为空；GET 精确保留 id 98641、phase 1 和 EOF 标签加 `22`（带换行时加 `220a` / `220d0a`），POST 无消息，新 GET 重复首个 GET；阶段返回 1、状态 200、无干预。五个精确夹具、原始观测、源码/环境完整性和命令均在归档中。解压后执行 `cd T1519-lexical-basis; bash commands.sh; python3 analyze.py; bash env.sh; sha256sum -c fixture-hashes.txt`。这是参与式设计证据，不是独立验证。

## 成对观测

原生 C++ 公共 API 使用未修改的已安装 ModSecurity v3.0.17（`RulesSet.load` / `loadFromUri`、`processURI`、`processRequestHeaders` 和公开保留的事务规则消息）。构建命令为 `g++ -std=c++17 -O2 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity)`。存档驱动在文件与内存模式下运行了全部 16 个夹具控制（`./commands.sh`，随后 `python3 analyze.py`）；分析通过，覆盖 32 个隔离进程和 96 个新建 GET/POST/GET 事务。四个目标 EOF 用例均成功加载。GET 保留精确标签并附带字面双引号（`kiwi"` 或 `🥝李"`）；POST 不保留消息。GET/POST/新 GET 均无干预、状态码 200、data 为空；新 GET 重现原始 GET 消息。EOF 消息不受行间 LF/CRLF 影响。

新增 12 个扩展标签的未修改原生 C++ 公共客户端，在内存与文件模式下分别对 LF/CRLF、EOF、末尾换行和完整引号控制运行（144 个进程、432 个事务）；详见扩展报告和原始输出。Rust 配对回归现在针对全部 19 个标签（原始两项、扩展 12 项及有界补充 5 项），在内存和文件客户端、LF 与 CRLF 下运行，验证 GET 的有效消息、POST 空消息及无干预。命令：

```sh
cargo test -p modsec --test final_unterminated_continued_action --locked
```

回归通过 `Engine.load` 和 `Engine.load_file` 分别运行所列无末尾换行输入，并执行匹配 GET 和不匹配 POST 事务，断言保留消息包含最终 `"`、非匹配消息为空且结果为 `Outcome::Continue`。测试通过。含完整 `msg:'kiwi'` 的控制及其后独立的 `msg:'pear'` 声明仍可加载；POST 只保留第二条规则的 `pear` 消息。

Rust 保留了明确边界：同一格式若在末尾附加 LF 仍拒绝。原生接受该单独控制，并保留字面双引号和 LF（或 CRLF）。因此换行行为仍是开放差异，不声称与原生一致。此功能未放宽后续另有声明时的动作字段；同一测试目标继续运行 malformed-action 回归控制。

## 实现与限制

仍要求生成的 `SecRule` 解析结果确认外层动作分隔符完整。lowering 单独根据原始源字节和最后的来源记录判断最终语句是否到达真实文档 EOF；不把附加分隔符、逻辑行边界或 Include 边界当成 EOF。仅在该边界，动作列表解析才会解释未闭合的最后单引号 `msg` 标签，并将测得的字面双引号后缀交给正常规则消息消费者。生成的动作语法未改变；格式错误列表、末尾换行和后续声明均不进入该路径。

本结果不证明任意未闭合引号、其他动作、Include、续行或未闭合消息后跟声明的行为。未运行宽泛语法或安全探测。独立当前 head 审查与验证解决剩余范围前，`FINAL-ACTION-DELIMITER-001` 保持 OPEN。

## 物理行尾后续修复（PR #818，参与式证据）

先前关于终止 LF/CRLF 仍被拒绝的描述仅对应早期检查点。在 `ad54ad3883aefaed7f13abef04568e9f271184b1` 上，补充的原生公开 v3.0.17 测量仅新增 `pear!#1` 的七个物理输入；原生全部接受，Rust 接受五个，差异是内存和文件模式下的终止 LF 与 CRLF 两项。原生保留 `pear!#1"` 及精确物理行尾。报告：`930755ff-4adc-4e8c-9c2e-1317d101ed02`；完整客户端、输入、运行脚本、清单和输出：`f5ea04a1-6b63-42a8-b5a0-d1eb1827425d`。最小输入：

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:98642,phase:1,pass,log,msg:'pear!#1"
```

永久 Rust 回归保留此精确输入，并测试内存/文件加载、EOF/LF/CRLF、匹配/不匹配/新鲜 GET、保留消息字节、闭合消息及后续声明控制。PR #818 当前作者 head `3fa55ee9a74e5f155923a811d9fb1f45e70f2022` 的修复依据内容结束位置来源信息恢复终止物理后缀，只允许空、LF 或 CRLF；不会把逻辑 EOF 当作文档 EOF，也不会接纳后续声明。等价代码版本 `2043a347750621631f4ccebeef7683a90c4b25c0` 的 `cargo test --workspace --locked`、`cargo clippy -p modsec --all-targets --locked -- -D warnings` 和 7 项聚焦集成测试通过。`cargo +nightly fmt --all -- --check` 仍因未改动的 `action_list.rs`、`compile.rs` 格式问题失败；本次触及的回归文件已格式化。参与式测量不等于独立审查或验证。范围仍仅限普通终止消息文本，不声称所有标点或 SecLang 等价；等待独立当前 head 审查与验证前，Gap 保持 OPEN。

可读的补充测量材料存于 `verification/gaps/evidence/T-1563-pear/`：七个精确输入及哈希、公开原生/Rust 客户端源码、原始客户端输出和成对结果（`comparison.tsv`）。不含可执行文件；源码版本、构建命令和局限见其 README。

## 源码路径诊断与原始公开语料（T-1563）

失败发生在源码分帧之后，并非生成式 SecRule 语法拒绝：`statement::parse` 识别完整的外层双引号动作字段并保留其物理范围；`lib.rs` 仅在最终 source-origin 记录以物理文档 EOF 结束且后缀为 `""`、LF 或 CRLF 时允许恢复；`compile.rs` 首先调用生成式 PEG 动作列表解析器，该解析器正确拒绝未闭合的内层单引号。只有随后 `parse_terminal_message` 才恢复末尾 `msg` 自由文本项。现已把原始 `citrus.note-4!` 输入永久加入内存/文件回归，覆盖 EOF、LF、CRLF，断言精确保留字节以及 GET/POST/新鲜 GET 行为。解析分类现按字节而非 Rust Unicode 标点/空白类别判定，同时保留既定排除项及格式错误列表控制。原版 v3.0.17 扫描器源码（`T1563-native` artifact `9c45e20f-5fc6-472f-be7c-2c4ad949d5e4`，SHA-256 `51e0909b920f7aaf76c55e92dbc920a9d021879929a483d85a6d0286291b196b`）显示状态 `ACTION_PREDICATE_ENDS_WITH_QUOTE` 和最长匹配 `FREE_TEXT_QUOTE_MACRO_EXPANSION` 分支使用 `[^%']`；生成式文法将该文本追加至 `RunTimeString` 和 `actions::Msg`。原样的 48 个物理文件由公开 v3.0.17 客户端在内存和文件模式测量：两种模式均接受 84 个、拒绝 12 个未匹配后续声明控制；接受项共执行 252 个事务。作者侧 Rust 配对 artifact `ed3dc48d-5509-4020-91bf-4422e2f0c13c` 报告，在已发布源码 `3fa55ee9a74e5f155923a811d9fb1f45e70f2022` 上，48 个原始文件加 7 个补充文件的 110/110 结果一致；该参与式结果不是对本 head 的独立重跑。本地当前聚焦回归：检查点前工作树 `cargo test -p modsec --test final_unterminated_continued_action --locked` 7/7 通过，`cargo test -p modsec --lib --locked` 263/263 通过。不作更广泛语法、安全或等价性结论；独立审查/验证前 Gap 继续 OPEN。

## 物理续行与文件加载差异（PR #878）

本节更正任何可能暗示 #868 PEG 迁移在可观察行为上保持不变的表述。#868 改进了内存和文件加载中含逗号终止标签的接受及消息回读；笼统称其“行为保持不变”并不准确。普通空格标签是另一个独立的有界子集差异（原生在 EOF 接受 `msg:'yellow guava"`；Rust 拒绝），本次未改动。

公开独立合并后报告 #7764488520 测量了修复前源码 `2ffe881383ac63e88028a931505c3ae095dae9bf`。报告覆盖 18 种物理续行变体（三种普通标签 × LF/CRLF 前缀 × EOF/LF/CRLF 结尾）；原版 v3.0.17 在内存和文件方式均接受，并保留标签、闭合双引号及精确结尾；Rust 内存方式接受，文件方式因 `line 2: invalid action list` 拒绝。其无最终换行的具体示例：

```apache
SecRuleEngine On
SecRule REQUEST_METHOD \\
  "@streq PATCH" "id:87421,phase:1,pass,log,msg:'quince-8!#2"
```

报告记录原生文件模式 ID 87421、phase 1、消息字节 `7175696e63652d3821233222`、PATCH/GET/新鲜 PATCH 命中/未命中/命中且无干预；规则清单回读未变化。报告还含两种加载方式的矩阵、前序有序控制以及未知动作/后续声明均一致拒绝的结果。完整范围和限制见公开评论 [#7764488520](https://github.com/ADD-SP/modsec/pull/868#issuecomment-7764488520)。本记录未访问其非公开证据归档，也不声称独立重跑。

源码根因在文件来源的 EOF 资格判断，发生在有界终止语法之前：加载器将逻辑声明起始行与物理来源数比较，并从起始物理记录读取结尾。续行声明因此未被视作到达物理 EOF。PR #878 使用最终映射的来源记录及其精确结尾修复此映射/资格错误；未扩展终止语法，也未改变独立的空格标签问题。永久回归成对测试内存/文件加载和 EOF/LF/CRLF，断言 POST 拒绝及新鲜 GET 行为；同一测试目标仍保留格式错误动作/后续声明用例。

复现范围：`verification/gaps/evidence/T-1709/` 现在包含独立重建的公开最小夹具、18 个共享合成物理变体及其哈希、原生源码和原始输出，以及修复前/修复后的 Rust 测试日志。命令为 `cargo test -p modsec --test final_unterminated_continued_action --locked`；原生构建/运行命令和允许记录的 v3.0.17 来源信息见证据 README。它不是 #7764488520 的原始私有 43 文件语料，也不是该报告全部精确源输入；未访问私有归档。这是一份范围明确且可复现的成对报告，不声称重复原始实验。Gap 仍保持 OPEN，待当前 head 独立验证并处理剩余空格标签范围。
