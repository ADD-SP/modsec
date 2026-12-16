# Named decimal argument count native measurements / 原生实测

Participating design evidence only, not independent Rust verification. No Rust code was modified or run. All inputs are synthetic fruit-labelled offline transactions; no network requests, disruptive actions, detectors, instrumentation, or source modifications.

本材料仅为参与设计的原生实测，不是独立 Rust 复验。未修改或运行 Rust。全部输入为本地合成果名事务；无网络请求、阻断动作、检测器、插桩或原生源码修改。

## Reproduction / 复现

Use the configured unchanged local public ModSecurity v3.0.17 installation under /usr/local, source /opt/modsecurity-3.0.17, archive /opt/modsecurity-v3.0.17.tar.gz. Exact archive digest, compiler, platform, pkg-config version/flags, original configure invocation, and reference license are in environment.txt. No complete process environment was collected. No Rust dependency additions/upgrades occurred. Native reference is measurement-only, never a production dependency. No network advisory lookup was performed under the offline constraint; this bundle makes no advisory-clean claim.

使用 /usr/local 下已配置的原版 v3.0.17，其源码、压缩包、摘要、编译器、平台、pkg-config 参数、配置命令和许可证见 environment.txt。未采集完整环境，无 Rust 依赖变更。原生库仅用于实测，不作为生产依赖。离线限制下未联网查询公告，不声称无已知公告。

Extract this directory in a scratch container; run:
在临时容器解包并执行：

    cd count-rounds
    ./run.sh
    python3 check.py

run.sh compiles native.cpp and loads the actual physical rules.conf and inputs.tsv, not regenerated equivalents. generate.py is retained provenance, not required for reproduction. No skipped loads or execution failures are hidden. All public host return values are recorded. rules.conf loads 297 rules (99 initialization, 99 measurements, 99 downstream readback rules); each minimal config loads 3 rules. The C++ executable is excluded; compile from retained source. Only required dynamic-link lookup is the installation's normal pkg-config/linker setup. No environment overrides were supplied.

run.sh 编译保留的 C++ 源程序，直接加载物理规则及输入文件，不使用重新生成的替代品。generate.py 仅保留生成来源。记录全部公开宿主返回值；主配置加载 297 条规则，每个最小配置加载 3 条。可执行文件不入包，按命令重新编译；未设置环境覆盖变量。

Host order: connection -> URI(uri, method, version) -> ordinary URL-encoded content type -> request headers -> append body -> request body -> response headers -> response body -> logging. Headers are only transport framing, not rule targets. The ruleset is reused across zero, single, duplicate, fresh-zero transactions; each transaction is new. Full cumulative public m_rulesMessages and TX readbacks are snapshotted at request headers, request body and logging; snapshots are NOT additional executions. MESSAGE fields: ID, msg, data, public reference, public match description. TX keys are listed in keys.txt. No callback is installed: native default stderr logs are retained verbatim, including nondeterministic transaction IDs. ID/msg/data are not normalized.

宿主按连接、URI（URI/方法/版本）、普通表单类型、请求头阶段、追加请求体、请求体阶段、响应头、响应体、日志的顺序执行。头仅用于传输说明，并非规则目标。规则集跨四个新事务复用。每个快照是公开累计消息和 TX 状态，不代表再次执行。保留原始 stderr，含不确定事务 ID；未规范化 ID/msg/data。

## Results / 结果

For both named &ARGS_GET:apple in phase 1 and &ARGS_POST:apple in phase 2, actual counts 0, 1, 2:
对于第一阶段的 GET 命名计数及第二阶段的 POST 命名计数，实测 0/1/2：

| Mode / 模式 | Retained primary messages and TX +=1 effects / 主消息及累加次数 |
|---|---|
| multiMatch, base64Encode -> lowercase, streq original decimal / 原值 | 1 |
| same, streq intermediate MA== / MQ== / Mg== / 中间值 | 1 |
| same, streq final ma== / mq== / mg== / 最终值 | 1 |
| same, streq pear / 不命中 | 0 |
| multiMatch off, streq original or intermediate / 关闭后原值或中间值 | 0 |
| multiMatch off, streq final / 关闭后最终值 | 1 |
| base64Encode -> none -> lowercase, streq decimal / 重置 | 1 |
| none alone / 仅 none | 1 |
| lowercase -> lowercase (unchanged), streq decimal / 不改变输入 | 1 |
| hexEncode -> hexEncode, contains original decimal / 重复改变输入 | 3 |

The repeated case proves real repeated observable actions and messages: 1 -> 31 -> 3331 matches contains 1 three times. Minimal repeated ID 2002 appears three times; ID 2003 reports data 3; host TX apple is 3. Public retained reference offsets are o0,1 then o1,1t:hexEncode then o3,1t:hexEncode, consistent with those ordered candidates. Zero and duplicate counts give corresponding 0 -> 30 -> 3330 and 2 -> 32 -> 3332 observations. Unchanged lowercase rounds produce one effect, not three.

重复用例证明不是仅可达或一次命中：计数 1 经两次编码后为 31、3331，三次均命中并有三条消息、TX 累加为 3，下游规则报告 3。公开偏移依次为 0/1/3。0 和 2 同样成立。不改变输入的两次 lowercase 仅产生一次动作。

ARGS_POST phase 1 control is always zero before request-body processing, including single and duplicate bodies. Nonmatching count operands give zero effects. Fresh-zero reproduces initial zero. Fixed primary labels are msg apple/data pear; downstream msg plum/data current TX counter. Summary rows are derived from retained stdout with summarize.py, exhaustively checked by check.py; raw stdout/stderr remain authoritative.

POST 第一阶段对照始终为 0。非对应计数不命中；最后新事务复现初始零计数。主标签固定，下游报告计数。摘要从原始输出生成并检查，不替代原始证据。

## Boundaries and attempts / 边界及尝试

This only measures named plain ARGS_GET/ARGS_POST counts, ordinary streq/contains text comparisons and listed transforms. It does not broaden headers, mixed targets, other collections, detector families, extensions, or policy. It does not assess Rust FFI reachability or unsafe impact. Author must assess actual implementation separately. Typed Rust transform errors are outside this native-only role. No claim of exhaustive native compatibility or safety follows.

只覆盖列出的命名参数计数、普通文本比较和转换；不扩大其他集合、混合目标、检测器、扩展或策略。不评估 Rust FFI 可达性及 unsafe 影响，也不覆盖 Rust 强类型错误；由作者另行处理。不作完整兼容性或安全证明。

An initial fixture-generation attempt failed with a Python quoting SyntaxError before creating rules; the independently compiled client then correctly rejected the missing rules (LOAD -1, exit 3). The generator quoting was fixed; final run.sh returned 0, all three actual configs loaded, and check.py passed. The initial nonmeasurement failure has no behavioral weight. Final build stderr is empty; native stderr is nonempty default pass/log output, not suppressed errors. Full raw observations and commands are retained, without executables, build artifacts, secrets or complete environment.

首次生成因 Python 引号错误失败，随后宿主明确拒绝不存在的规则。修正生成脚本后，最终三个配置均成功加载且检查通过。初始失败不构成行为观测。编译 stderr 为空，原生 stderr 是保留的默认日志而非被抑制错误。
