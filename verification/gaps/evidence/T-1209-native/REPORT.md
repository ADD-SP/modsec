# T-1209 native fruit lifetime measurement (participating design evidence)

## Scope and result
Measured only the unchanged local public ModSecurity v3.0.17 C++ API in scratch.
No Rust execution, implementation, repo edits, independent verification, clock
override, instrumentation, network traffic, external storage, or security testing.
Synthetic GET URI labels and fruit values only; all rules pass/log or pass/nolog.
This report supplies the native half of §5.5 evidence to the author; it is NOT a
paired Rust/native compatibility result and cannot close a Gap by itself.

GLOBAL and RESOURCE each accepted all fixture rules (80 loaded). Both gave the
following identical member observations under binding key apple:

| Member/action sequence | Immediate later phase-1 read | Same tx phase-2 after 4200ms sleep | Fresh tx same binding after sleep |
|---|---|---|---|
| positive: apple, expire=2 | apple, count 1 | absent, count 0 | absent, count 0 |
| zero: apple, expire=0 | absent, count 0 | absent | absent |
| omitted: apple, expire with no equals/seconds | absent, count 0 | absent | absent |
| baseline: apple, no expiry action | apple, count 1 | apple, count 1 | apple, count 1 |
| earlier: apple then plum, expire=2 | plum, count 1 | absent | absent |
| later: apple, expire=2, then plum | plum, count 1 | absent | absent |
| before: expire=2 before first assignment peach | peach, count 1 | absent | absent |

All seven identically named members in the distinct binding key pear remained
pear/count 1 on fresh reads, including zero/omitted/positive. Thus no observed
whole-namespace or unrelated-key deletion. baseline also protects a distinct
member in the expiring key. GLOBAL/RESOURCE both supported these observations.

The immediate reads are independent later rules, not chain-local reads or
action-internal inspection. phase-2 probes are independent rules on the original
transaction. Fresh transactions reuse the same ModSecurity instance and compiled
RulesSet; they rebind apple without writing. Two final-source runs are retained:
native-run2.txt reads same transaction first; native-fresh-first.txt reads a
new transaction BEFORE resuming the old transaction. The latter avoids assuming
that an old transaction's post-wait read must first clean up state for fresh reads.
All connection/URI/header/body calls shown returned 1.

## Timing limitations
Natural sleep_for(4200ms), literal expiry 2 seconds; measured elapsed points were
4200–4201ms, with phase-1 probes at reported elapsed 0ms (millisecond truncation).
This is deliberately substantial slack, not a threshold/equality test. Zero and
omitted expiry were absent at the immediately following observed rule in these
runs. No claim about exact instant equality, subsecond boundary behavior,
scheduler guarantees, or all possible interleavings. Do not turn these native
wall-time observations into fragile exact-time engine tests. Deterministic Rust
store-clock tests belong to the author's separate evidence, not this report.
No macro-expanded expiry, namespace changes, IP changes, overflow/error paths,
chains, rebinding within a transaction, cross-process persistence, or late write
AFTER deadline was measured. The before-first-assignment row is secondary scope,
not a prerequisite to implementing existing-member expiry.

## Reproduce in a fresh supplied reference image
Restore this directory as /tmp/fruit-time (or any writable scratch directory).
No repository checkout contents are used by the executable.

    cd /tmp/fruit-time
    ./reproduce.sh > native-new.txt 2>&1
    ./client "$PWD/fruit.conf" fresh-first > native-new-fresh-first.txt 2>&1

reproduce.sh calls python3 generate.py then:
    g++ -std=c++17 -O2 -Wall -Wextra client.cc -o client $(pkg-config --cflags --libs modsecurity) -pthread
    ./client "$PWD/fruit.conf"

The exact config input is fruit.conf. generate.py regenerates it byte-for-byte.
client.cc and the compiled client executable are retained. processURI uses URI,
then method GET, then version 1.1. Client opens no sockets. processConnection only
supplies public API synthetic loopback metadata. Transitions:
other-seed (pear, no expiry), seed (apple and expiry), natural wait, optional fresh
apple, old seed phase 2, fresh apple, fresh pear. No actual HTTP transport.
No request bodies are supplied; processRequestBody advances to phase-2 rules.

