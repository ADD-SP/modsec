# Native separate text-default units — T-1713

Participating-design measurement only. This is **not** Rust implementation or
independent verification. Baseline concept: public #872 comparison #7764767343,
e950d0845e4983b7b88a47cb45bd6c0154ea7859. No repository files were changed.

## Reproduction

On the prescribed image with the unchanged native installation:

```sh
tar -xzf text-default-units-native.tar.gz
cd text-default-units
./environment.sh > environment.reproduced.txt
./run.sh > assertions.reproduced.txt
```

`run.sh` builds `client.cpp` using C++17, `-Wall -Wextra -Werror` and
`pkg-config --cflags --libs modsecurity`, into a temporary executable outside
this directory. It reads the exact checked-in files in `fixtures/`, using
`RulesSet::load(bytes, origin)`; it does not interpret native rule behavior.
`generate.py` deterministically regenerates those files. `assert_results.py`
checks measured readbacks against explicit expectations, not synthetic answers.
Raw native output is in `raw/` (43 invocations). `assertions.txt` records success.
There are no executables, libraries, build caches or full environment dumps in
this archive; `client.cpp` is the executable client's complete source.

Every `*_unit1.conf` contains engine, before rules, first default, between rules;
`*_unit2.conf` contains the second default and after rules. Each
`combined_*.conf` is their byte-exact concatenation, checked by `cmp` before
running. Thus the **same physical input bytes** are tested as two loads and as
one load. The many-load variants use the component fixture files individually.
Both `shared` (all loads origin `fruit-unit.conf`) and `path` origin modes run.
Origins are attribution labels, never unit identity in these measurements.

## Inputs and actual results

Only offline synthetic fruit-labelled phase-1 `pass,log` rules were used.
Transactions use URI `/fruit?fruit=%20PEAR%20`, method `PEAR`, version `1.1`;
the public `processURI` call is URI, method, version, in that order. Named
argument `ARGS:fruit` is ` PEAR ` (spaces). Each accepted ruleset is reused for
hit, miss (`PLUM` and `/fruit?fruit=PLUM`), fresh hit transactions. The all-miss
control uses PLUM for all three. No network request is made.

Native result for **every** before/between/after rule group:

| Default units, in load order | REQUEST_METHOD match/data | ARGS:fruit match/data |
|---|---|---|
| none | `PEAR` | ` PEAR ` |
| lowercase | `pear` | ` pear ` |
| hexEncode | `50454152` | `205045415220` |
| trim | `PEAR` | `PEAR` |
| lowercase; hexEncode | `70656172` | `207065617220` |
| hexEncode; lowercase | `50454152` | `205045415220` |
| hexEncode; hexEncode | `3530343534313532` | `323035303435343135323230` |
| trim; hexEncode | `50454152` | `50454152` |
| hexEncode; trim | `50454152` | `205045415220` |

All separate-load valid cases accept, including repeated origin labels and
identical hex defaults. Rule matches show **both defaults contribute to rules
loaded before either default, between defaults, and after both**, in default
load order, with multiplicity. Reversing order is discriminated by lowercase/
hex and trim/hex. Double hex differs from single hex.

The byte-identical combined streams reject duplicate same-phase defaults
(`SecDefaultActions can only be placed once per phase and configuration
context`). No transactions are evaluated after a failed load. Rejection is
not attributed to duplicate rule IDs: each group has distinct IDs and the
separate-load versions accept those identical rule bytes.

Per-rule `t:none` matches the original `PEAR` / ` PEAR ` in every group,
regardless of both defaults. Supplement `rule_hex.conf` verifies ordinary
per-rule hex appends after defaults, `t:none,t:hexEncode` clears defaults then
hexes the raw value, and `t:lowercase,t:none,t:hexEncode` also clears preceding
per-rule lowercase. Actual supplement data in ID order 740001..740005:
`3730363536313732`, `50454152`, `323037303635363137323230`, `205045415220`,
`50454152`.

A default containing `t:none,t:hexEncode` is itself **rejected**, even as a
separate unit: `The transformation none is not suitable to be part of the
SecDefaultActions`. An unknown transformation (`t:fruitUnknown`) is rejected
with a generated-parser diagnostic. Raw errors and origin paths are retained.
Native is a C++ API and does not provide Rust typed error variants.

## Observable checks and limits

43 runs = 26 accepted and 17 rejected; accepted runs evaluate 78 transactions.
610 ordered host callback events and 610 retained transaction RuleMessages
were actually read. Their IDs, messages and MATCHED_VAR log data match exactly,
including order. Normal hits have 12 records, misses zero, fresh hits 12 again;
the local-transform supplement has 17/0/17. Connection, URI and request-header
phase public returns are 1. Load returns count loaded rules (0 for defaults,
48 for each rule group), or -1 on rejection; raw values are preserved.

Host callback uses the public RuleMessageLogProperty. Retained readback uses
`tx.m_rulesMessages`, `m_rule.m_ruleId`, `m_message`, `m_data` from public
headers. No instrumentation, private-field access, policy tests, interventions,
security tests, corpus, live traffic, or response/body phases were used. There
is no audit-log claim; only phase-1 public return, ordered callback and
retained message readbacks were measured. Failed-load rollback/reuse, other
phases/actions and the Rust before/after comparison are **not measured** here.
The author owns Rust comparisons/regressions and integration into §5.5.

`environment.txt` records the allowlisted versions/settings, native runtime
version, library/source checksums and optional dependency versions. Published
tarball digest matches Appendix A. All 922 archived C++/header/lexer/parser
source files match the installed build source byte-for-byte. No native source
was modified. The local upstream LICENSE is Apache-2.0; local upstream CHANGES
was checked for published fixed-advisory identifiers (metadata only). No live
advisory query was made, so this is not a current vulnerability inventory or
production dependency assessment. Native is solely the measurement reference.
No Rust dependencies or project-authored unsafe objects were changed.

## 中文摘要

本报告仅为参与设计的原生实测，不是 Rust 实现或独立复验。复现命令见上；
`fixtures/` 保存输入原文，`raw/` 保存 43 次实际输出。每组两个独立单元与
单流使用完全相同的物理字节，并检查拼接一致。相同来源标签不合并加载单元。

原版 v3.0.17 接受分别加载的同阶段默认转换；两个默认按加载顺序共同影响
前、中、后规则，保留重复次数。合并为一个流则拒绝重复默认声明。表中列出
各组真实匹配值与日志数据。规则自身 `t:none` 清除默认转换，后续规则转换
仍有效；默认声明中的 `t:none` 则拒绝。未知转换同样明确拒绝。

已断言实际宿主回调与事务保留消息的顺序、ID、消息和数据一致，共各 610 条；
同一规则集的命中、未命中、全新命中顺序无结果泄漏。全部仅为离线合成水果
文本与 pass/log，无网络、干预、安全测试或插桩。未测 Rust 前后版本、失败后
回滚及其它阶段；这些不是本报告的通过结论。环境、命令、来源及局限均保留。
