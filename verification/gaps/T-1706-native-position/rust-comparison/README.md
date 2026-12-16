# T-1706 native operand-position measurements

Participating designer measurement, not an independent Rust verification. No repository edits, instrumentation, network traffic, intervention queries, security inputs, production FFI or dependency changes. All requests are synthetic local fruit-labelled public-API transactions. The connection addresses are metadata supplied to the in-process API, not sockets.

## Reproduce

Extract the source-only archive to any scratch directory, e.g. `/tmp/t1706-position`. Use the image's unchanged local `/usr/local` libmodsecurity v3.0.17 (archive/source identities in `source-license-advisories.txt`, `source-tree-check.txt`, `environment.txt`).

```
cd /tmp/t1706-position
./run.sh
./capture-environment.sh
# One original and its minimal reproduction, same physical ordered input file:
./native rules/three_value.conf inputs.txt
./native rules/minimal_three_value.conf inputs.txt
# Name counterpart:
./native rules/three_name.conf inputs.txt
./native rules/minimal_three_name.conf inputs.txt
```

`run.sh` retains every result and explicit exit code in `raw/`; it requires exit 0 for each accepted fixture and exit 3 for the intentional `fresh_literal` load rejection. `summarize.py` checks all public phase returns, fresh readbacks, literal/macro witness equivalence and callback-versus-retained ID/msg/data order. This is a check of the measurement fixture, not proof of engine correctness. Reproduction does not regenerate rules. `generate.py`, then `extend.py`, then `add-minimal.py` reproduce fixture creation; already-created rule/input files are canonical for both engines.

Build: `c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native`. The client calls `processURI(uri,"GET","1.1")`, then request headers and request body in that order; it reuses one loaded ruleset for eight fresh transactions per config. No full environment dump was captured. Build succeeded; native executions succeeded for 24 accepted configurations x 8 ordered transactions. One load rejection is retained separately. Rust build, tests, Clippy and formatting were not run and are the author's distinct responsibility.

## Findings

1. Two-link `ARGS:a @streq apple` with lowercase transformation establishes `MATCHED_VAR=apple` and `MATCHED_VAR_NAME=ARGS:a` for the next operand. `ARGS:b @streq %{MATCHED_VAR}` with lowercase matches `b=APPLE` (transaction 3), like literal RHS `apple`; `b=PeAr` does not. Name RHS matches `ARGS:a`, not the value `apple`.
2. After a second transformed successful link (`ARGS:b @streq pear`, `b=PeAr`), the third ordinary RHS sees **latest** transformed value `pear` and latest name `ARGS:b`. Third value/name macro fixtures match transactions 1, 7, 8, exactly like their latest literal controls. Starter-literal controls instead match transaction 2. Transaction 4 (`c=ARGS:b`, `n=pear`) rejects both macro configurations, distinguishing actual value from name. The starter and second link were both transformed, not just raw argument reads.
3. Missing named starter and missing named continuation target are nonmatches with phase return 1; no chain message or hit flag. A missed second link (transaction 3 in three-link cases) similarly does not execute the third success action. A false starter (transaction 5) and entirely missing ordinary arguments (transaction 6) are nonmatches. Transaction 8 repeats transaction 1 after all preceding positive/negative cases and has identical observations.
4. A later **independent** rule `ARGS:later @streq %{MATCHED_VAR}` does not match `later=pear`, after either matched or failed continuation. Literal RHS `pear` does match transactions 1, 2, 4, 5, 8. Both singular macro variants match the explicitly empty `later=` (transaction 7). Thus do not extend chain-local context into later rules on the basis of these results. Host readbacks at phase boundaries show absent singular match variables, including in minimal configs without downstream marker rules. This does not expose transient internal values; the continuation witnesses demonstrate those values through public match outcomes.
5. A fresh standalone RHS singular macro matches the explicitly present empty argument for **both** MATCHED_VAR and MATCHED_VAR_NAME (all transactions); this differs from the mandated existing Rust missing-context error coverage. Preserve that coverage and explicitly retain the native/Rust boundary as out of scope rather than silently changing global absent-context semantics. An explicit syntactically empty `@streq` is rejected at load; it is retained as `fresh_literal.conf`, not misreported as an accepted equivalent literal control.
6. Link messages/data are fixed literals apple / pear / grape. Successful native chain callback and retained record are still starter ID 100, msg `apple`, data `apple-data`; continuation literal labels are not separately retained. Failed chains have no chain callback/record. The marker ID 190 (`plum`) proves subsequent rule execution. Phase-2 TX readback rules emit ID 200 (`lime`) for `TX:hit=kiwi` and ID 201 (`melon`) for `TX:later=mango`. The raw files include their actual order and phase snapshots. No interpolated message was used to infer operand value.

## Shared-file handoff and limits

Use `rules/*.conf` and `inputs.txt` unchanged for prior and corrected Rust in separate target dirs; retain this full source/raw bundle in the task's Git evidence directory. Rust needs to load the same files rather than reconstructing strings. The original/minimal pair is `three_value.conf` / `minimal_three_value.conf` (and corresponding name/two-link cases), all sharing `inputs.txt`. This bundle does not claim Rust comparison, post-fix verification, unrelated scalar/collection/TX compatibility, target-side MATCHED-VAR-CHAIN-LATEST-001 behavior, pattern operators, headers, response processing or production safety proof. No project-authored unsafe changed; no direct §6.4 object impact from these native measurements. Author must still assess indirect impact of their implementation. Advisory review is strictly the local published release-note identifiers and source/license checks, not a remote-current advisory database claim.

## 中文摘要（与上文范围一致）

这是参与设计者的原版实测，不是 Rust 独立复验。仅离线、进程内、普通水果标签合成事务，无网络、插桩、安全测试或仓库修改。用同一物理 `rules/*.conf` 和 `inputs.txt` 对照；作者需把源码及原始结果保存到 Git，并分别用原先与修正的 Rust 版本及独立 target 目录执行。

两段链中普通右侧宏读取前一成功段的转换后值 `apple` 或名字 `ARGS:a`；三段链在第二段转换后读取最新 `pear` / `ARGS:b`，不是首段上下文。显式字面量对照、正反例、缺失命名参数、失败续段及复用规则集的全新事务均保留。后续独立规则不继承该上下文；显式空参数能匹配其空宏结果。原版新事务缺失上下文宏会匹配空参数，与要求保留的 Rust 缺失上下文错误回归不同，应记录边界，不扩大修复。无参数字面量 `@streq` 的加载拒绝单独保留。

消息及 data 使用固定 apple / pear / grape；原版成功链只保留首段 ID/message/data，后续标记与 TX 读取规则证明执行顺序及链结果，不用消息插值推断操作数。客户端记录连接、URI、请求头与请求体返回值、实际宿主回调序列、保留消息和事务读取。24 个配置各执行 8 个事务成功，另保留 1 个预期加载拒绝。范围不含 Rust 构建/测试/Clippy/格式化、独立修复复验、目标侧语义、其他集合/标量/TX 行为、正则、头字段及响应阶段。没有修改项目 unsafe；作者仍需评估实现的间接 §6.4 影响。
