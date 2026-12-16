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

92 条历史附录是早期报告保留的字面路径集合，来源版本为 `6c21f40807a142bd8d0899fb9b682f1e4c16e15f`。重要来源限制：早期报告没有保存生成“92”所用的精确筛选器及排除命令，因此无法诚实地按排除算法重新计算该历史残余。不得将其说成上方广义筛选器的输出。要精确复现附录，以文档中的字面清单为规范集合，按字节排序，并在固定版本核对每条路径均出现在 `git ls-files` 中；广义筛选器是另一份清点。在打印基线 `9ff2af01407f76338987a72ee2164aadb55d1713`，广义筛选器为 622 条，早期为 556 条（增加 66）。历史残余 92 因此不可与任一广义筛选器总数直接比较；缺少历史排除条件，无法测得残余集合间的数值差异。附录之外的其他筛选路径和非源码受跟踪路径仍不因此排除覆盖率范围。

92 条字面路径按以下机械规则逐路径标注（按序匹配；例外须明确列出）：`verification/**/src/*.rs` 及 `verification/probes/paired-media/*-rust-baseline.rs` 或 `prior_response_body_limit.rs` 为 Rust 工具/探针/库实现（8）；`.cpp`/`.cc` 为原生适配器、探针或运行器（31）；`.sh` 为测试/复现启动脚本（8）；`.py` 为 Python 适配器、报告/清点/回放工具以及夹具生成/观测检查工具（45）。Rust 路径恰为 `enrollment-readback/src` 两项、paired-media 的基线/探针 Rust 文件、configured-separator-pair、ordinary-labels、rust-replay 的 `src/main.rs` 及 `unit-replay/src/main.rs`；均不在 Rust `tests/` 目录中。它们是源码实现，不是测试数据。Python 的 `make-fixtures.py` 是夹具生成代码，不是生成结果；生成的夹具、测试输入和捕获结果均为数据。92 条中无生成结果。进一步按目录/文件名确定用途：`crs_offline/**`、`modsecurity-regression/**`、`reference-regression/**`、`unit-inventory/**`、`unit-replay/**` 标为验证适配/回放/报告工具；`probes/**`、`paired-json-fruit/**`、根目录 `native_query_phase.cpp` 及其他 `native*/`、`bare-*`、`force-*`、`method-units/**` 标为原生探针/适配器；`enrollment-readback/src/**`、`ordinary-labels/src/**`、`rust-replay/src/**`、`configured-separator-pair/src/**` 标为 Rust 对照/探针实现。上述目录中的 `check*.py`/`check-observations.py` 是观测检查器，`make-fixtures.py` 是夹具生成器，`run*.py`、`run.sh`、`reproduce.sh`、`native_runner.cpp` 是运行/启动适配器。此规则仅用路径目录和文件名，为每条字面路径确定用途，不检查测试输入。以上用途标签不表示生产运行时代码或 LLVM 成员资格。工作区清单（四个 Rust crate；`configured-separator-pair` 独立）仅确立构建归属。

确定性刷新方法：在固定源码 SHA 将字面附录导出为换行路径文件，按字节排序/去重，并断言每项均出现于 `git ls-files`；然后重建上方广义筛选器并用 `comm -3` 比较集合（两者有意是不同清单，并非历史 92 的生成公式）。另行枚举完整受跟踪树 `git ls-files`，检查 Cargo 清单及路径/源码声明，不执行脚本或读取测试场景，并给每条路径一个主类别：运行时、维护中的验证实现、测试/示例/构建源码、生成结果（记录生成器及输入）、第三方或数据/证据/归档。分别记录重叠语义范围及 LLVM 导出是否出现。新增/改名用 `git diff --name-status <prior-sha> <sha>` 识别，并按同一规则分类；来源未明须保留为显式残余，绝不排除。固定基线广义筛选器为 622 条；由于还有筛选器未涵盖的扩展名，该数不是当前完整源码全集。英文版列出完整字面路径清单。

未来报告须固定 SHA、精确 `cargo llvm-cov` 命令/配置及导出格式、路径规范化、插桩/语言限制和台账版本，并报告分类残余。源码或工作区变化时刷新成员和锚点。项目总量按路径和行去重，不得排除低覆盖代码；成员资格和 LLVM 可执行行分母须分开报告。
