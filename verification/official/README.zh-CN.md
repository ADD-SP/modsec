# modsec

一个以 Rust 原生实现、目标兼容 ModSecurity v3.0.17 与 OWASP CRS 的规则引擎，仍在积极开发中。本仓库还包含 `verification/official` 下的**离线官方测试适配器**。适配器保留测试输入和断言元数据并收集观测结果；它本身不构成兼容性结论，也不表示官方测试集已全部通过。

英文文档：[README.md](README.md)。

## 入口

| 入口 | 用途 |
| --- | --- |
| `verification/official/src/main.rs`（`official-adapter`） | 导入单元/回归 JSON 为 JSONL，并将参考端/候选端观测写入断言台账。 |
| `src/candidate_unit.rs`（独立临时程序） | 直接调用候选引擎公开的操作符/转换 API；不链接到生产 workspace。 |
| `src/candidate_regression.rs`（临时程序） | 候选事务生命周期合成自测，不是官方语料运行器。 |
| `unit_reference.cpp` | 通过已安装的 ModSecurity 编译的持久参考端单元测试执行器。 |
| `src/header_reference.cpp` | 仅供合成自测使用的参考端事务/请求头探针。 |
| `scripts/run-reference-unit REPOSITORY_ROOT` | 编译参考执行器、导入并执行语言单元测试语料。 |
| `scripts/run-reference-header-selftest REPOSITORY_ROOT` | 编译并执行合成参考端接受/拒绝/错误检查。 |
| `scripts/run-candidate-unit ENGINE_WORKSPACE OFFICIAL_TEST_ROOT` | 在仓库外构建候选适配器并执行全部发现的操作符/转换记录。 |
| `scripts/run-candidate-regression-selftest ENGINE_WORKSPACE` | 仅执行候选端合成集成断言。 |

脚本可从任意当前目录调用，会根据自身路径定位仓库。也可单独执行导入器：`cargo run --locked --manifest-path verification/official/Cargo.toml -- --unit PATH...`、`--regression PATH...`，或将 JSONL 管道输入 `--ingest`。`--unit` 递归导入 JSON 文件。官方语言测试位于 `/opt/modsecurity-3.0.17/test/test-cases/secrules-language-tests/{operators,transformations}`；另一个独立目录 `/opt/modsecurity-3.0.17/test/test-cases/unit` 也存在。回归夹具位于 `test/test-cases/regression`。

## 复现与安全边界

参考端语言单元测试复现（会执行官方测试输入）：

```sh
verification/official/scripts/run-reference-unit "$PWD"
```

仅合成自测：

```sh
verification/official/scripts/run-reference-header-selftest "$PWD"
verification/official/scripts/run-candidate-regression-selftest /tmp/engine
```

候选端语言语料流程（读取测试语料，不会修改）：

```sh
verification/official/scripts/run-candidate-unit /tmp/engine /opt/modsecurity-3.0.17/test/test-cases
```

设置 `OUTPUT_DIRECTORY=/tmp/results` 可保留 JSONL 中间文件；默认临时文件会清理。候选程序在临时目录构建，独立锁文件为 `candidate-unit.Cargo.lock`。参考端 C++ 夹具的独立编译命令见 `docs/harness-inventory.md`；按需链接 `/usr/local` 安装的 ModSecurity，以及系统 PCRE2、YAJL、XML2、MaxMindDB、fuzzy 库。

不得将工具指向外部服务或发送流量。参考运行器只接受本地 JSONL/标准输入。不得修改上游测试输入或预期值。候选适配器不支持或依赖资源的操作，以及无法观测的断言字段，必须保持 `pending`；产生观测仅表示适配器返回了数据。导入不等于执行回归测试，也不意味着已完成参考端/候选端对照。合成夹具与官方用例严格区分。

## 限制与状态

适配器保留原始文件引用、有序 JSON 成员、按字节解码的单元输入、预期断言及来源信息。断言结果按端和断言分别记录，不折叠为单一用例通过/失败。仅内部断言、不支持、缺失或未观测事实须保持待定或明确分类。目前尚未具备完整回归执行、独立审查的差异结论、CRS 覆盖、随机语法测试或最终兼容性证据。源码清单、已知未支持观测、依赖证据和复现说明见 [`verification/official/docs/harness-inventory.md`](verification/official/docs/harness-inventory.md)。

适配器 Cargo 包为私有包（`publish = false`），已提交锁文件固定工具依赖。crate 发布时间核查和 audit/deny 结果的适用范围及日期见清单；这些结果不涵盖未来任意锁文件更新。

依赖修正：候选运行器锁文件现固定为符合资格的 `getrandom 0.4.3`；此前的 `0.4.4` 在引入时仅发布 163.81 小时，不符合 §6.3，不能视为豁免。范围和详情见清单。


候选回归自测覆盖真实引擎成功阶段、多事务关联及真实事务阶段失败。公开测试扩展在 RequestBody 阶段执行动作并返回普通错误，此前 RequestHeaders 阶段已产生日志；测试核对保留的服务器日志、精确阶段序列/数量、execution-error 状态、失败阶段错误以及后续阶段缺失。可运行 `verification/official/scripts/run-candidate-regression-selftest /tmp/engine` 复现；脚本会构建并测试隔离运行器，且检查合成 JSONL 集成夹具。此良性合成用例仅证明适配器行为，不是官方语料或兼容性证据。
