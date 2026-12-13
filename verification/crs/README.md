# CRS regression adapter (English)

This is an incomplete conversion prototype, not a usable suite runner. It reads installed FTW YAML using serde_yaml, emits one v1 transport line per test, and keeps the source YAML plus assertion fields in a separate `MANIFEST` stream on stderr. The transport `rules` field is currently empty; consequently generated lines MUST NOT be executed or counted as tests. No verdict or compatibility comparison is performed.

The upstream regression README requires DetectionOnly and the `SecAction` id 900005 overrides listed there (including UTF-8 validation and argument/file limits). A valid implementation must resolve the official rule/config include graph into one complete rules input, and translate response/request stage semantics and all output assertions without lossy conversion. Source test YAML is retained as-is. Input values not mapped to the v1 transport and assertions not represented must remain explicitly pending.

No FTW, Docker, network traffic, or external target is used. The intended fixtures are synthetic in-memory transactions only. The suite currently contains 335 `.yaml` files under `tests/regression/tests`; accounting must compare per-file declared `tests` entries to emitted case lines and report malformed/unmapped files rather than skip them.

## 中文

这是未完成的转换原型，不是可用的套件运行器。它用 serde_yaml 读取已安装的 FTW YAML，每个测试输出一行 v1 transport，并将原始 YAML 和断言字段保留到 stderr 的独立 `MANIFEST` 流。当前 transport 的 `rules` 字段为空，因此绝不可执行生成行或将其计入测试。它不执行或比较任何判定。

上游回归 README 要求 DetectionOnly 模式及其中列出的 `SecAction` id 900005 覆盖项（含 UTF-8 验证和参数/文件限制）。有效实现必须将官方规则/配置 include 图解析为一个完整规则输入，并无损转换请求/响应阶段语义和所有输出断言。原始测试 YAML 必须原样保留。未映射的输入值和未表达的断言必须明确保持待处理。

不使用 FTW、Docker、网络流量或外部目标。预期夹具仅为合成内存事务。当前 `tests/regression/tests` 下有 335 个 `.yaml` 文件；用例核算必须将各文件声明的 `tests` 数量与输出 case 行数对账，并报告格式错误/未映射文件，不得跳过。

## 工程 checks / Engineering checks

`cargo check` was run locally, but warned about an unused argument. Dependency publication-age audit, cargo-audit/deny, Clippy, nightly fmt, llvm-cov, semantic fixture tests, and complete case accounting have not been performed. Do not treat this prototype as review-ready.
