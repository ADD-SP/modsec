# CRS regression adapter / CRS 回归适配器

This offline tool preserves each FTW YAML source and its parsed assertions in `MANIFEST` JSONL records on stderr; stdout from `convert TEST_DIR CRS_DIR` is exclusively v1 transport cases, one compact JSON value per declared test. `check` consumes JSONL objects `{ "expected": <manifest case>, "observed": <one-side raw result> }` and independently checks requested log IDs plus status/interception when supplied. Missing observations yield `pending`; `check` never compares implementations. The original source YAML is retained unmodified in the manifest. Files with no `tests` list produce a pending manifest record rather than silently disappearing.

The converter uses recursively found `.yaml` and `.yml` files. At this installed tree, conversion completed with 5,328 scenario lines and 5,329 manifest records (the extra record is a YAML document without a test list). This verifies enumeration/accounting output, not faithful support or execution of every assertion. Source fields are projected into synthetic transaction fixtures; the FTW schema's header maps cannot preserve duplicate header keys or source ordering. Response-stage behavior, FTW payload/file references, several output assertion forms, and config/include assumptions are not fully representable and must remain pending. Do not count pending as passed. The checker currently supports `expect_ids`/`no_expect_ids`; raw log output must expose each event's `id` or `rule_id`. Other FTW log filters are not established as equivalent.

Rules embed the regression README's DetectionOnly `SecAction`, then absolute CRS setup/rules `Include` directives. Host must provide `/opt/owasp-crs-4.31.0`, implement compatible include/glob resolution, parse that configuration, and keep execution in-process with isolated memory-only fixtures. No FTW, Docker, network, external targets, or unsafe execution is used. The converter does not independently verify production engine include semantics.

Run with `cargo run -- convert /opt/owasp-crs-4.31.0/tests/regression/tests /opt/owasp-crs-4.31.0 >cases.jsonl 2>manifest.jsonl`; do not mix stderr into the case stream. Run `cargo test` and `cargo clippy --all-targets -- -D warnings` from this directory. This is a partial adapter; it is not ready for formal §5.2 verification.

## 中文

此离线工具在 stderr 的 `MANIFEST` JSONL 中保留每个 FTW YAML 原文及解析断言；`convert TEST_DIR CRS_DIR` 的 stdout 仅输出 v1 传输用例，每个声明测试一行紧凑 JSON。`check` 接收 `{ "expected": <manifest case>, "observed": <单侧原始结果> }` JSONL，并独立检查请求的日志 ID，以及提供时的状态码/拦截结果。缺少观测时返回 `pending`；`check` 不比较实现。YAML 原文未经修改地保存在 manifest。缺少 `tests` 列表的文档产生 pending manifest 记录，不会静默丢弃。

转换器递归读取 `.yaml` 和 `.yml`。本机安装树转换完成后有 5,328 条场景行及 5,329 条 manifest 记录（多出一条是无测试列表的 YAML 文档）。这只证明枚举/输出核算，不代表所有断言均被忠实支持或已执行。源字段会映射为合成事务；FTW header map 无法保留重复键和源顺序。响应阶段、FTW payload/文件引用、部分输出断言形式以及配置/include 假设尚未完整表达，必须保持 pending，不能计为通过。当前 checker 支持 `expect_ids`/`no_expect_ids`，要求原始日志事件提供 `id` 或 `rule_id`；其他 FTW 日志过滤条件尚未证明语义等价。

规则文本包含回归 README 的 DetectionOnly `SecAction`，随后为 CRS setup/rules 绝对路径 Include。宿主须提供 `/opt/owasp-crs-4.31.0`，支持兼容的 include/glob 解析及配置解析，并在隔离的内存合成 fixture 中进程内执行。不得使用 FTW、Docker、网络、外部目标或不安全执行。转换器不独立验证生产引擎的 include 语义。

运行命令：`cargo run -- convert /opt/owasp-crs-4.31.0/tests/regression/tests /opt/owasp-crs-4.31.0 >cases.jsonl 2>manifest.jsonl`；不要将 stderr 混入 case 流。此适配器仍不完整，不能用于正式 §5.2 验证。
