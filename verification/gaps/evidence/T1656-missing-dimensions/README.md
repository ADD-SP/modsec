# T-1656 author-side missing-dimension supplement / 作者侧缺失维度补测

## Endpoints and purpose / 端点与目的

This is participating author-side measurement, **not independent verification**, implementation, review, or permission to merge. It supplements public record #858 comment 6366635117 and the checked-in `verification/gaps/evidence/T1656-exact-current/CONTROL-INDEX.md` limitations. It does not replace earlier 66-config evidence or its separate original observations #808 / 7762016199 and #852 / 7761967085, #842 / 7761524714.

- BEFORE: `3abd50c1325fc1f29ebf0ea03e9e2e597548e282`, actual #852 merge commit. `git merge-base BEFORE AFTER` equals BEFORE, proving #852 integration. The assigned primary was already integrated; no merge or project edit was performed.
- AFTER: exact assigned task checkpoint `5ea708a50eae34745369ec7efa786276f77d8dbc`, confirmed by `get_task(T-1656)` and primary `git rev-parse HEAD`. This is **not** claimed to be the currently published GitHub #858 endpoint or the earlier `b172dc61e63daa509a6fceeac329c32b03c19833`.
- Native: locally installed, unmodified ModSecurity v3.0.17; `whoAmI`, pkg-config, dynamic library linkage/hash and reference tarball hash recorded. 1,455 source/header/lexer/parser files in `/opt/modsecurity-3.0.17` match the reference tarball exactly (`native-source-check.txt`). No instrumentation or patches.
- Native and both Rust clients were compiled from the included public-client source before running any fixture. Rust source was separately exported with `git archive` at each full SHA; two initially absent/empty target directories were used, `--locked`, `RUSTFLAGS='-D warnings'`. Shared sccache remained enabled, recorded in environment. No production native dependency introduced.

本报告为参与作者侧补测，不是独立复验、实现、审查或合并许可。针对原控制索引及公开意见 6366635117 的缺口补证。修复前固定于已合入 #852 的完整提交，修复后为任务检查点 5ea708a，不冒称旧公开头 b172dc6 或移动主线。两个 Rust 客户端从各自源码导出并锁依赖、分别新建目标目录编译；原生客户端亦由所附源码编译。无插桩、项目修改或生产原生依赖。

## Results and §5.5 entries / 结果及差距记录

`CONTROL-OBSERVATIONS.md` provides **70 individual configuration rows** with actual native / BEFORE / AFTER admission and hit / miss / fresh TX.trace, linked to all three raw records. `normalized.json` retains all phase outcomes, associated ordered messages/logdata and five TX keys. Every executable configuration has an additional phase-5 downstream log readback; ordinary controls also have downstream equality rules. Host/client TX collection reads retain absent versus empty. Native direct reads use its existing public collection API, Rust uses `tx_get`; neither modifies engine internals. No intervention checks, security rules, traffic or instrumentation were added.

- **S1656-LOG-EQUALS-001** (control; no gap observed): SecAction/SecRule × action ordering × msg-only, logdata-only, both, assignment alongside each. All three clients accept and agree on exact ordinary message/logdata `=` bytes, actual assignment values, downstream readbacks and fresh transactions. SecRule positive/fresh assigns, miss retains seeded `start`; SecAction executes unconditionally, so its miss input is an input control, **not** a claimed action non-match. Reversing action order preserves observations.
- **S1656-MACRO-EQUALS-001** (semantic difference; corrected at measured AFTER, not independently closed): ordinary macro extra `=` rejected by native, accepted BEFORE, rejected AFTER. Original #808 macro candidate remains separately named `S1656-original-808`, with original rules intact and appended downstream readbacks; its original standalone config is preserved in `original-inputs/`. Rejected loads have no transaction/readback: N/A is not counted as a runtime pass.
- **S1656-RHS-EQUALS-001** (separate admission observation; corrected at measured AFTER): quoted RHS extra `=` and original `TX.label='TX.label=lychee'` reject in native and AFTER, accepted BEFORE. This is distinct from quoting the whole assignment. Simple quoted RHS **retains literal quote bytes** in the runtime value (`'lychee'`), whereas simple whole-assignment quoting yields `lychee`; both preserved and explicitly read back. Whole quoted extra `=` and ordinary literal extra `=` already reject at BEFORE; do not credit those to #858. Related original #852 cases remain separate rows.
- **S1656-MATCHED-COLON-RUNTIME-001** (preserved separate runtime difference, not a new admission failure): both SecAction orderings load on all three clients. Native obtains `:` when MATCHED_VAR_NAME/MATCHED_VAR have no rule match; both Rust revisions return `State(MissingVariable("MATCHED_VAR_NAME"))`, keep trace `start`, and cannot reach downstream readback. Direct post-error TX reads retained. SecRule matched-colon controls agree, including miss and fresh. No causal claim that this is the extra-equals root cause and no claim of fixing it.

