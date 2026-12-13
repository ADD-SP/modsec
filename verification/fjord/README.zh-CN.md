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

- `grammar`：按混合进制顺序展开官方 `variables_may_be_quoted`、`op`、`actions_may_quoted` 产生式中的嵌套选择，再组合 SecRule、链、SecAction 和 SecMarker 结构。变量、操作符和动作沿嵌套产生式选择变化，而非仅加入外观随机性。仍是有限产生式子集，并非完整文法。
- `combination`：以可复现笛卡尔轮转系统遍历变量、操作符、转换和动作维度，包含配对条件/动作及链规则。
- `mutation`：刻意变异词法、指令、操作符、动作、阶段、引号和截断；拒绝导向用例不带事务，合法外观的控制用例带一个事务。
- `mixed`：确定性穿插前三种模式。
- `foundation`：用于早期引擎功能检查的子集：条件匹配/不匹配、TX 写入及后续读取、动作/拒绝/状态码、链条件、重复请求头、请求体和响应宿主输入。它不声称覆盖广泛语法。

每条规则输入包含配置（`SecRuleEngine On` 及请求/响应体设置）。事务为合成且本地；不会隐式添加 Host 头。每个用例包含可选探针变量名。ID 只是元数据，不保证唯一性。`rules` 是 UTF-8 JSON 字符串；JSON 解码后保留精确规则字节。

## 版本与覆盖记录

生成器版本：0.1.0。Schema：v1。语法基准：ModSecurity 3.0.17 `/opt/modsecurity-3.0.17/src/parser/seclang-parser.yy`（约 887–907 行的 `actions`/`actions_may_quoted` 产生式；约 1853–1920 行的 `variables`、引号形式、`PIPE`、`VAR_EXCLUSION` 和 `VAR_COUNT`），以及扫描器 `seclang-scanner.ll` 和官方 SecLang 源码树。语法扩展的产生式维度为 8 种变量/列表形式 × 8 种显式/隐式/否定操作符形式 × 6 种动作，并组合 4 种指令/链结构；输出依次遍历嵌套选择。组合模式另从更广的变量/操作符/转换/动作池取样。这是有界的语法派生子集，不是可执行的完整文法解释器。候选池覆盖官方变量标识符/集合、操作符、转换、阶段、动作列表、链及指令形态。覆盖类别包含请求/响应/事务/时间/文件/集合变量；字符串、正则、数值和校验操作符族；转换；TX 更新、干扰性/非干扰性动作；链和多变量目标；动作、ID、阶段、变量和操作符的错误变异；请求/响应体、重复请求头和 TX 探针。参数为 seed、mode、count、offset。

**范围限制：**这是确定性的结构化、受产生式启发的生成和组合采样，不是完整 `.yy` 文法的解析器，也不是穷举器。只有独立运行的公开加载器探测可以判定样例在 v3.0.17 中的加载结果；它不验证事务行为或引擎兼容性。没有经审查的工具实际执行参考实现和 Rust 实现并对实际用例去重时，任何生成数都不构成 §5.5 有效差异对照数量。

## 依赖与质量证据

工作区刻意不使用第三方依赖；Cargo.lock 仅含本地包。因此无直接或传递 crate 需要 pubtime、`cargo audit` 或 `cargo deny` 检查。添加依赖后须重新核查。命令：`cargo test --locked`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo +nightly fmt --all -- --check`，以及（工具已安装时）`cargo llvm-cov --locked --all-targets`。

## 离线参考加载器探测（作者自测）

`reference/load_batch.cc` 是使用已安装公开 C++ API 的验证辅助程序，每个以 NUL 分隔的规则文档均创建新的 `RulesSet`。在此目录构建：

```sh
g++ -std=c++17 -Wall -Wextra -Werror reference/load_batch.cc \
  $(pkg-config --cflags --libs modsecurity) -o reference/load_batch
cargo run --quiet -- --seed 42 --count 100 --mode grammar \
  | python3 reference/check_generated.py
```

程序根据公开 `RulesSet::load` 返回值报告加载接受情况；不执行事务，也不是差异验证器。本环境 `pkg-config --modversion modsecurity` 为 3.0.17。作者的初始冒烟测试中，seed 42 的 grammar 模式 100/100 被接受；mutation 模式 100 个用例中 50 个接受、50 个拒绝（ID 对应原始记录）。这只是作者侧语法反馈，不计入 §5.5 正式有效对照数量；当前环境没有 Rust 引擎。此探测工具尚未经过独立审查。

### 公共参考事务效果自测（作者侧）

可单独运行宿主效果检查：

```sh
g++ -std=c++17 -Wall -Wextra -Werror reference/transaction_smoke.cc \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/fjord-tx-smoke
/tmp/fjord-tx-smoke
```

该测试加载合成 URI 规则，调用公开连接、URI、请求头和请求体阶段；规则写入并读取 `TX:fjord` 后，断言公开宿主干预为 disruptive 且状态码为 418。这只是针对本机未修改 3.0.17 API 的有限作者自测，不代表与 Rust 引擎兼容。当前 `cargo llvm-cov --locked --all-targets` 的 Rust 行覆盖率为 89.63%（区域覆盖率 88.50%），共 13 项测试；未覆盖部分包括无效 CLI 参数及部分格式/错误路径。
