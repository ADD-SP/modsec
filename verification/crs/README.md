# CRS regression adapter (English)

Incomplete §5.2 adapter, not a completed suite tool. `convert TEST_DIR CRS_DIR` reads FTW YAML, emits one v1 case per declared test on stdout, and writes `MANIFEST` records to stderr containing unchanged YAML and parsed expectations. Rules currently use absolute-path CRS setup/rule include directives and README's tuning action. Assertion checker deliberately returns `pending`; no comparison verdict is calculated.

Known gaps: include expansion and data-file resolution are host assumptions not verified here; response-stage mapping is absent; FTW log assertion semantics are not implemented; conversion errors abort rather than emit an accounting summary. The full raw YAML remains in each manifest record. Never treat pending as passed. No FTW, Docker, network traffic, or external target is used; intended fixtures are synthetic in-memory transactions. Installed suite has 335 YAML files (file count, not test count).

## 中文

这是尚未完成的 §5.2 适配器，并非完整套件工具。`convert TEST_DIR CRS_DIR` 读取 FTW YAML，每个声明测试向 stdout 输出一条 v1 case，并向 stderr 输出包含未改动 YAML 和解析预期的 `MANIFEST` 记录。规则使用 CRS setup/rules 绝对路径 Include 及 README 调优 action。断言检查明确返回 `pending`，不计算比较判定。

已知缺口：Include 展开和数据文件解析等宿主假设尚未验证；未映射响应阶段；尚未实现 FTW 日志断言语义；转换错误会中止而非生成核算报告。每条 manifest 保留完整原始 YAML。不得将 pending 视为通过。不使用 FTW、Docker、网络流量或外部目标；预期 fixture 为合成内存事务。已安装套件有 335 个 YAML 文件（仅文件数，不是测试数）。

## Checks

`cargo check` passes. Clippy, nightly fmt, llvm-cov, dependency publication-age audit, cargo audit/deny, semantic tests and complete per-test accounting are outstanding. Not ready for independent review.
