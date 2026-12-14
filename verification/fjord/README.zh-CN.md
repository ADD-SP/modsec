# Fjord 生成器

Fjord 是独立、确定性的 ModSecurity v3.0.17 风格规则用例生成器，仅用于验证；它不链接规则引擎，也不发送网络流量。行协议向 stdout 每行输出一个紧凑 v1 JSON 用例；诊断信息写入 stderr。

## 构建与使用

```sh
cargo test --locked
cargo run --release -- --seed 42 --count 100 --mode mixed --offset 0 > cases.jsonl
cargo run --release -- --seed 42 --count 1000 --mode foundation > foundation.jsonl
```

必需参数：`--seed <u64>`、`--count <n>`、`--mode grammar|combination|mutation|mixed|foundation`；可选 `--offset <n>` 用于可复现分片。同一生成器版本和参数会为每个索引生成逐字节相同的记录。`mixed` 按全局 offset 在前三种模式间轮转。

可选 `--trace <path>` 将来源信息写入独立 JSONL sidecar，不改变 stdout 用例或其 ID。Sidecar 描述组合器见证树；`null` 表示该用例来自其他 grammar 渲染路径，而非没有来源。

## 模式与限制

- `grammar`：生成带源码追踪的官方嵌套 SecRule 链，头规则包含 ID、phase 和动作，子规则使用链上下文允许的字段；子条件在命中/未命中间变化，配对合成事务保留在同一用例中。Sidecar 分别追踪头部 expression、链动作和子变量语法的源码分支。不支持或依赖资源的分支仍 fail-closed。公开加载器自测使用未经修改的 v3.0.17；这是本地证据，不是独立差异验证。
- `combination`：以可复现笛卡尔轮转系统遍历变量、操作符、转换和动作维度，包含配对条件/动作及链规则。
- `mutation`：在生成的规则父项上系统变异目标、操作符、阶段、动作、ID、变量、引号、分隔符及行结构；即使拒绝候选也保留合成事务。每 17 个用例包含一个未变控制项及全部 16 种变异类别。
- `mixed`：确定性穿插前三种模式。
- `foundation`：用于早期引擎功能检查的子集：条件匹配/不匹配、TX 写入及后续读取、动作/拒绝/状态码、链条件、重复请求头、请求体和响应宿主输入，并每九个用例加入一个无效 phase 的加载拒绝见证。它不声称覆盖广泛语法。

每条规则输入包含配置（`SecRuleEngine On` 及请求/响应体设置）。事务为合成且本地；不会隐式添加 Host 头。每个用例包含可选探针变量名。ID 只是元数据，不保证唯一性。`rules` 是 UTF-8 JSON 字符串；JSON 解码后保留精确规则字节。

## 版本与覆盖记录

生成器版本：0.1.0。Schema：v1。基准语法源为 ModSecurity 3.0.17 `/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy`，清单包含 15 个非终结符、459 个分支；扫描器快照有 383 个命名 Flex 定义。清单不表示执行 Flex 规则。渲染器只覆盖部分指令、变量、操作符、运行时字符串、动作等分支；其他模式扩展语义类别，但未逐一关联到官方分支。

**覆盖限制：**清单包含 15 个产生式/459 个分支，范围大于当前可具体渲染的内容。本实现加入真实源码追踪链组合，但不声称穷尽语法分支、覆盖所有指令、覆盖上下文敏感扫描器，或已测量被接受样本的分支覆盖率。

**范围限制：**这是确定性的结构化、受产生式启发的生成和组合采样，不是完整 `.yy` 文法的解析器，也不是穷举器。只有独立运行的公开加载器探测可以判定样例在 v3.0.17 中的加载结果；它不验证事务行为或引擎兼容性。没有经审查的工具实际执行参考实现和 Rust 实现并对实际用例去重时，任何生成数都不构成 §5.5 有效差异对照数量。

## 依赖与质量证据

工作区刻意不使用第三方依赖；Cargo.lock 仅含本地包。因此无直接或传递 crate 需要 pubtime、`cargo audit` 或 `cargo deny` 检查。添加依赖后须重新核查。命令：`cargo test --locked`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo +nightly fmt --all -- --check`，以及（工具已安装时）`cargo llvm-cov --locked --all-targets`。

## 离线参考加载器探测（作者自测）

`reference/load_batch.cc` 是使用已安装公开 C++ API 的验证辅助程序，每个以 NUL 分隔的规则文档均创建新的 `RulesSet`。在此目录构建：

```sh
g++ -std=c++17 -Wall -Wextra -Werror reference/load_batch.cc \
  $(pkg-config --cflags --libs modsecurity) -o reference/load_batch
