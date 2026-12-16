# 未排除行覆盖率源码台账

本声明式台账用于解释集成 `cargo llvm-cov` 未排除行导出；它不是覆盖率结果，不报告行数、阈值、完整核算或验收结论。调查源码检出版本为 PR 源码 `6c21f40807a142bd8d0899fb9b682f1e4c16e15f`（之后仅文档变更不影响声明）。源码或工作区变化时须重新清点并刷新。英文版含可复制的命令及实际清点结果；打印基线 `9ff2af01407f76338987a72ee2164aadb55d1713` 是本次静态清点版本：`docs/line-coverage-ledger.md`；两版范围一致。

## 成员资格、范围与锚点

成员资格表示受跟踪、维护且可能属于报告范围的项目自有源码，不等于 LLVM 可执行行成员资格：无可执行行的声明可能不进入分母；未插桩文件或语言也可能不出现在导出中。不得据此推定排除。不同范围可重叠；项目总量按规范化源码路径及行号去重。

| 范围 | 路径及可审计符号 / 边界 |
|---|---|
| 核心规则引擎 | `crates/modsec/src/`：`compile.rs`（`compile` 及编译辅助函数）、`evaluate.rs`（`request_headers` 与求值辅助函数）、`statement.rs`（`parse_config`、指令/规则解析）、`action_list.rs`（`parse`）、`target_list.rs`、`variables.rs`、`collections.rs`、`state.rs`、`fields.rs`、`sources.rs`、`defaults.rs`、`validation.rs`；以及 `clock.rs`、`detector.rs`、`extension.rs`、`lib.rs`、`process_clock.rs`、`source_map.rs`。核心范围有意包含窄范围遗漏的模块。 |
| Lexer / Parser | `lexer.rs`：`Token`、`Lexeme`、`lex`；`statement.rs`：`parse_directive`、`parse_config`、`parse_component_signature`、`parse_target_update`、`parse_tag_target_update`、`parse_msg_target_update`、`parse_action_update`、`parse_action`、`parse`；`compile.rs`：`compile` 及解析至编译模型的函数。上述文件还混有其他职责，应仅按相关函数行范围归类，不可整文件归类。 |
| 操作符 / 转换 / 动作 | `operators.rs`：`IpMatch`、`IpNetwork`、`StringOperator`、`NumericOperator` 及其匹配/取反实现；`transformations.rs`：`PreparedTransformation`、`prepare_registered`、`apply_prepared`、`apply_prepared_sequence`、`Transformation`、`apply_transformations`、`apply_transformations_with_map` 及具体转换辅助函数；`action_list.rs`：`Entry`、`parse`；`statement.rs`：`parse_action`、动作声明；`evaluate.rs`：`apply_rule_transformations` 及动作执行辅助函数。职责相关时与核心、Lexer/Parser 重叠。 |
| FFI | Rust 封装：`regex.rs`（`Regex`、`Regex::new`/匹配方法）、`xml.rs`（`select`、XML 节点辅助函数）、`multipart.rs`（解析入口与辅助函数）、`request_body.rs`（请求体处理器分派）、`request_body_buffer.rs`（缓冲区 API）、`cookies.rs`（`Cookie*` 解析/迭代）、`phrase.rs`（短语查询）；`crates/modsec/build.rs`；C 封装/源码 `crates/modsec/vendor/libinjection/src/**`。混合文件须对外部声明、调用、转换及资源处理使用函数级行范围；路径本身不表示所有行均属 FFI。Vendor 单独列为第三方，不是项目自有 FFI 范围。 |
| 验证工具 | 维护中的工具实现：`verification/crs_offline/`、`reference-regression/`、`unit-replay/`、`unit-inventory/`、`enrollment-readback/`、`ordinary-labels/` 下受跟踪代码/清单，根目录 `verification/native_query_phase.cpp`，以及 `probes/`、`paired-json-fruit/` 和具名定向验证目录中的独立工具源码。包括 Rust、C/C++、Python 及构建/配置代码；须逐路径判断用途，不能按工作区成员推定。`crs_offline/test_*.py`、Rust 测试源码及工具测试属于测试而非工具实现；若报告包括测试，应单独统计其项目自有可执行代码。 |
| 其他项目自有可执行代码 | 上述范围之外的所有受跟踪 Rust 单元/集成/文档测试（包括 `crates/modsec/src/**/tests` 和 `crates/modsec/tests/**`）、Rust 示例、构建脚本及代码。直接用 Git 枚举，不可根据工作区成员推定；须将测试、示例、构建代码与维护中的运行时代码/工具分别标识。 |
| 第三方、归档与证据 | `crates/modsec/vendor/**` 是第三方代码，须单独标识，不得静默遗漏。`verification/evidence/**`、`verification/gaps/**`、`verification/**` 中归档 `.tar.gz`、`.raw`、`.log`、`.txt`、夹具、复制的上游测试及快照，不自动视为维护中的可执行项目代码；须按路径及文件用途分类。这些目录中的可执行脚本须明确标为证据还是维护工具。其他第三方或生成代码也须注明来源。 |