Read retained tx.m_rulesMessages via public rule_message.h fields m_rule.m_ruleId,
m_message, m_data. stdout emits every retained message. phase-2 dump is cumulative:
phase-1 rows repeated there are historical log messages, NOT new reads.
Absent values are distinguished using &COLLECTION:member count plus value macro.
Raw stdout/stderr also retains native default server-log messages because no
callback is installed. They are diagnostic logging, not missing callback failures.
No normalization of raw data; observations-*.txt simply filters raw records.
Run python3 summarize.py against included raw files for row/count checks:
84 entries in native-run2, 98 in fresh-first, including cumulative duplicates.
This script checks the reported observation table; it does not independently
validate native internals or assert equivalence with Rust.

## Environment, provenance and separate command outcomes
environment.txt records Debian 13.8, x86_64 Linux, g++ 14.2.0, Python 3.13.5,
pkg-config 3.0.17 with prefix /usr/local, ldd resolution and native shared-object
hash. Runtime whoAmI also reports ModSecurity v3.0.17 (Linux).
native-configure-args.txt, native-config.h and native-optional-components.txt
record supplied build configuration and optional dependency detection; LMDB has
no linked flags and no liblmdb in ldd. No SecDataDir is configured. Only local
in-process collection state is involved.
The supplied archive SHA-256 matches the mission:
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
source-integrity.txt records archive comparison of 926 local source/header/parser
files with zero differences. No reference source or installed binaries modified.
The binary is the supplied installed library, not rebuilt for this measurement.

- Initial fixture generation: failed Python quoting, retained setup-failure.txt;
  corrected only scratch generator, then regenerated successfully.
- C++ final-source build: command above, exit 0, build.txt empty (no diagnostics).
- Native final-source ordinary sequence: exit 0, native-run2.txt.
- Native final-source fresh-first sequence: exit 0, native-fresh-first.txt.
- Local row checks: python3 summarize.py, exit 0, summary-check.txt.
- First successful older client run: native-run1.txt, same ordinary sequence;
  final client differs only by adding optional fresh-first argument handling.
- Rust build/tests/Clippy/fmt: not run, outside native-only assignment.

Known published advisory information and license/source checks were limited to
the supplied unchanged release materials, without network access or reproduction
of any issue. native-CHANGES includes the v3.0.17 published GHSA fix list;
native-SECURITY.md records upstream policy; native-LICENSE is Apache-2.0.
local-published-advisory-notes.txt is a keyword excerpt (full CHANGES also kept).
These checks make no claim to be a current complete advisory database assessment.
No Rust dependency introduced or upgraded; no cargo audit/deny requirement.

## 中文摘要（与英文范围一致）
本报告仅在临时目录中通过未修改的本地 v3.0.17 公共 C++ API 测量普通水果值，
不修改仓库，不执行 Rust，不作为独立复验或双方兼容性结论。作者需另存 Rust
原始结果并将证据纳入 §5.5。

GLOBAL 与 RESOURCE 均接受全部 80 条规则。绑定 apple 后，已有值设为 2 秒过期，
后续独立规则立即可读；自然等待 4200 毫秒后，同一事务第二阶段及新事务均读不到。
省略秒数与显式 0 秒在立即后续规则中均读不到。没有过期动作的 baseline 仍为 apple；
另一个绑定 pear 下相同成员全部保持 pear。过期动作之前或之后把已有值改为 plum，
都没有取消本次观察到的过期。补充测量中，先设过期再首次赋值 peach 也会过期。
新事务先读、旧事务后读的另一次运行得到相同结果。

这些是留有余量的自然等待观测，不是精确时间等值或边界证明。不可将它们写成
依赖调度时限的脆弱测试；Rust 确定性时钟测试应单列。没有测量宏展开、IP、
链内作用、跨进程持久化、截止后写入或其他未声明路径。原始输出、配置、C++ 源码、
可执行文件、环境及复现脚本全部保留；旧事务第二阶段消息列表包含第一阶段历史
消息，不能把重复行误解为新的读取。复现命令和局限见上文。
