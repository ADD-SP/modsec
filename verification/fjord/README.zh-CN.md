# Fjord 生成器

Fjord 是独立、确定性的 ModSecurity v3.0.17 风格规则用例生成器，仅用于验证；它不链接规则引擎，也不发送网络流量。行协议向 stdout 每行输出一个紧凑 v1 JSON 用例；诊断信息写入 stderr。

## 构建与使用

```sh
cargo test --locked
cargo run --release -- --seed 42 --count 100 --mode mixed --offset 0 > cases.jsonl
cargo run --release -- --seed 42 --count 1000 --mode foundation > foundation.jsonl
```

必需参数：`--seed <u64>`、`--count <n>`、`--mode grammar|combination|mutation|mixed|foundation`；可选 `--offset <n>` 用于可复现分片。同一生成器版本和参数会为每个索引生成逐字节相同的记录。`mixed` 按全局 offset 在前三种模式间轮转。

## 模式与限制

- `grammar`：通过类型化 SecLang 表达式和有界递归构造规则、链、动作、标记、配置及多行文档。生成的 Rust 目录保存官方 Bison 文法全部 459 个原始分支；分支选择采用由 seed 旋转的确定性循环（而非随机抽样），每 459 个分支序号会遍历全部清单项；源码导向的渲染器包含递归 input/line/target/action-list/setvar-action 分支。每项清单分类为具体见证、已知参考实现拒绝、依赖资源或不支持；C++ 语义动作不会执行，因此**不代表**所有分支均生成不同且有效的 SecLang 输入。
- `combination`：以可复现笛卡尔轮转系统遍历变量、操作符、转换和动作维度，包含配对条件/动作及链规则。
- `mutation`：在生成的规则父项上系统变异目标、操作符、阶段、动作、ID、变量、引号、分隔符及行结构；即使拒绝候选也保留合成事务。每 17 个用例包含一个未变控制项及全部 16 种变异类别。
- `mixed`：确定性穿插前三种模式。
- `foundation`：用于早期引擎功能检查的子集：条件匹配/不匹配、TX 写入及后续读取、动作/拒绝/状态码、链条件、重复请求头、请求体和响应宿主输入，并每九个用例加入一个无效 phase 的加载拒绝见证。它不声称覆盖广泛语法。

每条规则输入包含配置（`SecRuleEngine On` 及请求/响应体设置）。事务为合成且本地；不会隐式添加 Host 头。每个用例包含可选探针变量名。ID 只是元数据，不保证唯一性。`rules` 是 UTF-8 JSON 字符串；JSON 解码后保留精确规则字节。

## 版本与覆盖记录

生成器版本：0.1.0。Schema：v1。基准语法源为 ModSecurity 3.0.17 `/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy`，检查清单和 Rust 分支目录由 `tools/grammar_inventory.py` 提取（15 个非终结符、459 个分支）；扫描器 `/opt/modsecurity-3.0.17/src/parser/seclang-scanner.ll` 在此源码快照中有 383 个命名 Flex 定义。清单记录两个输入的 SHA-256 和扫描器命名定义，但不声称执行 Flex 规则。源码导向的具体渲染器目前覆盖部分指令/规则、变量和操作符终结符、运行时字符串、递归目标/动作列表、setvar 动作及审计配置；完整清单范围大于当前可执行渲染范围。其他模式扩展请求/响应/事务/时间/文件/集合变量、字符串/正则/数值/校验操作符、转换、TX 修改、干扰性/非干扰性动作、动作/ID/阶段/变量/操作符错误变异、请求/响应体、重复请求头和配对 TX 探针。参数为 seed、mode、count、offset。清单仅用于产生式计数，不证明每一分支均可达或渲染正确。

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

程序根据公开 `RulesSet::load` 返回值报告加载接受情况；不执行事务，也不是差异验证器。本环境 `pkg-config --modversion modsecurity` 为 3.0.17。作者的初始冒烟测试中，seed 42 的 grammar 模式 100/100 被接受；mutation 模式 100 个用例中 50 个接受、50 个拒绝（ID 对应原始记录）。这只是作者侧语法反馈，不计入 §5.5 正式有效对照数量；当前环境没有 Rust 引擎。此探测工具尚未经过独立审查。

### 公共参考事务效果自测（作者侧）

可单独运行宿主效果检查：

```sh
g++ -std=c++17 -Wall -Wextra -Werror reference/transaction_smoke.cc \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/fjord-tx-smoke
/tmp/fjord-tx-smoke
```

该测试加载合成 URI 规则，调用公开连接、URI、请求头和请求体阶段；规则写入并读取 `TX:fjord` 后，断言公开宿主干预为 disruptive 且状态码为 418。这只是针对本机未修改 3.0.17 API 的有限作者自测，不代表与 Rust 引擎兼容。当前 Rust 测试共 35 项；`cargo llvm-cov --locked --all-targets --summary-only` 测得行覆盖率 93.04%（区域覆盖率 94.63%）。无效 CLI 参数和部分错误分支仍未覆盖。文法备选项清单完整用于计数，但产生式派生仍是代表性子集，而非穷举。

运行 `bash reference/self_test.sh` 可执行两类作者侧参考检查：脚本构建生成器和临时 C++ 二进制，用公开加载器检查各 64 个 grammar、combination 用例均被接受，并确认 foundation 和 mutation 样本均同时包含接受和拒绝结果，最后检查 TX 到宿主干预的事务效果。它们是有限的作者侧探测，不计为差分用例。需要本机安装未修改的 ModSecurity 3.0.17，不发送网络流量。
