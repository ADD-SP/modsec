# Juniper 基于语法的用例生成器

Juniper 输出 v1 批处理传输格式，每行一个紧凑 JSON 用例。它是独立工具，不依赖或链接被测引擎。规则使用 ModSecurity SecLang 指令，事务为合成且仅限本地的输入。

```sh
cargo run --release -- --seed 17 --count 100 --mode mixed --offset 0
```

模式为 `grammar`、`combination`、`mutation`、`mixed`、`foundation` 和 `stateful`。`--seed` 与 `--count` 必填，offset 默认为零；全局用例索引决定选择，因此相同 seed 的相邻分片可复现未分片序列。Mutation 即使生成畸形候选仍保留合成事务，以便参考实现接受时可执行，拒绝时也保留输入上下文。Foundation 聚焦 method/URI/ARGS/header 条件、基础转换、TX 写入/回读、pass/log 和 deny/status。Stateful 使用同一规则集生成两个有序请求，覆盖每事务 TX 写入/回读及持久 IP 集合更新/读取。参考自测通过未修改的 v3.0.17 公共 API 检查生成用例；持久集合后端行为须依据观测结果解释，不预设生成器期望为事实。

```sh
cargo run --release -- --seed 17 --count 100 --mode mixed --offset 0
```

模式为 `grammar`、`combination`、`mutation`、`mixed`、`foundation` 和 `stateful`。必须提供 `--seed` 与 `--count`；`--offset` 默认为零。全局用例索引决定选择，因此相同种子的相邻分片可重现未分片序列。Mutation 模式即使面对畸形候选也保留合成事务，以便参考实现若接受时可执行，拒绝时仍具备输入上下文。Foundation 是聚焦子集：方法/URI/ARGS/请求头条件、基本转换、TX 更新与读取、pass/log 和 deny/status 动作。Stateful 模式以同一规则集生成两个有序请求，覆盖每事务 TX 写入/读取及持久 IP 集合更新/读取。参考自测通过未修改的 v3.0.17 公共 API 检查生成用例；此有限样本不代表广泛兼容性。

