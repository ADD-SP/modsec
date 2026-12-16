# T-1782 participating design: unchanged native observations

Native only, not independent verification and not a Rust comparison/closure claim.
Repository starting checkout: 9e848a3471bb9dc10a2338c38105afebabf817c1.
`git merge-base --is-ancestor 9e848a3471bb9dc10a2338c38105afebabf817c1 HEAD` returned 0.
No repository edits, instrumentation, external transactions or production dependencies.

## Reproduce

Extract into `/tmp/t1782-native` in the reference image. Sources are `client.cpp`,
`generate.py`, `summarize.py`, `check.py`; no executable is archived.
Use the *existing physical* `configs/*.conf` files for both engines, without rewriting
rules for the Rust side. Example: `/tmp/t1782-native/configs/01-match-present.conf`.

```sh
cd /tmp/t1782-native
g++ -std=c++17 -Wall -Wextra client.cpp $(pkg-config --cflags --libs modsecurity) -o client
mkdir -p raw
for f in configs/*.conf; do ./client "$f" > "raw/$(basename "$f" .conf).txt"; done
python3 summarize.py
python3 check.py
```

`generate.py` regenerates the fixtures if needed. Client uses the installed unchanged
v3.0.17 public C++ API, processURI(uri, method, version), RuleMessage callback and
public retained `tx.m_rulesMessages`. Each fixture loads once and uses two fresh
transactions `/apple` then `/pear`, GET 1.1, Host fruit.invalid. No body bytes;
real connection/URI/request headers/request body/response headers/response body/logging
calls are made. Callback and retained snapshots include rule ID, phase, msg and data.
Only synthetic local pass/log fruit labels, no intervention actions. Readback is by
ordinary rules, not private collection access. IDs 9102/9103 distinguish present vs
missing TX.copy, 9104 matches empty, 9105 reads again in response-header phase.
9106/9107 distinguish present vs missing TX.fruit (including explicitly present empty).

## Results

480 physical fixtures, 450 accepted and 30 rejected; 900 completed transactions.
`check.txt` records 930 successful load/transaction checks. Every accepted stage
returned 1. Final retained messages exactly equaled callback records, including order.
Raw results in `raw/`, compact exact callback tables in `summary.tsv`.

Indices map to interpolation spelling:
00 RULE.logdata; 01 rule.logdata; 02 RuLe.logdata; 03 RULE.LOGDATA;
04 RULE.LogData; 05 RULE:logdata; 06 rule:logdata; 07 RuLe:logdata;
08 RULE:LOGDATA; 09 RULE:LogData; 10 RULE.unknown; 11 OTHER.logdata;
12 TX.fruit; 13 RULE.msg; 14 RULE.MSG; 15 rule.msg.
Each index has action (SecAction), match (/apple ordinary SecRule), miss (/banana
ordinary SecRule), five data variants, and two logdata/setvar action orders.

* All RULE namespace variants accepted, including RULE.unknown. OTHER.logdata
  rejects at load in all its variants; not mistaken for an accepted empty value.
* **SecAction:** all measured RULE member spellings write present-empty TX.copy,
  including canonical lower-member RULE.logdata with literal plum or present apple
  interpolation. Its own retained/callback data still contains plum/apple. Both orders
  agree. Do not infer SecAction assignment behavior from retained data.
* **Matching ordinary SecRule:** indices 00/01/02/05/06/07 copy plum for literal,
  apple for present TX.fruit, and empty for empty/missing TX.fruit or omitted logdata.
  Indices 03/04/08/09/10 instead copy present-empty even when own data is plum/apple.
  Thus namespace case acceptance is not member case equivalence.
* Fresh conditional misses leave TX.copy missing, not present-empty; `/pear` after
  `/apple` proves the previous transaction's write does not carry over. Explicit
  `miss` fixtures miss in both transactions.
* Phase-2 and phase-3 readback agree. Rule 9104 fires exactly for present-empty copy.
  Literal plum/present apple retained and callback data remain intact despite empty
  copy in SecAction or mixed/upper-case member cases.
* Controls: TX.fruit interpolation copies apple even from SecAction when initialized;
  RULE.msg/rule.msg copy peach in matching ordinary SecRule but empty in SecAction;
  RULE.MSG copies empty. Do not generalize member normalization.
* Original `setvar:'TX.fruit='` was rejected by native parser. Its original fixture
  and raw result are in `rejected-initial/`. Final empty variants explicitly create
  TX.fruit using `%{TX.absent}` and verify the resulting key is present-empty. No
  original failed input was silently relabeled as a successful empty-state test.

## Environment, source, licenses, advisories and limitations

`environment.txt` records allowlisted platform/compiler/pkg-config versions, linked
components, reference archive and installed-library hashes, and configure command.
Reference archive SHA256 is f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
Local reference source LICENSE is Apache-2.0; SECURITY.md points to upstream policy.
Public upstream advisory metadata was fetched with:
`curl -L --max-time 20 -sS -H 'Accept: application/vnd.github+json' https://api.github.com/repos/owasp-modsecurity/ModSecurity/security-advisories`
Only advisory IDs, URLs and affected/patched version metadata are retained in
`advisory-metadata.json`. Several published entries include v3.0.17; no reproduction,
vulnerability testing or security conclusion was attempted. This remains isolated
reference measurement, never a production libmodsecurity dependency. No Rust crate
was added or upgraded, so no registry-age change to assess. Neither optional audit
nor deny was run.

This finite matrix does not establish general parity, all member names, extensions,
default inheritance, chains, body-content handling or audit-log output. Client's
callbacks are raw semantic public fields, not text-log formatting. No project source
changes means this measurement itself changes no project-authored unsafe object;
author/reviewer must assess indirect §6.4 impact from actual engine changed paths.

## 中文摘要

本报告是参与设计阶段对未修改 v3.0.17 的原生实测，不是独立复验，也不是 Rust
兼容性或 Gap 关闭结论。480 个相同物理配置文件应直接提供给两端读取；450 个加载
成功、30 个 OTHER.logdata 配置拒绝，成功配置共执行900个新事务。所有阶段返回1，
最终保留消息与回调消息的顺序、规则 ID、阶段、msg、data 完全对应。

SecAction 中所测 RULE 成员插值均写入“存在但为空”的 TX.copy，即使本规则日志
数据为 plum/apple；普通匹配 SecRule 对小写成员 logdata 可复制 plum/apple，命名
空间大小写和冒号/点形式不影响该结果。大写/混合成员 LOGDATA、LogData 和 unknown
加载成功但复制空值，不能视作报错，也不能将所有成员名统一忽略大小写。两种动作
排列结果相同。TX.fruit 已存在、存在空值、缺失均有后续计数规则区分。条件不匹配
时 TX.copy 缺失；第二个新事务不继承第一个事务的写入。阶段2、3读取一致。

README 上述命令、client.cpp、configs、raw、summary.tsv 和 environment.txt 保存
复现所需材料，不包含二进制、秘密环境变量或插桩。最初被拒绝的空赋值写法单独
保存在 rejected-initial；有效空值配置通过缺失宏创建空值并验证键存在。上游许可证
为 Apache-2.0；仅查阅公开公告元数据，没有漏洞测试。无仓库改动、无新增依赖；
实际 Rust 改动的间接 unsafe 影响仍由作者/审查者按路径评估。范围仅限合成离线水果
标签、普通 pass/log 规则，不宣称更广范围兼容，也不关闭仍未验证的差异。
