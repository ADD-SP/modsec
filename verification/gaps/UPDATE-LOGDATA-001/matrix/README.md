# T-1528 additional native declaration/readback measurement

## English

Participating designer measurement only, 2026-12-16. No engine implementation, independent review, Rust execution, or Rust compatibility claim. Repository checkout used only to copy published fixtures: 279541d8d9bca2d1508898b9a53c716635bfd724. All new files and execution were in /tmp/t1528-measure, with no repository edits. Public unchanged locally installed ModSecurity v3.0.17. Only offline synthetic fruit-labelled simple pass/log rules; no interventions, chains, traffic, instrumentation, or security tests.

### Reproduction and retained evidence

From this directory (or an extracted copy), run:

```sh
cd /tmp/t1528-measure
./reproduce.sh
# A single discriminating case, no generator required:
./probe "$PWD/fixtures/omitted-split-first-last.conf"
# Verbatim checked-in original counterexample:
./probe "$PWD/fixtures/omitted.conf"
# Verbatim checked-in explicit declaration control:
./probe "$PWD/fixtures/rules.conf"
```

`probe.cpp` is complete executable source. `probe` is retained executable. `fixtures/` contains ALL exact loaded files; `generate.py` documents construction of new cases but is not needed to reproduce. `raw/` retains unfiltered stdout and stderr, including native fallback log messages. `run-status.txt`, `check.stdout`, `check.stderr` retain exit statuses and assertions. No output normalization; stderr includes transaction-specific timestamps/IDs and paths. `environment.txt` records compiler, linked library, package version, source and library checksums. Client uses loadFromUri, processConnection, processURI("/fruit", method, "1.1"), Host header, processRequestHeaders and public retained tx.m_rulesMessages fields m_rule.m_ruleId, m_message, m_data. Each fixture loads once; GET, POST, PUT, GET are fresh independent transactions sharing only immutable rules.

### Result: event overlay is NOT declaration/readback

All 25 files load successfully; all transaction phase returns are 1. 100 transaction outcomes checked. Matrix files load 9 rules, absent-target loads 8, copied originals load 2.

Original `omitted.conf`: target 42390 event m_data=second=GET; later reader 42391 for TX captured=second=GET does NOT fire. This absence alone was insufficient evidence. New `omitted-split-first-last.conf` distinguishes the alternatives positively: target m_data=last=GET; later rule 42402 (&TX:captured @eq 1) logs value=[] AND 42403 (TX:captured @rx ^$) logs empty. Missing, first, last, declared readers do not fire. Therefore the assignment from RULE:logdata yields present-empty TX, not updated event data. This does NOT assert a present-empty RULE collection member: missing RULE macro expansion can also yield empty; it establishes the exact public assignment/readback behavior.

For omitted declaration, event update is last-wins in textual update order regardless of declaration placement:

| Updates | event m_data (GET) | captured TX |
|---|---|---|
| none | empty | present-empty |
| pre first | first=GET | present-empty |
| post last | last=GET | present-empty |
| pre first,last | last=GET | present-empty |
| pre last,first | first=GET | present-empty |
| post first,last | last=GET | present-empty |
| post last,first | first=GET | present-empty |
| pre first/post last | last=GET | present-empty |
| pre last/post first | first=GET | present-empty |

Each of those 9 cases is also measured with explicit declaration logdata:'declared=%{REQUEST_METHOD}': m_data AND captured TX are declared=GET (POST yields declared=POST), unaffected by update order. Positive first/last declaration controls fire the first/last readers respectively, proving those alternatives are distinguishable and executable. Declared reader 42406 fires for declaration controls. All readers use their own distinct declared logdata labels and retain public rule IDs.

POST target also matches, proving runtime macro evaluation produces first=POST / last=POST rather than frozen GET. PUT target misses: later missing reader 42401 (&TX:captured @eq 0) fires; present/empty/value readers do not. Final fresh GET restores the first GET outcome. Adjacent 42407 always emits adjacent=<method>, and 42408 always reads that declaration back; updates do not bleed into it. Missing update ID 42999 loads and leaves target event empty and captured TX present-empty. Complete absence of target declaration and deliberately unmatched target both produce missing captured TX, with adjacent controls intact.

