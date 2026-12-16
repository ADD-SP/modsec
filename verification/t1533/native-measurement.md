# T-1533 / #805 native runtime measurement (participating design)

## Scope and versions
2026-12-16, local synthetic ordinary fruit labels only. No repository edits, Rust
execution, independent review, vulnerability testing, network transactions,
instrumentation, policy or intervention. This is native-side evidence for the
author's paired Rust controls, not a completed independent compatibility decision.

Inspected PR head: 456126e4a11aea85c7a970fcfdf6673a655599b3.
Unmodified public ModSecurity v3.0.17, /usr/local; pkg-config and whoAmI agree.
Source release archive SHA-256:
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
Relevant source/header files match the archive byte-for-byte (source-integrity.txt).
The installed library hash, runtime dependencies, compiler and OS are in
environment.txt; existing native build configuration is native-build-config.log.
No native engine rebuild or source patches were performed.

## Reproduce
In the provided reference image, extract this bundle anywhere writable, then:
    cd native805
    ./reproduce.sh

Equivalent main commands:
    g++ -std=c++17 -Wall -Wextra client.cpp $(pkg-config --cflags --libs modsecurity) -o native-client
    ./native-client fixtures/*.conf >native.raw 2>native.stderr
    python3 summarize.py

Input is each exact physical fixtures/*.conf path, loaded through loadFromUri,
not command-line inline text. RulesSet is fresh for each file and reused for
three distinct public Transaction instances:
GET /fruit (positive), POST /fruit (miss), GET /fruit (fresh).
processURI arguments are URI, METHOD, VERSION ("/fruit", method, "1.1").
Connection and Host header values are local synthetic constants, not sockets.
Observe immediately after processRequestHeaders: public tx.m_rulesMessages,
m_rule.m_ruleId, m_message, m_data, m_tags. No callback or source instrumentation.
Client quotes control bytes reversibly as backslash-n/backslash-r; no trimming.
native.stderr retains original native log output including nondeterministic IDs.

For paired Rust controls, read the SAME fixtures/*.conf as bytes, preserving
LF/CRLF/no final newline, and use each complete file as load input. Use GET,
POST, GET independent transactions with URI /fruit and Host fruit.invalid.
Compare load acceptance first; only accepted native files have transaction
observations. Do not infer acceptance or runtime semantics from scanner source.
native.observations.json is decoded measured output indexed by exact path.
initial.native.* is a smaller exploratory run with std::quoted literal control
bytes; authoritative final output is native.raw/native.stderr.

## Results
96 physical files (32 small logical configurations x 3 endings):
66 accepted, 30 rejected, 198 actual transactions. All processConnection,
processURI and processRequestHeaders returns were 1 in accepted cases.
All POST misses had zero records. Fresh GET metadata exactly equaled positive GET.
All observed m_data values were empty.

- Baseline empty: id 42380 has empty message/tags.
- Baseline declared: id 42380 has msg apple, tag plum.
- Following control id 42381: msg banana, tag pear; preserved when file accepts.
- Quoted msg:cherry and tag:date on separate lines: accepted all endings,
  including following declaration. Empty original -> cherry/[date].
  Explicit original -> apple/[plum,date]. Explicit message stays authoritative.
- Single terminal bare msg:cherry: accepted all endings. Empty original retained
  EXACT cherry + terminal file line ending. No final newline -> cherry.
  Explicit original still retains apple and plum.
- Single terminal bare tag:cherry: accepted all endings; appends EXACT cherry +
  terminal line ending (or cherry at EOF). Existing plum precedes the update.
- Single bare msg or tag followed by ordinary SecRule: rejected all endings.
  Bare msg+tag plus following SecRule, and bare updates before declaration:
  likewise rejected. These are normal metadata statements, not security cases.
- Repeated bare msg-only or tag-only terminal declarations: accepts but the first
  value contains the literal next update declaration and line breaks. It is NOT
  two clean metadata updates. See bare-repeated-{msg,tag}-*.conf.
- Quoted repeated msg updates select cherry; duplicate tag:date appears twice.
  Quoted absent-target updates are no-ops. Quoted updates before declaration work.
- Terminal bare absent-target msg/tag updates accept and leave apple/[plum].
- Missing operand at EOF or followed by declaration: rejects all endings.

Concrete native observations:
single-msg-empty-bare-terminal-lf.conf -> msg "cherry\n", tags []
single-tag-declared-bare-terminal-crlf.conf -> msg "apple", tags ["plum","cherry\r\n"]
single-msg-empty-bare-followed-lf.conf -> LOAD -1
quoted-declared-lf.conf -> 42380 apple/[plum,date], 42381 banana/[pear]

## Design consequence / remaining paired gap
The inspected Rust bare metadata KAT assumes clean line-delimited operands,
including acceptance before another declaration. Native measurements do NOT
support that assumption. No claim that this PR is behavior-compatible is justified
by load acceptance of a terminal bare label alone. The author must pair the exact
files and decide the measured scope; this participant has not run Rust or altered
the implementation. This finding is ordinary parser/metadata compatibility only,
not an advisory or security finding.

Source reading after observation: seclang-scanner.ll ACTION_MSG/ACTION_TAG enter
EXPECTING_ACTION_PREDICATE; unquoted predicate uses the comma/double-quote text
pattern whose negated class does not exclude line endings. Relevant excerpts,
actions/msg.cc and actions/tag.cc, and parser update-action reduction are saved
in source-excerpts.txt. Source reading explains, but does not replace, raw output.

## Separate checks
- Native C++ build: command above, reference v3.0.17, passed; build.stderr empty.
- Native measurement run: passed, 96 load observations / 198 transactions.
- Output consistency check: python3 summarize.py, passed; summary-check.stdout.
- Rust build/tests/Clippy/format: NOT RUN (outside assigned native-only work).
- Independent verification / current-head review / merge decision: NOT PERFORMED.
- No dependencies added to the project. No production FFI or unsafe changes.

## Sources, license, published advisory check
Source: reference release /opt/modsecurity-v3.0.17.tar.gz and
https://github.com/owasp-modsecurity/ModSecurity/tree/v3.0.17
License: Apache-2.0; original LICENSE.modsecurity preserved.
Read-only published advisory metadata:
https://api.github.com/repos/owasp-modsecurity/ModSecurity/security-advisories
Response preserved in public-advisories.json, retrieval status in advisory-status.txt.
This is only a published-record check, not an audit, reproduction or applicability
proof. No advisory tests were attempted. Native library remains scratch-only.
No Cargo dependency/version change; registry-age checks and optional audit/deny
runs are inapplicable to this native-only evidence artifact.

## 中文记录（同范围）
本记录为 T-1533 / #805 参与设计者的原版运行实测，不是独立审查或 Rust
对照通过结论。检查的 PR 提交为 456126e4a11aea85c7a970fcfdf6673a655599b3。
原版公共 ModSecurity v3.0.17，无源码补丁、无插桩。环境、源码哈希、构建参数、
物理规则文件、可执行 C++ 客户端、原始输出和可重跑脚本均保留在本包。
在参考镜像解压后运行 native805/reproduce.sh 即可复现。

96 个物理文件（32 个简单配置分别采用 LF、CRLF、无末尾换行），66 个接受、
30 个拒绝；接受配置共执行 198 个事务。依次执行三个独立事务 GET、POST、
GET；URI 为 /fruit。全部阶段返回值为 1，POST 均无消息，新 GET 与首个 GET
消息及标签一致。直接观察公开 tx.m_rulesMessages 和规则 ID、消息、数据、
标签。没有网络事务、干预动作、策略、漏洞测试或项目源码修改。

双引号包裹的更新均正常接受，后续规则保留；原有 msg 优先，tag 追加。
终止文件的裸 msg/tag 更新虽然接受，但值包含原文件 LF 或 CRLF；无末尾换行
时才是纯水果标签。已有 msg 仍优先。裸更新后跟普通 SecRule 时，三种结尾均拒绝。
连续裸更新可能将后一条普通更新文本包含进首个元数据值，不能当成两个纯标签。
双引号重复更新、缺失目标、前置更新对照符合记录；缺少操作数均拒绝。
所有原始输入及结果以 native.raw 和 native.observations.json 为准，不裁剪换行。

因此当前 Rust 测试中的“裸标签按行独立且后续规则仍可接受”假设没有原版实测支持。
Rust 作者须读取同一份物理文件逐项对照；本任务未运行 Rust，不声称已完成配对或
证明兼容。未覆盖其他动作、宏、阶段、真实流量、审计文件或全部语法。
源码和许可证已核对；公开 advisory 元数据只读归档，未测试其内容。
构建、实测、结果一致性检查分别通过；Rust 构建/测试/Clippy/格式及独立审查未执行。