生成器包版本：`0.1.0`；传输版本：`v:1`。规则来源基线为 ModSecurity v3.0.17，归档 `/opt/modsecurity-v3.0.17.tar.gz` 的 SHA-256 为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`；公开参考库报告版本 `3.0.17`。随机数使用按全局用例索引播种的 SplitMix64 流。已提交 Cargo 工作区无依赖。

覆盖维度包括请求变量、响应状态、标量与集合操作符、转换选择、阻断与非阻断动作、TX 算术/回读、语法拒绝，以及请求头/请求体/URI 输入。Combination 模式将八种目标/操作符组合约束为与合成方法、URI/query、请求头/cookie、请求体或客户端 IP 相匹配；转换限定为保持测试值可用的形式，动作限定为 pass/log、TX 更新和 deny/status。Grammar/mixed 配置仍更宽泛，可能包含不匹配的组合。随机性会改变有意义的规则选择和输入，而不只是标识符。ID 不透明，不能作为用例唯一性的证据。

字典选择器使用按用例播种的动态参数/请求头/cookie 键；正则选择器形式使用 `.*` 并配套填充集合。Combination 模式的 query 字面量包含每个用例独立生成的 64 位种子 token，并将同一 token 同时置入 `ARGS_GET` 操作符参数和匹配的 query 值。可执行测试断言存在大量不同键并验证规则/输入对应关系，而不是把 ID 或无关夹具变化当作有效熵。

语法模式的产生式依据是 v3.0.17 原版 `src/parser/seclang-parser.yy` 中 `expression: DIRECTIVE variables op actions`、`SecAction actions`、`variables_pre_process`、`variables_may_be_quoted`、`actions_may_quoted`，以及 `src/parser/seclang-scanner.ll` 的词法规则。派生 trace 会进入递归目标列表（普通/排除/计数成员）、变量、操作符、转换、递归动作序列和目标预处理选择。动作序列由零到两个非干预 `act` 节点和一个末尾 pass/deny 节点组成，保持有效顺序并组合出多种语义动作。转换列表同样由一到三个不重复的 `t` 节点构造，或单独选择 `t:none`，而非从固定序列表中选择。每 12 个 grammar 索引会从派生动作列表构造 `SecAction`；运行时字符串宏从 TX、MATCHED_VAR、REQUEST_METHOD 变量节点中派生，并一致用于操作符/消息字段。属性约束要求选择器或列表修饰符使用双引号；其他情况允许有效的不带引号目标。目标替代形式包括管道变量、排除和计数。终结符采样器包含 93 个已实现的扫描器变量拼写（包括 `REQBODY_*`），并排除 v3.0.17 解析器明确报告不支持的 `WEBSERVER_ERROR_LOG`。计数修饰符按属性仅用于集合变量；标量目标只允许普通或排除形式。字面量与正则字典选择器依据官方 `var -> VARIABLE_* DICT_ELEMENT | DICT_ELEMENT_REGEXP` 族派生；query/header/cookie 键会变化，正则选择器匹配合成主机输入中的键。生成的 query/header/cookie 输入包含全部候选值。转换按动作列表节点顺序输出。动作列表覆盖带引号的递归序列，以及已验证的不带引号独立 ID 形式；尝试的不带引号逗号分隔动作列表被 v3.0.17 加载器拒绝，因此未用于生成。变异从派生父项循环执行九类修改：畸形正则、未知动作、可执行的目标/操作符与 ARGS 变化、排除/计数目标列表、setvar 节点变化和转换序列变化，以及移除 actions 节点的结构性拒绝变异；均保留合成事务。链式规则现在从四种父/子目标与操作符组合中选择，并配套构造方法和 URI。下方加载器证据仅为冒烟检查。这仍是有限的语法生成，不覆盖完整语法。配置/指令族、动作参数转义、链结构、宏展开和阶段交互覆盖仍有限。生成语料须在两种引擎上执行后，才可计入差异验证。

## 本地参考实现冒烟检查（开发证据）

### 可复现的多种子 grammar 自测

从仓库根目录执行 `cd verification/juniper`，再运行 `./reference-check.sh`。
依赖 pkg-config ModSecurity 3.0.17、C++17、YAJL、Python 3 和 Cargo。脚本以
locked 模式对 seed 62912、99123、20261214 各生成恰好 1,024 条 grammar 用例；
按 `g++ -std=c++17 reference-batch.cpp $(pkg-config --cflags --libs modsecurity yajl) -o /tmp/jb`
编译批处理检查器；并逐种子核实加载总数以及批处理输出记录数/接受数均恰为
1,024。没有预期字段的用例会标记为 `observed-only, no expected field`，绝不视为
通过；整批没有被实际检查的显式预期时退出码为 3。任一事务预期失败时整例标记
`checked-fail`；只有所有事务均有预期且全部通过时才标记 `checked-pass`。脚本加入
按序排列的通过/失败/无预期回归用例，并覆盖格式错误断言和故意不匹配。JSONL 结构化输出保留有序的
阶段/事务 RuleMessage 类型化 ID 与 ordinal、实际宿主返回值、已执行/省略阶段及
干预字段；绝不从自由文本诊断推断权威 ID。此项仅用未修改的本地 3.0.17 API 和
合成夹具进行生成器自测，不是正式比较器，也不构成 Rust 引擎差异验证证据。

### 语义覆盖映射（官方 v3.0.17 parser）

| 生成器已实现替代项 | 官方来源产生式/行号 | 省略项、原因及后续行动 |
|---|---|---|
| 规则表达式、SecAction、变量、操作符和动作外壳 | `seclang-parser.yy:1116` (`expression`)、`:887-911` (`actions`)、`:914-953` (`op`) | 仅采样而非穷举；后续扩展须经参考加载器检查。 |
| 变量列表、管道成员、排除/计数修饰符及引号形式 | `:1853-1901`（变量预处理/列表）、`:1941+` (`var`) | 标量计数因修饰符仅适用于集合而排除；保留属性约束并添加定向夹具。 |
| 递归动作序列与转换节点 | `:898-911`、`:2716+` (`act`)，以及 scanner 转换 token | 参数转义和动作值语法未完整建模；逐项扩展并参考加载验证。 |
| 93 种变量拼写、30 种操作符形式、36 种转换名称 | `:1941+`、`:914+`、`:2716+` 及 scanner 规则 | `WEBSERVER_ERROR_LOG` 被解析器明确判为不支持，故省略。文件检查操作符因本地参考配置缺失而省略；后续仅在能提供安全隔离配置/夹具时补充，不访问外部文件。 |
| 21 种安全配置指令拼写 | `seclang-parser.yy` 中 expression 之前的配置产生式；值固定为无害值 | 外部文件、上传路径、远程规则等有资源加载效果的指令为避免外部作用而省略；除非能证明合成隔离语义，否则继续省略。配置与候选规则/事务正交，不宣称影响每个事务。 |
| 链式规则、运行时宏、合成请求输入 | `:1116+` 的 expression 分支及 scanner 宏/变量 token | 链结构及宏/阶段交互有限；通过隔离的公开加载与效果夹具逐步扩展。 |

行号对应未修改的 `/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy`。
以上表示有界采样器覆盖，并非完整语法兼容声明。

当前可复现的参数与有限公开参考结果（`reference-check.sh`，已安装且未修改的 v3.0.17）：grammar seed 62912，512 条、全部接受；combination seed 24301，512 条语义配对用例、全部接受；mutation seed 991737，512 条基于父规则的候选，342 接受 / 170 拒绝；foundation seed 7，四条用例中断言了两项宿主干预（418 和 403）。Grammar 采样类别包括 93 种已实现变量拼写、30 种操作符形式、全部 36 个转换语法 token、20 种非干预动作节点和八种结尾动作、递归目标列表、SecAction、宏、链、引号形式及八种配置指令。这些数字仅描述建模/采样覆盖及加载器或效果冒烟，不属于正式差异验证用例数，也不表示覆盖完整。

脚本还逐项分类变异结果：每个畸形正则和未知动作变异都必须被参考加载器拒绝；被接受的父规则节点变异必须成功加载。无动作的结构性替代项单独记录，因为它的加载结果属于需观察的版本行为，不能由语法标签预先推定。

使用已安装且未经修改的 ModSecurity `3.0.17` 公共 API（`pkg-config --modversion modsecurity`），临时 C++ 加载器调用 `modsecurity::msc_rules_add` 检查了 `grammar`、`combination`、`foundation` 三种模式各 250 条生成规则（`--seed 99`），750 条均返回非负加载结果。这仅是加载接受性的抽样，不证明执行等价、所有种子的有效性或变异拒绝质量。临时检查程序保留在仓库外，不是运行时依赖。

扩展目标列表派生后，使用公开 `RulesSet::loadFromUri` 加载器抽样：`--seed 99 --count 100 --mode grammar` 生成的 **100/100** 用例均被接受。该本地诊断由临时 C++ 循环读取未改动的 `rules` 载荷完成，并非已提交的参考测试套件。它仅证明该种子/模式样本的加载接受性；未执行事务，且未覆盖组合、变异或其他种子。此前 750 条的证据来自前一版采样器，不能视为当前检查点的验证。

已提交的 `reference-smoke.cpp` 现在也可接收生成规则文件及预期干预状态。使用已安装的公开 API，对 `--seed 7 --count 3 --mode foundation` 的索引 2 用例加载并执行合成 `GET /` 事务后，生成的 `REQUEST_URI @rx ^/` deny 规则产生预期宿主干预状态 **403**。复现步骤：使用 `g++ -std=c++17 verification/juniper/reference-smoke.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/juniper-reference-smoke` 编译；将第 2 个用例的 `rules` 字符串提取到 `/tmp/generated.rules`；运行 `/tmp/juniper-reference-smoke /tmp/generated.rules 403`。这只是一次公开参考实现的效果冒烟测试，并非 Rust 引擎差异验证。

在同一未修改加载器上的变异采样诊断：`--seed 99 --count 100 --mode mutation` 得到 50 条接受、50 条拒绝。拒绝用例平分为畸形正则表达式（`@rx [`，操作符初始化失败）和未知动作（`invalidAction`）；两类均保留合成事务。这仅是这些精确变异的有限证据。先前对未知操作符的实验表明此类 token 可能被解释为运行时正则表达式，因此改用无效正则变异。

以 seed 123 生成一百万条 foundation 用例后，对每条用例的 `rules` 与规范化的 `transactions`（排除 `id`）计算 SHA-256，得到一百万个不同载荷。这是生成器冒烟测量，并不证明差异验证有效或有效规则语义均不重复：此 profile 有意改变 query/path/body 主机输入，以支持功能检查。

## 开发

在此目录运行 `cargo test --locked`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo +nightly fmt --all -- --check`、`cargo llvm-cov --summary-only`、`cargo audit` 和 `cargo deny check advisories bans sources licenses`。当前工作区没有第三方 crate，因此没有需满足 336 小时发布时间要求的直接或传递依赖；`Cargo.lock` 仅包含工作区自身。最近检查：25 项测试通过，Clippy/fmt 通过，LLVM 行覆盖率 95.62%，audit 无问题，deny 的 advisories/bans/licenses/sources 检查通过。

最近一次有界官方加载器检查（未修改的已安装 v3.0.17，公开 `RulesSet::loadFromUri`，seed 20261213，每种模式 128 条）：grammar 128/128 接受，combination 128/128 接受，foundation 128/128 接受，mutation 96 接受/32 拒绝。拒绝的是畸形正则和未知动作分支；有效变异分支均成功加载。规则从单条生成的 v1 JSON 行中提取，并交给临时公开 API 加载循环。这只是有界加载证据，不代表执行或差异验证。`reference-smoke.cpp` 还确认了前文所述 foundation 用例的宿主干预结果。此处不声称所有生成规则或事务都已通过参考实现加载/效果检查。

`reference-loader-check.cpp` 是公开 API 批量加载检查器，可检查接受/拒绝候选。使用 `g++ -std=c++17 -Wall -Wextra -Werror verification/juniper/reference-loader-check.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/juniper-reference-loader` 编译，然后将提取的规则文件作为参数传入；它输出逐文件结果和总计。seed 991737、512 条 mutation 样本在未修改的 ModSecurity 3.0.17 上得到 342 接受 / 170 拒绝。这只是有界加载证据，不证明每种变异或事务行为。

从仓库根目录运行 `verification/juniper/reference-check.sh` 可复现各 512 条 grammar 与语义配对 combination 加载样本、固定变异加载样本及两项 foundation 宿主效果断言。需要本地安装的 ModSecurity 3.0.17 开发包、`pkg-config`、C++17 编译器、Python 3 和 Cargo。脚本只在 `/tmp` 使用临时文件，不联网，仅使用合成事务。加载数量是特定版本/构建的冒烟预期，不是通用 API 保证。

扩展 `op` 替代项和链式规则夹具派生后，使用新 seed 99123 生成 512 条 grammar 用例，并通过未修改的已安装 ModSecurity 3.0.17 公开 RulesSet API 全部加载成功（512/512）。该样本涉及当前采样的链形式，但不代表完整语法均可接受或事务行为等价。

最近一次变异/配置加载器采样（未修改的 v3.0.17 公开 API，seed 8123，每类 512 条）：grammar 512 条接受；combination 512 条接受；foundation 512 条接受；mutation 342 条接受、170 条拒绝。该样本包含有效节点变异和拒绝候选，包括移除动作节点。上文早期 100 条变异样本早于结构变异，不能与此结果混为一谈。这里只记录加载结果，不代表差异行为验证。

针对新增字面量/正则 `DICT_ELEMENT` 选择器派生的专项检查使用 seed 7171、512 条 grammar 用例和未修改的 v3.0.17 公开加载器，512 条全部加载成功。选择器正则均与其匹配的主机输入键配对。此项仍仅是加载器证据。

动作节点覆盖 TX 修改（算术值随用例变化）、过期时间、捕获、消息/logdata、tag/severity、log/nolog、rev/ver/accuracy/maturity 元数据、合成 setenv、auditlog 控制、multiMatch 和 ctl 引擎模式。递归派生保留动作顺序，并以 pass/deny/allow/redirect 动作之一收尾。可达性测试断言这些类别；当前 grammar 配置由可复现脚本通过参考加载器检查。尚未全面观察元数据/log/setenv/ctl 的宿主效果。

递归组合转换节点后，seed 3344 生成每种模式 256 条并使用未修改的已安装参考加载器检查：grammar 256/256 接受，combination 256/256，foundation 256/256，mutation 172 接受/84 拒绝。此项仅采样加载初始化，不评估转换结果。

递归目标列表增长及修饰符传播使用 seed 4162 与未修改的 v3.0.17 公开加载器采样（每种模式 256 条）：grammar、combination、foundation 均 256/256 加载成功；mutation 接受 172 条、拒绝 84 条。单元可达性测试另行确认深度 1–4 和全部三类修饰符；加载证据不等于运行时目标语义验证。

已提交的 C++ 公开 API 冒烟程序也可验证生成的 TX 写入/读取宿主效果。seed 7 的 foundation 索引 1 生成 `ARGS @contains hit` 与 `setvar:tx.juniper=1`，随后读取 `TX.juniper @streq 1` 并 deny。提取该用例规则后运行 `/tmp/juniper-reference-smoke /tmp/generated.rules 418 '/?x=hit&case=1' POST`；ModSecurity 3.0.17 产生预期宿主干预状态 **418**。该测试执行生成的事务夹具；它仍是单个有界参考效果检查，并非差异验证。

运行时字符串变量替代项使用 seed 991、256 条 grammar 用例并通过未修改的 v3.0.17 公开加载器检查，全部 256 条加载成功。此项仅为语法/初始化证据；未全面检查宏展开值和事务结果。

针对 v3.0.17 扫描器拒绝不带引号的逗号分隔动作文本，已用公开加载器检查带引号和不带引号形式。生成器现在使用带引号的递归动作列表，或不带引号的独立 `id:<n>`。seed 555 的 512 条 grammar 用例全部加载成功（512/512）。这只是采样解析/初始化证据，不是完整语法证明。

规则 ID 按主规则、SecAction、链、运行时宏规则、通用 TX 探针及 foundation TX 效果规则使用互不重叠的范围。单元测试覆盖有碰撞风险的索引样例，确认每份完整生成规则文件中的 ID 唯一（这是 v3.0.17 加载成功所需条件）。

扩展变量终结符/集合属性采样使用 seed 8080、1,024 条 grammar 用例，并通过未修改的已安装 v3.0.17 公开加载器检查：1,024/1,024 接受。变量拼写依据 `seclang-parser.yy` / `seclang-scanner.ll` 中别名；明确不支持的一个变量终结符被有意排除。该样本不代表变量行为覆盖完整。

grammar 模式的操作符派生现覆盖官方解析器 `op` 产生式中的 30 种操作符形式，包括无参数校验/检测操作符、数值比较、字符串比较、IP 匹配、身份证件/卡验证、全局正则及否定形式。由于本地参考构建缺少外部文件检查配置且会拒绝，故省略可选文件检查操作符。确定性可达性测试覆盖输出的替代项。这仍是有限的建模子集，不包括全部操作符产生式，也不保证语义兼容。

递归转换节点采样器也从 10 个名称扩展为 36 个，取自 v3.0.17 `act` 转换替代项。新 seed 883401 的 512 条 grammar 规则全部通过未修改的已安装参考 `RulesSet::loadFromUri` API 加载。这只是有界解析检查，不验证转换结果；采样器仍组合 1–3 个不同节点（或独占的 `t:none`）。

当前源码参考效果复测（seed 7，foundation 索引 1 和 2）：通过 `pkg-config modsecurity` 编译的公开 API 程序执行了两份生成规则。索引 1 匹配 `ARGS:x`、设置 `TX.juniper`，后续 TX 条件触发预期的 418 干预；索引 2 匹配 URI 并产生预期的 403 干预。复现命令详见英文文档。第一条用例因未安装日志回调而产生参考警告，但干预断言成功。这只是有限自测，不是引擎差异运行或全面的生成事务验证。


固定组合样本（seed 24301、512 条）全部加载成功；当前检查器要求所有样本预先声明的预期全部通过，否则以非零退出。检查发现一个生成器配对缺陷：`setvar:tx.juniper=+1,pass` 分支被赋予正向预期，但该动作不会生成独立 callback/audit witness 所需的 RuleMessage。组合模式现为该分支增加 `log`，使预期可被独立观测。此前记录的 400/112 统计早于当前 witness 修正，不能作为当前通过率证据。报告按事务保留 callback ID、结构化 audit ID 与干预信息。Callback ID 表示 RuleMessage 回调事件，audit ID 表示 H 审计 JSON 中保留的消息，两者作用域不同。破坏性动作可能中断阶段执行，宿主干预查询也可能消费/重置证据，因此两个渠道不可互换。