### Sources, license, advisories, limits

Reference tarball SHA-256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50; /opt/modsecurity-3.0.17, pkg-config 3.0.17, runtime "ModSecurity v3.0.17 (Linux)", /usr/local/lib/libmodsecurity.so.3. Apache-2.0 LICENSE and upstream SECURITY.md copied. Known published advisories were checked non-invasively via bundled upstream CHANGES release notes; retained first 60 lines in upstream-release-advisory-excerpt.txt include release advisory IDs. This is not an exhaustive current advisory search or dependency admission/safety assessment, and none were reproduced. No dependencies introduced or changed, cargo audit/deny not run. No production linkage proposed. Source readback src/variables/rule.h explains declaration projection but conclusions above are from public runtime measurements only.

No malformed syntax/error-path measurement, other phases, chains, message/severity precedence, Rust before/after run, or broad parity inference. Author must preserve native/Rust shared files in permanent regressions and record Rust results independently. Build, native execution, and raw-outcome assertions passed separately; no Rust tests, Clippy, or formatting claimed.

## 中文

本报告仅为参与设计者于 2026-12-16 进行的原生测量，不是独立审查，也未运行 Rust 或宣称兼容。仓库仅用于复制现有两个夹具，版本见英文；所有新文件和执行均在 /tmp/t1528-measure，未修改仓库。基准为未修改的本地 ModSecurity v3.0.17，仅离线合成果实标签、简单 pass/log 规则；无干预、链、流量、插桩或安全测试。

解压至 /tmp 后执行上方命令即可复现。保留完整 C++ 源码、可执行文件、全部精确配置、生成脚本、未过滤 stdout/stderr、退出状态、断言脚本及环境版本/校验和。每个配置只加载一次，GET、POST、PUT、GET 使用独立新事务；公共 API 调用和字段见英文。stderr 原样保留时间戳和事务标识，未规范化。

25 个文件均加载成功，所有阶段返回 1，共核对 100 个事务。原始 omitted.conf 中事件 m_data 为 second=GET，但读取 TX=second=GET 的后续规则不匹配，单靠这个不匹配不足以推断声明语义。新增最小区分配置 omitted-split-first-last.conf 同时证明：事件值为 last=GET，而 RULE:logdata 赋值后的 TX:captured 确实存在且为空；存在计数读者和空串读者均命中，缺失/first/last/declared 读者不命中。这里不声称 RULE 集合成员本身存在且为空，因为不存在的宏也可能展开为空；测得的是公开赋值及后续读取行为。

上表九种省略声明配置证明：更新无论在声明前、后或跨声明，事件均按文本最后一次更新生效；但 TX 读取始终存在且为空。九种显式声明配置中，事件及 TX 均为 declared=GET/POST，不受更新顺序影响。额外 first/last 显式声明阳性对照分别触发对应读者，证明它们可区分而非永远不匹配。所有读者都有不同的声明标签和可观测规则 ID。

POST 同样匹配，宏按运行输入展开；PUT 不匹配，缺失计数读者命中，存在/空串读者不命中；最后新 GET 恢复首个 GET 结果。相邻规则及其声明读取始终正确。更新不存在 ID 可加载，对普通目标无影响；无目标声明和目标不匹配均留下缺失 TX，同时相邻对照不受影响。

来源、SHA-256、Apache-2.0 许可证和本地上游 CHANGES 已发布公告检查见英文及留存文件。未进行公告复现或穷尽的当前公告搜索；未新增依赖，未运行可选 cargo audit/deny，不提出生产链接。未测非法语法/错误路径、其他阶段、链、msg/severity 优先级；未运行 Rust 前后对照。作者仍需将共享文件作为永久回归并独立记录 Rust 结果。原生编译、执行和结果断言分别通过；不宣称 Rust 测试、Clippy 或格式检查通过。