cargo run --quiet -- --seed 42 --count 100 --mode grammar \
  | (cd reference && python3 check_generated.py)
```

加载器探测程序根据公开 `RulesSet::load` 返回值报告加载接受情况，不执行事务。另有事务冒烟适配器会执行有限的固定阶段序列，详见上文；它不是差异验证器。本环境 `pkg-config --modversion modsecurity` 为 3.0.17。作者的初始冒烟测试中，seed 42 的 grammar 模式 100/100 被接受；mutation 模式 100 个用例中 50 个接受、50 个拒绝（ID 对应原始记录）。这只是作者侧语法反馈，不计入 §5.5 正式有效对照数量；当前环境没有 Rust 引擎。两种探测均未声称经过独立审查。

### 公共参考批量事务探测（作者侧）

可单独运行宿主效果检查：

```sh
g++ -std=c++17 -Wall -Wextra -Werror reference/transaction_smoke.cc \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/fjord-tx-smoke
/tmp/fjord-tx-smoke
```

持久批处理适配器虽接收生成的 JSON 文档，但仅传递 SecLang、method 和 URI；每条记录创建新的 `RulesSet` 和 `Transaction`，报告加载结果、公开 RuleMessage 回调中的规则 ID 及干预状态码。生成的请求头、请求体和探针名称均未传递。适配器使用固定请求阶段顺序，忽略事务处理返回值，也不报告所述变量探针。回调使用未修改的 v3.0.17 公共 API。`self_test.sh` 断言状态类别、至少一个已接受且有匹配记录的用例、已接受用例的 403 状态，以及已接受的匹配非阻断用例；这些断言不能证明生成规则链的命中/未命中配对。单独的手写 TX 到 418 自测只是有限夹具。上述作者侧检查不是独立验证，也不代表与 Rust 引擎兼容。前文历史覆盖率/测试数字不代表当前修订。文法备选项清单完整用于计数，但产生式派生仍是代表性子集，而非穷举。

运行 `bash reference/self_test.sh` 可执行作者侧参考检查：脚本构建生成器和临时 C++ 二进制，用公开加载器检查每个 seed 下 64 个 grammar、combination 用例均被接受，按状态字段确认 foundation 和 mutation 样本同时包含 ACCEPT 与 REJECT，然后检查独立 TX 到宿主干预夹具及 foundation 批次的有限输出断言。这些检查不计为差分用例。需要本机安装未修改的 ModSecurity 3.0.17，不发送网络流量。

## 公共加载器自测证据

运行 `reference/self_test.sh` 会在 `${TMPDIR:-/tmp}` 下创建独立证据目录，并打印目录路径。检查器启动前先将生成器 stdout 保存为 JSONL，因此检查器失败时仍可保留原始输入，且不会造成生成器 broken pipe。目录中保留 JSONL、TSV 及加载器和事务的独立 stderr 日志。并发运行之间使用不同目录和二进制文件。

便携配置：`--profile portable` 会在 `REQUEST_URI @streq` 条件及配套 URI 中加入由种子派生的 64 位令牌，构造真实命中/未命中。规则将令牌写入 `TX:fjord`；唯一探针为 `TX:fjord`。标记规则 ID 900000 与生成区间 930000–989999 及初始化规则 929999 不相交；测试检查区间和抽样生成规则。参考自测检查三个种子的加载接受性，并针对 96 条生成的组合用例检查公开 v3.0.17 规则日志效果：仅当 URI 命中时观察到标记 ID，且命中/未命中均出现。其他生成规则也可能记录日志，因此断言仅针对标记 ID。这是范围有限的合成夹具断言，并非对任意生成规则变量效果的完整比对。

依赖年龄证据：提交的锁文件仅包含本地 `fjord-generator` 包，不含第三方 crate，因此无须核验任何 crates.io 版本发布时间。`cargo audit` 与 `cargo deny check` 均成功；`cargo llvm-cov --all-targets --summary-only` 总行覆盖率为 93.24%（main 89.30%，grammar 97.40%）。