Native accepts 50 / rejects 20. BEFORE agrees on admission **56/70**, and full phase/message/TX observations **54/70**. AFTER agrees on admission **70/70**, full observations **68/70**. Fourteen measured admission discrepancies disappear; the two separately reported runtime differences persist unchanged. The checker asserts exact known discrepancy identities and 420 explicit expected message/value/readback observations (plus admission, sequence and freshness assertions). This is a finite targeted supplement, not random coverage or compatibility proof.

逐项 70 行索引保留原生/修复前/修复后加载与命中、未命中、新事务 TX.trace，链接全部原始记录。普通 msg/logdata 的等号单独测试，并与赋值、动作重排组合；三端一致。宏额外等号与仅 RHS 引号额外等号分别记录；本次修复后均与原生加载结果一致，但不代替独立关闭。简单 RHS 引号保留为实际值字节，整项引号则去除；读回明确区分。普通字面量额外等号及整项引号额外等号在修复前已拒绝，不归功于本次修复。SecAction 为无条件动作，“miss”仅表示输入控制；SecRule 才有真正不匹配控制。拒绝加载无运行读回，不计为运行通过。

加载一致：修复前 56/70、修复后 70/70；全部观测一致：54/70、68/70。两项 SecAction matched-colon 运行差异保留：原生赋值 `:`；两版 Rust 均返回 MissingVariable，trace 保持 start，无下游读回。与额外等号不混为同根因。检查器包含 420 项明确消息/值/读回断言及加载、序列、新事务隔离检查；有限补测非完整兼容性证明。

## Reproduction and check ledger / 复现与检查台账

Run `bash reproduce.sh /path/to/repository` in a **fresh extraction** with both commit objects and installed v3.0.17. The archive excludes build outputs. `generate.py` records construction history; authoritative shared physical configs are shipped, so regeneration is unnecessary (its original fixture-copy source is the primary evidence directory). `run.py` passes identical absolute physical fixture and TSV paths to all clients. TSV is hit=lychee, miss=papaya, fresh=lychee; independent transactions reuse each loaded ruleset. Synthetic ordinary fruit labels only.

| Step | Exact scope/configuration | Outcome |
|---|---|---|
| Native build | `c++ -std=c++17 -Wall -Wextra -Werror native-client.cpp -o build/native $(pkg-config --cflags --libs modsecurity)` | exit 0 |
| BEFORE build | BEFORE, `CARGO_TARGET_DIR=.../target-before RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example supplement` | exit 0 |
| AFTER build | AFTER, separate target-after, same flags/command | exit 0 |
| Measurements | `python3 run.py`, 70 physical configs × 3 clients | exit 0; summary.txt, 420 raw stdout/stderr files |
| Supplemental assertions/index | `python3 check_and_index.py` | exit 0; assertions.log |
| Existing affected Rust regressions | AFTER source; `CARGO_TARGET_DIR=.../target-after RUSTFLAGS='-D warnings' cargo test --locked -p modsec --test setvar_assignment_equals` | **8 passed**, 0 failed/ignored/filtered; exact named output retained |
| Clippy | not run, no project source changes | no result claimed |
| Formatting | not run, no project source changes | no result claimed |
| Workspace tests | not run for this measurement supplement | no result claimed |

Build/test/Clippy/formatting remain separate observations; no chained-command failure or later optional check invalidates an earlier success. Dependency manifests and Cargo.lock are identical between endpoints; no new releases or dependencies were introduced. Both locks and input/build identity hashes are included. Native source license is Apache-2.0. Published native advisory metadata was fetched from its official GitHub advisory endpoint and retained in `provenance/native-advisories.json` (metadata only; no reproductions). The metadata includes ranges covering 3.0.17: this reference is used only for the mandated isolated comparison, **not** recommended for deployment or claimed advisory-free. No dependency-admission or safety approval is implied; cargo audit/deny were not required or run.

复现脚本包含所有构建和运行命令，须在新解压目录执行。编译、测试、Clippy、格式化分别记录；未执行项不冒称通过。锁文件与依赖清单两端相同，无新增依赖版本。所附官方公告元数据有覆盖 3.0.17 的范围，仅限本地规定参考比较，绝不表示可部署或无已知问题；未进行公告复现或安全测试。已保存源许可证、来源、环境及哈希。

### Bundle reproduction self-check / 归档复现自检

The source-only archive was extracted at `/tmp/t1656-reproduction`, and `bash reproduce.sh /workspace` was actually executed there with initially absent build/target directories. Exit 0; 70 comparisons and 420 explicit checks repeated; affected regression target again ran all 8 tests successfully. The reproduced `normalized.json` is byte-identical to the initial measurement. Separate reproduction build/test/assertion logs are included in `reproduction-check/`. This is still participating self-check, not independent verification.

归档已在新目录实际解压并运行复现脚本：退出 0，70 项对照、420 项明确检查及 8 项回归测试再次通过；规范化结果与初测逐字节一致。日志单列于 reproduction-check/，仍属参与侧自检，非独立复验。
