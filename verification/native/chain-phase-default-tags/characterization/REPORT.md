# Participating designer characterization: CHAIN-PHASE-DEFAULT-TAGS-001

This is team design evidence for T-1922, NOT independent verification, review,
merge approval, Safety testing or an acceptance result.

## Subject and provenance

Actual unmodified task base /workspace HEAD:
`e2ffdc5000108ad951f5d5de7d3b9c5760877522`. `git status --short` was empty before
and after. Product source was exported via `git archive HEAD` into a disposable
/tmp checkout. Only a temporary consumer example was added to that export; no
repository edits, commits or GitHub writes. Included Cargo.lock is byte-identical
to the base lock. No dependency changes. Stable Rust 1.100.1, C++ 14.2.0.

Native is the installed, unchanged public pkg-config `modsecurity` 3.0.17
(`libmodsecurity` is not the installed pkg-config alias). Runtime whoAmI reports
ModSecurity v3.0.17 (Linux) in every output. Source archive hash matches Appendix
A; configure command and installed library/header hashes are in provenance.txt.
C++ links /usr/local via pkg-config and rpath. No native source changes,
instrumentation, private ABI or interventions. Local Apache-2.0 native license
header/source was read. No dependency/advisory admission certification is claimed.

## Source/command matrix and originals

Read `tools.read_discussion(pr:930)` through next_offset=null (16 entries),
locating public comment #7779846089. No independent archive access sought.
`public-chain-min.conf` preserves the exact four lines printed in that public
comment, including id 196804 and its original labels. The full early.conf and
late.conf from that report were NOT available as public source text and were
NOT retrieved or rerun. All other fixtures are newly constructed discriminating
benign variants; `two-default-late` and `three-multiple-late` are placement
controls, NOT the original archived early/late files. The counterexample's
original SHA results at 992217f4 / b15643de remain attributed to the public
report; this designer executed only the actual task base above.

Both real standalone clients read ONE shared absolute pathname per fixture:
C++ RulesSet.loadFromUri and Rust Engine.load_file. The native client is compiled
with c++ -std=c++17 and pkg-config --cflags --libs modsecurity plus rpath.
Rust is compiled as an ordinary temporary example of modsec with cargo build
--locked -p modsec --example probe1922 and RUSTFLAGS='-D warnings'. Both client
sources are retained. No producer adapter, official fixture/rule or corpus used.

`generate.py` records fixture construction; fixtures themselves are authoritative
shared bytes. `reproduce.sh REPOSITORY` exports the exact pinned SHA and builds
both clients, then runs each on those same fixture files. `check.py` validates
known observations including the discrepancy; it is NOT a parity pass/fail gate.

## Identical transaction conditions and observations

Each of 17 accepted configurations is loaded ONCE per client. Six independent
fresh transactions, in order:
0 PUT /quince; 1 PATCH /nectarine; 2 PUT /quince;
3 PATCH /quince; 4 PUT /quince; 5 PUT /nectarine.
Ordered headers Host:fruit.invalid and X-Fruit:KumQuat, except tx4 uses medlar.
No connection processing or explicit request body. Both process headers then
body, snapshotting fresh/headers/body. Native processURI(uri,method,"1.1"); Rust
Request::with_uri(method,uri).with_protocol(b"HTTP/1.1"). The method/URI spelling
and ordering are intentionally distinct. Standalone URI controls and chain
method controls substantiate actual argument delivery; no inference from return
integers alone. Three-member variants add an X-Fruit predicate, so tx4 checks
final-member miss after two matching members. Tx3 checks child/middle miss;
tx5 starter miss. Two-member tx4 still matches as intended. Incomplete-prefix
means runtime partial match, NOT malformed/dangling chain syntax.

102 fresh transactions and 306 public snapshots PER side. Native URI/headers/
body return 1 throughout; Rust headers/body return Ok(Continue). These are
separate API types, not a claim their encodings match. IDs, count, order,
phase timing and all expected matching/missing records agree. Tx2 repeats tx0
without accumulation. Phase-2 headers have no records, including partial chain
progress; phase-1 control produces records at headers, retained through body.

## Result and implementation guidance

The exact public four-line minimum reproduces at this base:
native [cranberry,cranberry,satsuma], Rust [cranberry,satsuma].
For two members with child plum: native [cranberry,plum,cranberry,satsuma],
Rust [cranberry,plum,satsuma]. For three members with middle plum and last fig:
native [cranberry,fig,cranberry,plum,cranberry,satsuma],
Rust [cranberry,fig,plum,satsuma]. Multiple/repeated defaults and local tags
retain all duplicates and order; the table below gives every measured sequence.

On completed chains, native appends one ordered default-tag segment before EACH
member's local-tag segment, in deepest-to-starter order. The base Rust already
projects local segments in that order but prepends defaults only once. Therefore
multiplying the final vector, deduplicating, or appending repeated defaults at
one end is incorrect. Preserve per-member segments through compilation/grouping
and retain their ordered multiplicity. Default placement before/after rules
produces identical record traces on each implementation. Ordinary non-chain
and no-default controls agree. Final miss produces NO partial chain record.

Native public RuleMessage.m_tags and its automatically emitted fallback ordinary
server log carry the same ordered duplicates; check.py asserts both. No custom
callback installed. Rust messages().tags, message_tag_bytes for every retained
occurrence, and rule_label(196804/196805).tags were checked. Rust descriptor tags
are stable before/after transactions and exhibit the same base missing inherited
duplicates as its records. These are additional public consumers that a fix must
consider; a native pre-transaction descriptor equivalence is NOT claimed. Other
consumers worth reviewing in implementation: observer contexts, finalized audit
H messages, remove/update-by-tag membership (multiplicity should not turn one
membership match into repeated updates). Those consumers were NOT executed here.