路径成员由下述 Git 清点流程明确，但本首版不是逐路径语义或逐行范围全部核验的声明。精确行号随检出版本变化：任何实测报告须在稳定符号锚点旁记录该 SHA 下的 `nl -ba` 行范围。LLVM 单独无法判断维护/归档状态、归属、生成代码来源、语言插桩覆盖、函数语义、可执行分母或未覆盖行的可达性；这些需源码审查和证据。仍缺少集成行导出、工具链/配置细节、逐行规范化归属图、生成来源及完整逐路径用途核对。本次未运行构建或覆盖率。

## 可重复静态清点及实际结果

在仓库根目录、台账固定版本（或刷新后的 SHA）执行英文版列出的命令及同一 `verification/` 筛选器。命令只清点静态文件和符号，不执行仓库脚本。

记录于 `6c21f40807a142bd8d0899fb9b682f1e4c16e15f`：筛选器输出 556 条路径（`crates/` 201、`verification/` 354、根目录 `Cargo.toml` 1），`verification/` 有 2,583 个受跟踪路径。在打印检出版本 `9ff2af01407f76338987a72ee2164aadb55d1713`，相同筛选器输出 622 条（`crates/` 206、`verification/` 415、根目录 1）；`verification/` 有 3,489 个受跟踪路径，vendor/证据/探针/缺口筛选器命中 307 条。这些是静态文件数，不是覆盖率数据。根工作区清单包含 `crates/modsec`、`verification/unit-replay`、`verification/reference-regression/rust-replay`、`verification/reference-regression/ordinary-labels` 和 `verification/enrollment-readback`；`configured-separator-pair` 有独立清单。工作区成员关系仅说明构建归属，不代表覆盖率语义归属。此前清点的 `crates/modsec/src` 有 28 个模块、517 条 Rust 声明检索结果；旧版 vendor/证据/探针/缺口筛选器命中 246 条，旧版 gap/evidence 文件分别为 1,742/412。这些历史数字不可与新检出混用。

92 条历史残余是早期清点版本中筛选器的精确输出，并非当前完整清单或当前未分类数。下方逐字列出的路径按用途分类，不从扩展名推断：它们均为维护中的验证实现/运行器，不是测试数据、归档或生成输出。执行/比较测试的脚本属于工具/适配器；输入夹具和结果快照属于数据。在这 92 条中未发现生成路径。打印基线 `9ff2af01407f76338987a72ee2164aadb55d1713` 上的新清点有 622 条，但不声称历史 92 条等于当前集合。其他筛选路径和非源码受跟踪路径未在此逐项列出。英文版列出完整路径。历史 92 条细分为 45 个 `.py`、30 个 `.cpp`、1 个 `.cc`、8 个 `.sh`、8 个 `.rs`。`.py` 为列出的 `crs_offline/`、`modsecurity-regression/`、`probes/paired-media/**/check-observations.py` 与 `make-fixtures.py`、`reference-regression/`、`t1523-unkeyed-names/native/check.py`、`unit-inventory/` 脚本；C/C++ 为列出的原生适配器/探针/运行器；shell 为列出的 `run.sh`/`reproduce.sh`；8 个 Rust 源码恰为列表中的两个 `enrollment-readback/src`、两个 `probes/paired-media`、三个 `reference-regression/**/src/main.rs` 及 `unit-replay/src/main.rs`。这些 `src/` 路径是可执行工具/探针或库源码，不是测试。未包含在历史 92 条中的 `unit-replay/tests/stage_stream.rs` 按 `tests/` 位置另归为测试源码。四个 Rust 工作区验证 crate 为 `unit-replay`、`reference-regression/rust-replay`、`reference-regression/ordinary-labels` 和 `enrollment-readback`；`configured-separator-pair` 为独立 crate。Cargo 清单只表示构建归属。清点所有其他受跟踪路径；生成文件记录生成器和源文件，无法确定则显式保留残余，绝不因覆盖率低而排除。不得执行脚本或读取测试场景。定义导出全集时，还须另枚举该筛选器未捕获但受跟踪的其他源码扩展。核实工作区成员，检查示例/测试/构建脚本，并以 `nl -ba` 补充函数/范围锚点；勿以执行仓库脚本作为清点捷径。

未来报告须固定 SHA、精确 `cargo llvm-cov` 命令/配置及导出格式、路径规范化、插桩/语言限制和台账版本，并报告分类残余。源码或工作区变化时刷新成员和锚点。项目总量按路径和行去重，不得排除低覆盖代码；成员资格和 LLVM 可执行行分母须分开报告。
