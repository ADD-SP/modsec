# Candidate-side CRS observer

This directory is a one-sided, local observation adapter. It is not a comparator, readiness certificate, or formal verification tool. It consumes the merged v1 JSONL cases as data and writes one raw observation per scenario; it does not inspect or evaluate expected assertions.

The host supplies one trusted fixed SecLang file with an explicit command-line argument. Before processing cases, the host must ensure that this file represents the rules configured by the case context. The adapter rejects a case-level rule override rather than silently changing the configured rules. Rules are not obtained from case records, includes, or dynamically selected paths. Intended smoke rules are developer-authored and inert: simple string predicates, `setvar`, and phase ordering only.

The first implementation slice will validate the transport envelope and rule binding before transaction execution. Unsupported or ambiguous fields fail closed. Later slices must use only public engine APIs, preserve ordered duplicate headers, reset engine state between scenarios while preserving transaction state within a scenario, take interventions before recording logs, and record stage identity, phase, response-status availability, server/audit events, and other public observations. Any unsupported engine observation must be represented explicitly as unsupported, never as a fabricated empty result.

No corpus payloads or external targets are involved in this local smoke path. This partial adapter does not model FTW execution semantics and is not ready for formal verification.

## 中文

本目录是单侧本地观测适配器，不是比较器、就绪证明或正式验证工具。它将合并后的 v1 JSONL 用例作为数据读取，每个场景输出一条原始观测；不检查或评估预期断言。

宿主通过显式命令行参数提供一份可信、固定的 SecLang 规则文件。处理用例前，宿主必须确保该文件对应场景上下文配置的规则。适配器拒绝用例级规则覆盖，不会静默更换配置规则。规则不从用例记录、include 或动态路径取得。预期 smoke 规则仅由开发者编写且无害：简单字符串条件、`setvar` 和阶段顺序。

首个实现切片先验证传输 envelope 与规则绑定，再执行事务。遇到不支持或有歧义的字段时必须 fail closed。后续切片只能使用引擎公开 API；保留重复 header 顺序；场景内事务状态延续、场景间状态重置；记录日志前先取出干预；捕获 stage 身份、阶段、响应状态可用性、server/audit 事件及其他公开观测。引擎不支持的观测必须明确标记 unsupported，不能伪造为空结果。

此本地 smoke 路径不涉及语料 payload 或外部目标，不模拟 FTW 执行语义，当前部分适配器不适用于正式验证。

## Implemented slice and limits

The executable validates the envelope and every transaction field against v1 types, preserving header pair order in parsed JSON, and rejects any rules string not byte-for-byte equal to the trusted file. It emits a deliberately pending result for accepted inputs: no engine load or transaction behavior is claimed yet. Rejected inputs are marked unsupported with a reason. Build with `cargo build --manifest-path verification/crs/candidate-observer/Cargo.toml --locked`; run as `crs-candidate-observer TRUSTED_RULE_FILE < cases.jsonl`. A trusted file is mandatory. No default path is used.

## 已实现切片与限制

可执行程序按 v1 类型验证 envelope 和每个 transaction 字段；解析后的 header pair 保留原顺序，并拒绝与可信规则文件不逐字节相同的 rules 字符串。对通过验证的输入，当前输出明确标记 pending；尚不声称已加载引擎或执行事务。拒绝的输入标记 unsupported 并附原因。使用 `cargo build --manifest-path verification/crs/candidate-observer/Cargo.toml --locked` 构建；运行方式为 `crs-candidate-observer TRUSTED_RULE_FILE < cases.jsonl`。必须显式提供可信规则文件，不使用默认路径。
