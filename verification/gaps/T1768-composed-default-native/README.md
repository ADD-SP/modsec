# T-1768 participating native measurement — source-only dossier

## English
This is author-side design evidence, **not independent verification**, Rust evidence,
a compatibility claim, or Gap closure. No repository edits or production linking.
Only ordinary synthetic offline fruit labels, pass/log rules, the unchanged installed
public v3.0.17 C++ API, and original public RuleMessage observations were used.
No intervention API, network I/O, instrumentation, real traffic, or security tests.

### Reproduce
Unpack this directory anywhere in the specified reference image, then run:
```sh
cd native-fruit-dossier
./reproduce.sh
```
The executable is built **outside this directory**, at /tmp/native-fruit-client;
no binary is in this archive. Compile command is exactly:
`g++ -std=c++17 -O0 -g client.cpp -o /tmp/native-fruit-client $(pkg-config --cflags --libs modsecurity)`.
The Python standard library is the only script dependency.
For one case, the exact input paths/config and transaction method sequence are in
manifest.json and run.py. For example:
```sh
/tmp/native-fruit-client fixtures/lower-upper-split/00.conf fixtures/lower-upper-split/01.conf fixtures/lower-upper-split/02.conf -- Apple Pear Apple
```
Client uses RulesSet::load(text, input_path) once per listed file, preserving load
boundaries, and stops on a rejected load. It calls processConnection locally,
then processURI("/fruit", method, "1.1"), then processRequestHeaders.
It registers the public RuleMessageLogProperty callback and separately reads
tx.m_rulesMessages. Both report m_rule.m_ruleId, m_message, and m_data.
REQUEST_METHOD comparisons use @streq; each distinct competing result has a
different rule ID/message. logdata is %{MATCHED_VAR}, making transformed data
directly visible. All configuration is in fixtures/; no inherited configuration.

### Measured expected and actual
13 accepted cases and 6 rejection controls; 39 transactions.
Every successful transaction returns connection=1, uri=1, headers=1.
Positive, negative, repeated positive sequences yield matching messages, no
messages, then identical matching messages. Host and retained observations agree
in order, ID, message, and data, not merely in admission.
* lower→upper: Apple gives APPLE (1102/1202/1302 at early/middle/late).
* upper→lower: Apple gives apple (1101/1201/1301).
* single hexEncode: fig gives 666967 (1101/1201/1301).
* double hexEncode: fig gives 363636393637 (1102/1202/1302), not 666967.
* All these split-load effects apply to rules loaded before, between, and after
  the defaults; prologue-only default loads have the same observed effect.
* One SecDefaultAction containing both transformations agrees with corresponding
  split-load order/multiplicity controls.
* Joined two same-phase SecDefaultAction declarations reject, unlike successive
  public loads. The client does not execute a rejected ruleset.
* Rule-local t:none yields raw Apple/fig (1400); local t:none,t:lowercase yields
  apple (1401), despite inherited uppercase.
* Default-level t:none rejects, both alone after hexEncode and before uppercase.
* A later default with no transformations does NOT remove earlier hexEncode.
* trim→lowercase on method " Apple " yields apple at early/middle/late;
  raw reset rules targeting Apple do not match the spaced method.
* An ordinary unknown transformation label rejects.

expected.json and verify.py preserve explicit expected ID/message/data and rejection
categories. raw/ contains untouched stdout/stderr; normalized.json parses/reindents
exact JSON records without deleting or normalizing semantic data. summary.txt
is a compact presentation. No nondeterministic transaction IDs are emitted.
environment.txt contains only allowlisted compiler/OS/component versions,
build settings and library paths. Source archive SHA-256 matches Appendix A;
487 upstream source/header/parser files match byte-for-byte, and installed
library bytes match the reference build library (source-integrity.txt).
No compiled or generated repository files were modified.

### Source, license and advisory check
Public release archive /opt/modsecurity-v3.0.17.tar.gz and installed public
/usr/local v3.0.17 are the benchmark. Apache-2.0 license and upstream SECURITY.md
are copied unchanged. Only the already-local upstream CHANGES release excerpt
was checked for published advisory references: it records fixed
CVE-2026-52761, CVE-2026-52747, CVE-2026-42268, CVE-2026-30923 and CVE-2025-27110.
No advisory reproductions or external access were attempted. This is not an
exhaustive or current advisory database check; no new dependencies or production
native library are proposed. Cargo audit/deny are not required and were not run.

