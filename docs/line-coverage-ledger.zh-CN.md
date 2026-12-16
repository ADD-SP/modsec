# 行覆盖率源码台账（已调查检出版本）

这是用于解释集成 `cargo llvm-cov` **未排除行导出**的首版声明式归属图。它不是覆盖率结果，不声明行数、阈值或完整核算，也不代表验收。调查检出版本：`b213f6c2c7289e83306fc48d6fa5bc30638f6861`。源码成员或工作区改变时须刷新本台账。

## 成员资格与归属

成员资格表示受跟踪、维护且可能属于范围的项目自有源码；它不同于 LLVM 可执行行分母。LLVM 可能不包含未插桩语言及没有可执行行的声明。不得静默排除未覆盖代码。范围间允许重叠；按有依据的锚点报告各范围行数，项目总量按源码路径和行号去重。

| 范围 | 受跟踪源码成员 / 锚点 |
|---|---|
| 核心规则引擎 | `crates/modsec/src/{compile,evaluate,statement,action_list,target_list,variables,collections,state,fields,sources,defaults,validation}.rs`；这些文件中的引擎执行与编译声明。 |
| Lexer / Parser | `crates/modsec/src/lexer.rs`（词法器声明）；解析实现在 `statement.rs` 和 `compile.rs`（解析/编译入口）。 |
| 操作符 / 转换 / 动作 | `crates/modsec/src/operators.rs`（操作符分派/类型）、`transformations.rs`（转换分派/类型）、`action_list.rs` 与 `statement.rs` 中的动作声明。与核心范围重叠。 |
| FFI | `crates/modsec/src/regex.rs`、`xml.rs`、`multipart.rs`、`request_body.rs`、`request_body_buffer.rs`、`cookies.rs`、`phrase.rs`，以及 `crates/modsec/build.rs` 和 `crates/modsec/vendor/libinjection/src/**`（C 实现）。相关范围为 FFI 声明/调用和 C wrapper 声明；详细报告须对混合文件使用源码行范围，不得整文件归类。 |
| 验证工具 | 受跟踪的 `verification/**/*.rs`、`*.cpp`、`*.py`、Rust 清单/构建脚本，包括工作区成员和非成员；含 `verification/unit-replay`、`reference-regression`、`ordinary-labels`、`enrollment-readback` 及独立探针。 |
| 项目其他代码 | 以上路径以外受跟踪的 Rust 示例、集成/单元/文档测试、构建脚本和 C wrapper；须直接从 Git 枚举，不可由 Cargo 工作区成员推定。 |
| 第三方 / 归档证据 | `crates/modsec/vendor/**` 为第三方代码，须单独标识，不得静默删除。`verification/**` 证据、复制的上游测试及归档文件不自动视为维护中的可执行项目代码；须按路径和用途明确分类。 |

这些路径是起始归属声明，并非互斥分区。对混合文件须依据已调查源码中的函数或行范围锚点归类，职责交叉时可重叠。仅凭 LLVM 行导出无法判断维护/归档状态、归属、非插桩语言覆盖、生成源码来源、函数语义，或未执行行是否可达；这些需要源码审查和明确证据。本次纯文档变更未运行覆盖率导出或构建，此处没有测量结果。

## 可重复静态清点

在固定检出版本执行（刷新时记录新 SHA）：

```sh
git rev-parse HEAD
git ls-files '*.rs' '*.c' '*.h' '*.cpp' '*.cc' '*.py' '*.sh' 'Cargo.toml' 'build.rs' '*/build.rs'
git ls-files | grep -E '(^|/)(vendor|third_party|evidence|probes|gaps)(/|$)'
rg -n '^(pub )?(async )?(unsafe )?(fn|struct|enum|trait|impl|mod) ' crates/modsec/src verification --glob '*.rs'
```

将输出与本台账对比，核对 `Cargo.toml` 工作区成员，并检查受跟踪的 C/C++/Python、示例、测试和构建脚本。每个未匹配路径须注明分类及理由，或标为**未分类**；不得因导出中缺失就排除。生成代码须另行记录来源和处理方式。未来集成覆盖率报告应固定提交、精确命令/配置、导出格式、路径规范化、语言限制及本台账版本；解释结果前须根据变更源码刷新成员与锚点。

## 已执行的核验

在调查检出版本，`git ls-files '*.rs' '*.cpp' '*.py'` 显示 Rust 分布在 `crates/modsec` 及多个 verification 子树，并有受跟踪 C++ 探针。`git ls-files` 还显示 vendored `crates/modsec/vendor/libinjection` C 源。工作区成员不等于所有受跟踪 Rust 源。上述命令是可重复清点流程；已检查其输出所涵盖的类别。本映射并非穷尽式符号/行范围核对；任何未来实测清单仍须报告未分类路径。
