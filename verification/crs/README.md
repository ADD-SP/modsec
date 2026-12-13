# CRS regression adapter (English)

Incomplete §5.2 adapter, not a completed suite tool. `convert TEST_DIR CRS_DIR` reads FTW YAML, emits one v1 case per declared test on stdout, and writes `MANIFEST` records to stderr containing unchanged YAML and parsed expectations. Rules currently use absolute-path CRS setup/rule include directives and README's tuning action. Assertion checker deliberately returns `pending`; no comparison verdict is calculated.

Known gaps: include expansion and data-file resolution are host assumptions not verified here; response-stage mapping is absent; FTW log assertion semantics are not implemented; conversion errors abort rather than emit an accounting summary. The full raw YAML remains in each manifest record. Never treat pending as passed. No FTW, Docker, network traffic, or external target is used; intended fixtures are synthetic in-memory transactions.

### Installed inventory and host assumptions

At the assigned checkout, recursive enumeration found 335 `.yaml` files and 5,272 entries in their `tests` arrays (counts are inventory, not a claim that cases have been run or faithfully mapped). The regression README specifies DetectionOnly mode, the supplied `SecAction` configuration below, and CRS setup plus rule configuration. The converter emits a rules string with absolute-path `Include` statements and embeds that tuning action, but its include resolution depends on the consumer/engine host. It does not expand includes or resolve FTW `payload`/data-file references. YAML header maps are currently emitted in map iteration order, so original header order/duplicates are not representable. Response-phase tests cannot be represented correctly by the current request-only mapping. Those cases remain unsupported/pending, not passed. The checker does not yet evaluate FTW `expect_ids`, `no_expect_ids`, regex, or error assertions. Therefore this converter is a prototype and does not satisfy complete §5.2 coverage.

## 中文

这是尚未完成的 §5.2 适配器，并非完整套件工具。`convert TEST_DIR CRS_DIR` 读取 FTW YAML，每个声明测试向 stdout 输出一条 v1 case，并向 stderr 输出包含未改动 YAML 和解析预期的 `MANIFEST` 记录。规则使用 CRS setup/rules 绝对路径 Include 及 README 调优 action。断言检查明确返回 `pending`，不计算比较判定。

已知缺口：Include 展开和数据文件解析等宿主假设尚未验证；未映射响应阶段；尚未实现 FTW 日志断言语义；转换错误会中止而非生成核算报告。每条 manifest 保留完整原始 YAML。不得将 pending 视为通过。不使用 FTW、Docker、网络流量或外部目标；预期 fixture 为合成内存事务。在分配时的安装目录中递归统计到 335 个 YAML 文件及其 `tests` 数组中的 5,272 个条目（仅为清点，不代表已运行或正确映射）。README 指定 DetectionOnly、给定 `SecAction`、CRS setup 和规则配置。Include 依赖消费端解析绝对路径；尚未展开 Include，也未解析 FTW `payload`/数据文件。YAML header map 无法保留原始顺序/重复项；响应阶段当前无法正确表达。`expect_ids`、`no_expect_ids`、正则及错误断言尚未实现。以上不支持场景必须标为待处理，不能视为通过；当前工具不满足 §5.2 完整覆盖要求。

## Checks

`cargo check` passes. Clippy, nightly fmt, llvm-cov, dependency publication-age audit, cargo audit/deny, semantic tests and complete per-test accounting are outstanding. Not ready for independent review.
