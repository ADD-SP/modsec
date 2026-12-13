# Offline ModSecurity reference adapter

## Scope (English)

This directory contains verification-only tools; it is excluded from the production Cargo workspace and is not a production dependency. `environment.py` records Python/platform runtime, the ModSecurity archive SHA-256, a deterministic digest of files present in the local source tree, `pkg-config`'s runtime version, the local rules-check probe, relevant environment variables, and optional component availability. It preserves raw command output and reports a mismatch rather than claiming that a version is verified. The expected source archive digest is the Appendix A value.

`batch_load.py` accepts JSON Lines on stdin (`{"id":"case","rules":"..."}`) and by default starts a fresh `modsec-rules-check` process in a fresh temporary directory for every case. Alternatively, `--worker PATH` connects to the persistent length-prefixed worker built from `persistent_load.cpp`; it creates and destroys a `RulesSet` per record, and a timed-out worker is killed and restarted before continuing. This is adapter-level isolation only: the persistent process may retain process-global library state, which this tool does not test or rule out. Prefer the fresh-process mode when process isolation is required. Each case has a bounded timeout (`--timeout`, default 30 seconds). The process adapter preserves raw stdout/stderr; the persistent adapter preserves the reference parser return code and raw parser diagnostic. It accepts rule text only—not arbitrary paths, directives, URLs, targets, or caller-supplied command arguments. Supply only trusted local synthetic fixtures. It makes no network requests. No comparison or compatibility judgment is performed.

Run from the repository root:

```sh
python3 verification/reference/environment.py -o reference-environment.json
python3 verification/reference/batch_load.py < local-fixtures.jsonl > raw-results.jsonl
python3 verification/reference/batch_load.py --timeout 60 < local-fixtures.jsonl > raw-results.jsonl
# Build persistent_load.cpp against the local ModSecurity pkg-config flags, then:
python3 verification/reference/batch_load.py --worker ./persistent_load < local-fixtures.jsonl > raw-results.jsonl
python3 -m unittest discover -s verification/reference -p 'test_*.py' -v
```

Do not commit machine-specific environment reports unless the task requests a captured report. A failed reference test/probe is evidence to record, never a reason to silently omit a case.

## 范围（简体中文）

本目录仅包含验证工具；它已从生产 Cargo workspace 中排除，不是生产依赖。`environment.py` 记录 Python/平台运行环境、ModSecurity 源码归档 SHA-256、本地源码树文件的确定性摘要、`pkg-config` 报告的运行时版本、本地规则检查程序探测结果、相关环境变量及可选组件可用性。它保留命令原始输出，并报告摘要不匹配，不会据此宣称版本已经验证。预期归档摘要取自附录 A。

`batch_load.py` 从标准输入读取 JSON Lines（`{"id":"case","rules":"..."}`），默认每个用例均在独立临时目录启动全新的 `modsec-rules-check` 进程。也可用 `--worker PATH` 连接由 `persistent_load.cpp` 构建的持久化长度前缀工作进程；每条记录均创建并销毁一个 `RulesSet`，超时后工作进程会被终止并重启。这只是适配器层面的隔离：持久进程可能保留进程级全局库状态，本工具未验证或排除这一点。需要进程隔离时优先使用全新进程模式。每个用例均有超时上限（`--timeout`，默认 30 秒）。进程适配器保留原始 stdout/stderr；持久化适配器保留参考解析器返回码及原始诊断。它只接受规则文本，不接受任意路径、指令、URL、目标或调用方命令参数。仅可提供可信的本地合成夹具；工具不会发起网络请求。本工具不执行比较，也不作兼容性判断。

在仓库根目录运行：

```sh
python3 verification/reference/environment.py -o reference-environment.json
python3 verification/reference/batch_load.py < local-fixtures.jsonl > raw-results.jsonl
python3 -m unittest discover -s verification/reference -p 'test_*.py' -v
```

除非任务要求保存环境快照，否则不要提交包含机器特定信息的环境报告。参考实现测试或探测失败时应记录为证据，不能静默省略相关用例。

## Gaps / 局限

The executable's raw output is not a normalized semantic result. This adapter handles isolated rule loading only; it does not load CRS trees/configuration, construct transactions, compare implementations, validate instrumentation, or replace independent review and compatibility testing. The environment recorder reports local evidence and does not authenticate the binary, prove source/build correspondence, or establish that a source-tree digest equals the official release. No network target is contacted. / 可执行程序的原始输出不是规范化语义结果。本适配器仅隔离加载规则；不加载 CRS 目录/配置、不构造事务、不比较实现、不验证插桩，也不能替代独立审查和兼容性测试。环境记录器只报告本地证据，不认证二进制、不证明源码与构建产物对应，也不证明源码树摘要等于官方发布内容。不会联系网络目标。
