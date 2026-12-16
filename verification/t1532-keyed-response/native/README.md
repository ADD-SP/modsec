# T-1532 native paired response-key effect evidence (2026-12-16)

Native measurement only, participating designer agent-3716. No Rust execution or independent verification claim. No repository edits. Uses unchanged installed local v3.0.17 public C++ API, synthetic fruit headers, pass/log actions, offline transactions. No instrumentation, intervention calls, filtering, or traffic. Public advisory metadata was read separately, not tested. No production dependency added.

## Reproduce / exact shared files

Extract this bundle to `/tmp/t1532-native-pair`, then:

```sh
cd /tmp/t1532-native-pair
sh reproduce.sh
# Individual identical-file run:
/tmp/t1532-pair-native /tmp/t1532-native-pair/pair-none.conf /tmp/t1532-native-pair/cases.tsv > /tmp/paired.out 2>/tmp/paired.stderr
```

`native.cpp` is the executable client source (build with C++17); `cases.tsv` is the common input path, using the existing public probe795 three-column format: label, request headers, response headers (semicolon-delimited name=value pairs). `pair-none.conf` is the main paired selector configuration. `reverse-selectors-none.conf` reverses selector order, not input; `basket-none.conf`/`peach-none.conf` are single-selector controls. Corresponding `*-lowercase.conf` files differ only by transformation. These FINAL files should be copied unchanged for the author's Rust replay and permanent gap record. All eight configurations load 9 rules; all 48 transactions complete public connection/URI and phase1..5 calls with return 1. Source/input/config hashes are in SHA256SUMS. Each case creates a new transaction while retaining one loaded RulesSet per configuration. `fresh` repeats `pair` after `miss` and agrees.

`*.out` retains version, load count, phase returns and all `tx.m_rulesMessages` rule IDs, `m_message`, `m_data`, collected after phase5 through `modsecurity/rule_message.h`. `*.stderr` retains ordinary original server logs; no callback installed. Nondeterministic IDs and file paths in those raw logs were not compared or normalized. `summary.tsv` only extracts deterministic message fields (no data normalization). Rule 976501 is the retained direct candidate rule message/logdata; rule 976502 reports phase3 TX values; rule 976503 reads the same values in phase5, and one of 976510..976514 independently reads hit count in phase5. SecAction does not preserve MATCHED_VAR: therefore direct name/value is intentionally read from the retained candidate message/data, not falsely inferred from a later SecAction's MATCHED_VAR. TX label/value copies remain available later.

## Actual bounded outcomes

For `pair-none.conf`, response input `X-Basket=plum;x-bASKET=plum;X-Peach=pear;x-pEACH=pear`:

- hits=4; trace=`seed/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket/RESPONSE_HEADERS:x-pEACH/RESPONSE_HEADERS:X-Peach`.
- final TX label=`RESPONSE_HEADERS:X-Peach`, val=`pear`; retained direct candidate message/data also says `RESPONSE_HEADERS:X-Peach`, `pear`.
- phase5 reads identical hits/trace/label/val and count reader 4 matches.

Reversing selector order gives trace=`seed/RESPONSE_HEADERS:x-pEACH/RESPONSE_HEADERS:X-Peach/RESPONSE_HEADERS:x-bASKET/RESPONSE_HEADERS:X-Basket`, final/direct=`RESPONSE_HEADERS:X-Basket`, `plum`. Reversing the entire input gives within-group upper-then-lower traces, still following selector group order; see raw outcomes. Single-selector controls have count 2 and only their own group's reversed duplicate trace. Unique paired controls count 2 and follow selector order. Miss has count 0, seed trace, label/val none and no candidate message. Transform input contains uppercase first entries: t:none matches only the two lowercase entries; t:lowercase matches all four and restores the paired traces above. Uppercase-only raw values are not independently read back after transformation; the rule's direct retained values are transformed matches. No general order theorem, unkeyed/chain coverage or interleaved unrelated-group Open A claim is made. Rust before/after belongs to author agent-3657 on these identical files; historical discrepancy was already observed by that author, not this native-only measurement.

## Environment / checks

`environment.txt` records compiler/kernel, pkg-config and runtime dependency paths and reference tarball hash. Runtime prints ModSecurity v3.0.17 (Linux); pkg-config reports 3.0.17, library resolves `/usr/local/lib/libmodsecurity.so.3`. Reference tarball matches mandated SHA-256. `source-license-advisories.txt` records Apache-2.0 source/license and public advisory metadata references; the unmodified reference is not claimed suitable for production. Build: C++17 compile succeeded. Native runs: eight configs x six transactions succeeded. Rust tests/build/Clippy/fmt: not run (outside assignment); these remain separate author checks, with command/revision/configuration/scope/outcome to be recorded independently. A later formatting failure must not erase earlier successful tests.

## 中文（范围、复现与结果）

本材料仅为参与设计者的原版 native 实测，不是 Rust 实现、独立复验或广泛顺序保证。未修改仓库或原版库；仅离线合成果名头字段、pass/log，无插桩、拦截或流量。将包解压至 `/tmp/t1532-native-pair`，运行 `sh reproduce.sh`；Rust 作者应使用完全相同的 `cases.tsv` 与八份 `.conf`，不要重建近似输入。C++17 客户端源码为 `native.cpp`，原始输出为 `.out`/`.stderr`，摘要为 `summary.tsv`。

正向双 selector、两组重复字段：hits=4，轨迹依次为 Basket 小写拼法、Basket 大写拼法、Peach 小写拼法、Peach 大写拼法；最终 TX 及保留的直接规则消息均为 X-Peach/pear。反转 selector 后组顺序交换，最终为 X-Basket/plum。反转输入仅改变各组内顺序。单 selector、唯一字段、miss、fresh 与 none/lowercase 转换均有原始记录。phase5 后续规则读取完整 TX 轨迹、最终名称和值，并用独立规则读取计数。SecAction 会清除 MATCHED_VAR，因此直接名称/值取自保留的候选规则 m_message/m_data，而不从后续 SecAction 推断。八份配置均加载9条规则，48个事务各阶段返回1。本材料不覆盖 unkeyed、chain 或 Open A，不宣称普遍顺序定理；Rust 前后结果由作者在同一物理文件上补充。环境、许可、公开公告来源和检查命令分别存档；Rust 构建/测试/Clippy/格式检查未执行且应分别记录。
