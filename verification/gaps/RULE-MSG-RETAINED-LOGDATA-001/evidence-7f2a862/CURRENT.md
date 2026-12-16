# Additional participating-designer measurement at corrected head

The historical README and Chinese report describe exactly 8369e7f, not the corrected fix. This supplement measures **7f2a8629ef6f39d35b029b8905914f0137b96acd**. On 2026-12-16 all original native/BEFORE/8369 measurements were rebuilt/rerun successfully using reproduce.sh; the corrected source was separately archived and built with a third fresh Cargo target. No product/source edits (other than the public measurement example in scratch), GitHub writes or instrumentation. Author-support only, NOT independent verification.

Native build: exit 0. BEFORE build: exit 0. Intermediate 8369 build: exit 0. Current build: exit 0. Original normalize.py: exit 0. current.py assertions: exit 0. Full build outputs and raw execution outputs preserved individually. No test-suite/Clippy/fmt/coverage execution claimed. environment-current.txt records the additional actual environment and library/archive hashes. Current build command/source preparation and execution are in reproduce-current.sh and current.py; the original full run command is reproduce.sh. Extract at /tmp/t1645-measure, run `bash reproduce.sh`, then `bash reproduce-current.sh` with REPO pointing at the repository holding the three fixed commits. Both scripts require absent scratch checkouts/targets; do not reuse existing targets.

All four clients read identical physical `/tmp/t1645-measure/fixtures/*.conf` files. Exact original is `fixtures/00-exact.conf`. Run corrected single example with `/tmp/t1645-target-current/debug/examples/t1645_measure /tmp/t1645-measure/fixtures/00-exact.conf`; native pair is `/tmp/t1645-measure/native /tmp/t1645-measure/fixtures/00-exact.conf`. Both read the source hex verbatim; native runtime/library remain public unchanged v3.0.17. Every fixture loads once then executes PATCH/GET/fresh PATCH with the public APIs and retained messages/TX observed, no sockets or interventions.

Actual corrected result: original 975930 PATCH **Continue, retained longan / self=**, agreeing with native; GET empty, fresh PATCH identical. All **17 ordinary known-macro fixtures** agree in phase success, event order/ID/message/data and TX present/absent/content for all three transactions. Includes literal/absent/template message, prior message, logdata literal and request-method/rev controls, and assignment/assignment-only/nolog controls. `normalized-current.json` includes all four measured sides; raw current stdout/stderr/exit are distinct. Nondeterministic native warning timestamp/ID remain raw; retained fields hex-decode only; absent Rust event fields normalize to empty, not absent TX values.

The two strict unknown controls remain DIFFERENT, deliberately not hidden or called compatible: REQUEST_BASENMAE is native load rejection versus Rust match-time typed InvalidMacro; RULE:unknown is native retained empty versus Rust match-time typed InvalidMacro. This is the same pre-existing control behavior, outside the retained known RULE:msg fix. Current preserves typed errors, not a global empty fallback.

§5.5: supplement existing RULE-MSG-RETAINED-LOGDATA-001 rather than opening a duplicate. At intermediate 8369 the bug remained; at corrected 7f2a862 the 17-fixture participant scope converges. This is **not** grounds to close the Gap without independent confirmation and author's permanent regressions. No claim about unknown controls, chain/response/logging sinks, full #845 assignments, #821 plural values or T1637 primary event scope. Existing source/advisory/license limits in README still apply; no dependency changes or admission claim.

## 中文等价摘要

原 README 的 AFTER 严格为中间提交 8369，并非最新修复。本补充实测 7f2a8629ef6f39d35b029b8905914f0137b96acd；2026-12-16 原版 native、父版本和中间版本均重新构建、重跑成功，新版本使用第三个全新 Cargo target。四端构建分别成功，两个规范化断言脚本分别成功；没有声称执行测试套件、Clippy、fmt 或覆盖率。本材料为参与设计者给作者的证据，不是独立复验，没有产品修改、GH 写入、插桩、网络或干预测试。

复现：在干净环境解压到 /tmp/t1645-measure，REPO 指向含三个固定 Git 对象的仓库，依次执行 bash reproduce.sh、bash reproduce-current.sh。实际源、命令、依赖锁、环境和每端原始输出保留。原例是 fixtures/00-exact.conf；全部客户端读取同一物理输入文件、相同字节，依次运行 PATCH、GET、全新 PATCH。

新版本原例实际 Continue，保留 longan / self=，与原版一致；GET 无事件，fresh PATCH 相同。17 个已知宏普通夹具的阶段成功、事件顺序/ID/消息/数据及 TX 的有无和内容均与原版一致，包括字面/无消息/模板、先前事件、赋值与无日志赋值控件。另两个未知宏控件仍存在既有差异：REQUEST_BASENMAE 原版加载拒绝而 Rust 匹配时报强类型错误；RULE:unknown 原版保留空值而 Rust 报强类型错误。不能称其兼容，也不能用全局空值兜底消除强类型错误。

§5.5 沿用 RULE-MSG-RETAINED-LOGDATA-001 不重复开项。中间版本仍失败，新版本在本次参与者测量范围收敛，但缺少独立确认与作者永久回归前不可据此关闭。只覆盖普通 phase1 pass/log，不代表链、后续阶段、日志落盘或其它任务整体已验证。依赖/许可/公告检查范围与限制仍见原报告。
