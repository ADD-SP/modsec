# T-1189 native-only author evidence

Context: PR #653, assigned receipt 938db5bca1c43d7beeaadacd3730c290b5bd0f78. No repository edits or Rust execution. Participating-designer evidence, NOT independent verification.

## Reproduce

Extract under /tmp to recreate /tmp/t1189-native, then run bash run.sh and python3 check.py in that directory. Requires supplied reference image, /usr/local v3.0.17, g++.
generate.py and fixtures/ retain exact LF-terminated input bytes.
Example: ./probe text "$PWD/fixtures/mixed.conf"
Substitute labeled or file for text.
text calls RulesSet::load(bytes); labeled calls load(bytes,"fruit-label.conf"); file calls local-only loadFromUri(path).
Ordered: ./probe ordered "$PWD/fixtures/ordered-A.conf" "$PWD/fixtures/ordered-B.conf"
This calls load(A,"fruit-A.conf") followed by load(B,"fruit-B.conf") on one RulesSet.
No remote URI, sockets, commands in rules, instrumentation or security cases.

C++ source and executable, generator, exact fixtures, commands, stdout/stderr, compiler output and environment are retained.
run.sh separately builds with C++17 -Wall -Wextra -Werror; build succeeded.
Public Transaction::m_rulesMessages is observed through m_rule.m_ruleId, getPhase(), m_message, m_data.
processURI receives URI /fruit, method POST or GET, version 1.1.
Each successful ruleset is reused for separate fresh POST then GET transactions.
Header and empty body phases run with recorded returns. Body snapshots are cumulative retained messages, not duplicate new events.

## Measured outcomes

18 successful full-config loads: six fixtures times text/file/labeled.
lower=id,phase; mixed=iD,pHaSe; upper=ID,PHASE; id-only=iD,phase; phase-only=id,pHaSe; mixed-phase1=iD,pHaSe with phase 1.
All return load=2 and empty error.
Phase 2: no retained messages after headers. After body:
POST retains 93101 Apple-ID-PHASE/Pear-iD-pHaSe followed by 93102 Plum-ID-PHASE/Peach-iD-pHaSe.
Fresh GET retains only 93102 Plum-ID-PHASE/Peach-iD-pHaSe.
Case is preserved in literal msg/logdata payloads. Phase 1 equivalent is already retained after headers, unchanged after body.
All processURI/header/body returns are 1.
IDENTIFIER, IDENTITY and PHASEX separately in SecRule and SecAction reject in all three loaders (18 runs, load=-1).
Raw reasons retained; no transaction executes rejected sets.
Ordered labeled phase-1 pair: each load returns 1. POST retains 93111 then 93112; fresh GET only 93112. Payloads unchanged.
check.py asserts raw outcomes; raw/check.stdout records success. No measured cross-loader semantic difference.

## Provenance and boundaries

Official archive SHA256 matches f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
483 distributed src/headers source files compared byte-for-byte against official archive: none different/missing (source-integrity.txt). No source edits or instrumentation.
pkg-config and runtime whoAmI both identify 3.0.17; installed library hashes, ldd, compiler/environment, configure flags in environment.txt.
Source is supplied official archive, upstream LICENSE Apache-2.0 retained.
Published advisory check limited to shipped upstream CHANGES (3.0.17 lists eight fixed GHSAs) and SECURITY.md, copied here; not an exhaustive current advisory-database check.
No new Rust or production dependencies. Optional cargo audit/deny not run.
Optional-component build flags in environment.txt; upstream test suites not run in this narrow task.
No native custom-registry equivalent asserted. No setvar fixture measured.
No claim about unknown names beyond controls, duplicate actions, quoted numerics, other families/phases, enforcement or complete compatibility.
Author must compare identical archived inputs on Rust and preserve regressions/docs. Evidence does not certify Rust or authorize merge.

## 中文摘要

本包仅为参与设计者的原版 v3.0.17 本地测量，不是独立 Rust 验证。
在 /tmp 解压，进入 /tmp/t1189-native 执行 bash run.sh 和 python3 check.py。
三种公开加载接口对相同完整夹具均接受大小写变体，保留规则标识、阶段、顺序和果实名原始大小写。
POST 保留条件规则和无条件 SecAction；全新 GET 仅保留 SecAction，无上一事务的条件规则消息。
阶段 2 在请求头后无消息、请求体后出现；阶段 1 在请求头后即出现。
IDENTIFIER、IDENTITY、PHASEX 在两种语句和三种接口均被拒绝。有序带标签双源保持顺序。
包含可执行 C++、源码、精确夹具、命令、环境和原始结果。未改仓库、未运行 Rust、未进行网络或安全测试。
公告检查仅限发行包上游变更日志，不是完整当前公告检索。不代表完整兼容性或安全性证明。