### Limitations and handoff
This artifact measures native only; the active Rust author must preserve actual
before/after Rust results for these shared inputs, permanent regressions, §5.5
and bilingual docs. It supplies no Rust build, tests, Clippy, fmt, independent
review or merge evidence. It does not exercise transactions after load rejection,
other phases, inheritance contexts, chains, audit/response logging, operators
beyond @streq, transformation names beyond those explicitly listed, persistent
state or concurrency. No conclusions about those scopes.
There are no project source changes and no §6.4 project-authored unsafe object
changes here. The implementation author must assess affected objects at each
published candidate head. No unrelated inherited regression was run or altered.

## 中文
这是作者侧的参与设计实测材料，**不是独立复验**、Rust 实测、兼容性声明或
Gap 关闭结论。没有修改仓库或生产链接。仅使用离线合成水果标签、pass/log、
未修改的公开 v3.0.17 C++ API 和原有 RuleMessage；未使用干预 API、网络、
插桩、真实流量或安全测试。

解压后进入 native-fruit-dossier，执行 ./reproduce.sh。完整编译命令、单例
命令如上，二进制只生成在 /tmp/native-fruit-client，不在压缩包内。
manifest.json 记录每例精确输入路径和事务顺序；fixtures/ 包含全部配置。
每个文件分别调用 RulesSet::load(text,input_path)，保留加载边界，遇错停止。
事务依次调用本地 processConnection、processURI("/fruit",method,"1.1")、
processRequestHeaders。回调和 tx.m_rulesMessages 分别保存公开规则 ID、
message 和 data；logdata 使用 %{MATCHED_VAR}，不同结果对应不同规则标签。

13 个接受用例、6 个拒绝对照、39 个事务。成功事务三个返回值均为 1。
正例、负例、重复正例依次有消息、无消息、相同消息；宿主与保留消息的
顺序、ID、message、data 全部一致。
lower→upper 得到 APPLE，upper→lower 得到 apple；单次 hexEncode 将 fig
变为 666967，双次变为 363636393637。分次加载的效果同时作用于早、中、晚
规则，序言中的默认声明亦如此。单个默认声明包含两个转换的有效对照结果相同。
合并为同一加载中的两个同阶段默认声明则拒绝。规则局部 t:none 得到原值；
t:none,t:lowercase 得到 apple。默认动作中的 t:none 则拒绝。后续无转换
的默认声明不会删除原有 hexEncode。trim→lowercase 将带空格的 Apple
变为 apple；局部重置规则比较不带空格的 Apple 因此不匹配。未知转换拒绝。

expected.json 与 verify.py 保存明确预期；raw/ 保留原始输出；
normalized.json 仅解析并排版 JSON，不删除语义数据；summary.txt 为摘要。
不输出随机事务标识。environment.txt 仅收集允许的编译器、系统、组件版本、
构建设置和库路径。发布压缩包哈希与任务书一致；487 个上游源码/头文件/
解析文件逐字节相同，已安装库与参考构建库字节相同。没有改动参考源码。

保留未修改的 Apache-2.0 许可证、SECURITY.md 和本地 CHANGES 节选。
仅检查其中公开记录的已修复公告编号（见英文段）；未复现公告、未外连。
此项不是完整或实时公告数据库检查，不引入依赖或生产原生库。
未运行且不要求 Cargo audit/deny。

本材料仅测原版。Rust 作者仍需记录相同输入的真实修改前后结果，加入永久
回归、§5.5 记录与双语文档。本材料不提供 Rust 构建、测试、Clippy、格式、
独立审查或合并证据。不覆盖加载拒绝后的事务、其他阶段/继承上下文/链/
审计响应日志、其他操作符或转换、持久状态及并发。不作范围外结论。
这里没有项目源码改动或 §6.4 unsafe 对象改动；作者仍须逐个发布版本核对
受影响对象。没有运行或修改无关的继承回归。