Raw META lines preserve native strings/severity and Rust Option forms without
normalization. Chain message/data/severity are mulberry/lychee/5; standalone
omitted data/severity appear native empty/0 versus Rust None/None. This existing
representation difference is NOT removed, treated as tag parity, or fixed here.
No nondeterministic native fallback unique IDs/timestamps were changed: raw stderr
is retained. check.py compares stable IDs/tags and does not compare whole log
strings, native phase integer to Rust absent phase field, or API type encodings.

## Checks tracked separately

- C++ client build: PASS, outputs/native-build.log (empty successful compiler log).
- Rust consumer warning-denied locked build: PASS, outputs/rust-build.log;
  after adding descriptor reads, final source rebuild PASS rust-build-final.log.
  Product base/configuration unchanged.
- Characterization assertions: PASS check.log; 17 paired accepted loads,
  13 fixtures show the documented base discrepancy, 4 tag controls agree.
- Reproduction script execution: see outputs/reproduce-check.log.
- Product regression suite, workspace tests, Clippy, formatting, coverage,
  dependency advisory audit: NOT RUN/NOT CLAIMED in this bounded characterization.
- Initial `pkg-config libmodsecurity` lookup failed (alias absent); corrected to
  installed `modsecurity`, verified version and runtime. No client execution
  failure, rejected fixture or failed assertion is omitted from the final run.

## Limits

Not independent, not fixed-revision verification, no universal semantic proof.
Only 1/2/3-member successful and partially matching ordinary phase-1/2 chains,
constant synthetic fruit tags and stated controls. No macro-bearing tags,
count rounds, skip/update rules, tag membership control execution, response or
logging stages, persistence, audit destination/sink, production traffic,
interventions, security/vulnerability work, official tests, malformed rules,
adversarial inputs, random campaign, unsafe or FFI lifecycle testing. No affected
project-authored unsafe/FFI object was changed by this source-only evidence work;
author must separately scope the actual implementation's direct/indirect impact.

## 中文摘要

这是 T-1922 同团队参与设计者的证据，不是独立复验或合并批准。
在未修改的任务基线 e2ffdc5000108ad951f5d5de7d3b9c5760877522，
两个真实公开 API 客户端读取同一份合成水果标签配置；17 组配置均成功加载。
原公开评论中的四行最小反例已复现：原版保留两个 cranberry，Rust 只保留一个。
两/三成员及重复标签显示：原版按最深成员到起始成员顺序，每成员依次保留
默认标签和该成员本地标签。失败或未完成的链没有部分链日志；无默认及单规则
对照一致。原 early/late 完整文件未取得，其历史结论仅引用公开评论。
保留源码、输入、原始输出、命令和限制；不作全兼容、独立验证或安全性声明。

## Exact measured tag table (successful tx0)

|Case|Native|Rust base|
|---|---|---|
|phase-one-three|['cranberry', 'fig', 'cranberry', 'plum', 'cranberry', 'satsuma']|['cranberry', 'fig', 'plum', 'satsuma']|
|public-chain-min|['cranberry', 'cranberry', 'satsuma']|['cranberry', 'satsuma']|
|standalone-default|['cranberry', 'satsuma']|['cranberry', 'satsuma']|
|standalone-repeat-default|['cranberry', 'cranberry', 'guava', 'satsuma', 'satsuma']|['cranberry', 'cranberry', 'guava', 'satsuma', 'satsuma']|
|three-all-local|['cranberry', 'fig', 'cranberry', 'plum', 'cranberry', 'satsuma']|['cranberry', 'fig', 'plum', 'satsuma']|
|three-default|['cranberry', 'cranberry', 'cranberry', 'satsuma']|['cranberry', 'satsuma']|
|three-last-only|['cranberry', 'fig', 'cranberry', 'cranberry']|['cranberry', 'fig']|
|three-middle-only|['cranberry', 'cranberry', 'plum', 'cranberry']|['cranberry', 'plum']|
|three-multiple-default|['cranberry', 'guava', 'fig', 'cranberry', 'guava', 'plum', 'cranberry', 'guava', 'satsuma']|['cranberry', 'guava', 'fig', 'plum', 'satsuma']|
|three-multiple-late|['cranberry', 'guava', 'fig', 'cranberry', 'guava', 'plum', 'cranberry', 'guava', 'satsuma']|['cranberry', 'guava', 'fig', 'plum', 'satsuma']|
|three-no-default|['fig', 'plum', 'satsuma']|['fig', 'plum', 'satsuma']|
|two-all-local|['cranberry', 'plum', 'cranberry', 'satsuma']|['cranberry', 'plum', 'satsuma']|
|two-child-only|['cranberry', 'plum', 'cranberry']|['cranberry', 'plum']|
|two-default-late|['cranberry', 'cranberry', 'satsuma']|['cranberry', 'satsuma']|
|two-default|['cranberry', 'cranberry', 'satsuma']|['cranberry', 'satsuma']|
|two-no-default|['plum', 'satsuma']|['plum', 'satsuma']|
|two-repeat-default|['cranberry', 'cranberry', 'guava', 'plum', 'plum', 'cranberry', 'cranberry', 'guava', 'satsuma', 'satsuma']|['cranberry', 'cranberry', 'guava', 'plum', 'plum', 'satsuma', 'satsuma']|
