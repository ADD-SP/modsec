# T-1699 native measurement (participating design, not independent verification)

## Reproduce

Native-only, unchanged local public v3.0.17, public C++ API, ordinary offline fruit labels. No repository edits, network, instrumentation, intervention calls, or log/nolog update cases. Production does not link this client. Extract bundle to a scratch directory and run:

```sh
./run.sh
python3 summarize.py
```

`run.sh` uses exact physical `fixtures/<case>.conf` and `input.txt` (`GET /fruit 1.1`) in each client invocation. Six lifecycle invocations instead use `lifecycle-input.txt` (GET then fresh POST). Complete C++ source and generated exact configs/inputs, executable client, generator, commands, raw records, exit statuses, and assertion/summary programs are retained. Build uses `c++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o client`. `processURI` argument order is URI, method, version.

No load or execution error is suppressed: every client exit is in statuses.tsv; parser errors are in raw files. Overall run.sh success means traversal completed, not every config loaded; summarize.py checks expected outcomes explicitly.

## Findings

Final corrected run: **186 accepted configurations, 36 explicit empty-msg parser rejection controls, 744 successful phase calls**. Every accepted configuration runs processRequestHeaders twice on a transaction, then twice on a new transaction sharing the rules. Each call returns 1. The ordered RuleMessage callback (retained ID/message/data) agrees exactly with tx.m_rulesMessages, including cumulative second-call ordering. Each fresh transaction initially has zero retained records and all six observed TX keys absent.

The main matrix is 3 TX states (absent, present-empty, apple), 6 declared templates (bare, prefix, suffix, repeated, mixed with absent tx.other, explicit literal empty), 3 source kinds (SecAction, matching GET SecRule, nonmatching POST SecRule), and 4 updates (none, constant banana, bare TX, wrapped banana-TX). Empty TX is created by expanding absent tx.unset_fruit in a setvar; its actual presence and empty value are verified through public resolveFirst.

- An unconditional SecAction with an empty expanded **declared** message is omitted from callback and retained messages. This covers bare/repeated/mixed templates with absent or present-empty TX. Updating its msg to banana or banana-TX does not rescue the event.
- Omitted source events still perform TX effects: effect=plum, order=peach-plum, and later retained source ID 94002 reports these effects. Transaction readback persists the same values.
- Prefix and suffix declared templates are retained for absent/empty TX, with pear- / -pear. Nonempty declarations remain retained. Ordinary msg updates do not replace the declaration's displayed message in any measured configuration.
- Matching SecRule retains an empty declared message; blanket empty-event removal would regress this control. Nonmatching SecRule has neither source event nor source TX effects.
- In source setvar actions, RULE:msg and RULE:id are empty for SecAction; for matched SecRule they are the expanded declaration and 94001. Updated msg does not change these source metadata readbacks. Source logdata itself sees empty RULE metadata in both source kinds, while label is expanded correctly. These are direct observations, not a claim of generic metadata ordering beyond this arrangement.
- Later rule 94002 sees source effects/readback in order; repeat calls append the same message sequence. Lifecycle GET then fresh POST proves no prior matched source effects, metadata, or retained messages leak into the new miss transaction.
- Explicit msg:'' is rejected, including when a later ordinary msg update would be nonempty. These error controls must not be counted as empty-expansion execution.

IDs: 94000 initializer, 94001 source, 94002 later readback. `summary.tsv` gives each actual first-call source record and TX values; raw files retain every call and full data.

## Provenance and limits

`environment.txt` records only allowlisted nonsensitive compiler/runtime/source metadata and selected build environment values, not a full process environment. Archive SHA matches Appendix A. `source-check.txt` compares 483 installed source/header/parser files byte-for-byte with that archive, with zero mismatches. Public runtime whoAmI and pkg-config both identify v3.0.17; linked lib path/hash are recorded. No source changes or instrumentation were made. Local source LICENSE identifies Apache-2.0; local published CHANGES identifies historical fixed advisory IDs in advisory-metadata.txt. No online advisory query was made; no claim of exhaustive current advisory coverage, and no Rust dependency was added.

This is native measurement, not Rust pairing, review, or safety verification. Author owns prior/corrected Rust runs using these same physical fixture/input files and Git evidence preservation. No production unsafe/FFI object was changed here; any indirect implementation impact needs author assessment. No statement about unmeasured chains, phases, audit policy, parser acceptance outside explicit controls, error extensions or arbitrary templates. The phase initializer resets order/label each repeated call; repeat observations cover this exact setup, not every possible repeated-call state mutation.

Initial attempts are retained under initial-raw and initial-statuses.tsv with initial-generate.py: literal setvar tx.label= rejected, so it was replaced with empty expansion. Initial compiler qualification `modsecurity::ModSecurity::RuleMessageLogProperty` failed; corrected public enum is `modsecurity::RuleMessageLogProperty`. Initial incomplete conclusions about present-empty and success counts were explicitly corrected to the author before this final report.

## 中文摘要

这是参与设计的原生实测，不是独立复验；没有修改仓库、官方实现或生产代码。复现运行上述两个命令，输入与配置均为保留的同一物理文件。最终 186 组配置加载成功、36 组显式空 msg 被拒绝、744 次阶段调用成功。回调与保留消息的 ID、消息、数据及顺序完全一致。

SecAction 声明消息展开为空时不保留事件，但 TX 副作用与后续读取继续生效；普通 msg 更新没有改变此行为。前后缀非空消息保留。匹配 SecRule 的空消息仍保留；不匹配时既无事件也无源副作用。缺失和存在但空的 TX 已通过公开集合读取区分。重复调用累积消息，新事务没有泄漏；GET 后的新 POST 事务确认条件未命中时无旧状态。显式 msg:'' 是加载错误，不是运行时空展开。

元数据结果与完整原始记录见英文说明及 raw/。该证据不包含 Rust 对照、安全验证、网络查询或未测范围结论；作者负责同物理文件的修复前后 Rust 对照与 Git 留存。初始空值赋值语法失败及修正已保留，未掩盖错误。
