# DEBUG-PRELUDE-LOAD-001 — ordinary memory-only debug prelude

- Category: missing functionality and semantic difference; numeric load-time configuration.
- Status: general representable numeric loading implemented in T-2623; independent verification pending. Full diagnostic-event semantics remain open.
- Found at: `b50b3170c47859566b08ae316c34e90c803b141e`, task T-2611.
- Root cause: the directive compiler rejected ordinary numeric spellings outside a fixed single-digit whitelist; it also required a file destination for accepted nonzero levels. Neither restriction models native memory-only ingestion.
- Fix: accept ASCII `[0-9]+` and retain its nonnegative native `int` value without a conventional verbosity cap or destination requirement; leading zeroes are accepted. `debug_log_level()` is widened from `u8` to `i32` to avoid narrowing effective configuration. Invalid grammar, including `+3`, remains a typed syntax error. Explicit destinations still open and fail normally; existing defaults and host debug policy remain unchanged. No production dependency, FFI, unsafe code or object invariants change (directly or indirectly). This does not implement missing native diagnostic event contents.

## Trusted runner binding (no suite execution)

The Appendix A archive SHA-256 was independently checked as
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
The installed `test/regression/regression.cc` and `regression_test.cc` were
byte-equal to their members in that archive. Only runner implementation was
consulted, not case files, inline tests, examples or historical archives.
The relevant runner configuration region (regression.cc lines 177–193) loads
`SecDebugLogLevel 9` first, without a terminal LF, then loads the case rules
with a filename on the same native ruleset. No other Sec directive is set in
that region; ordinary native construction defaults apply. The runner does not
request a debug destination there. No regression runner was executed.

`pkg-config --modversion modsecurity` returned `3.0.17`, its prefix was
`/usr/local`, and the runtime public `whoAmI()` returned
`ModSecurity v3.0.17 (Linux)`. A fresh public native ruleset reported level 0;
after the prelude it reported 9. No optional component or transaction behavior
is exercised or claimed by this directive-only study. The first pkg-config
probe used the incorrect name `libmodsecurity` and failed; the released package
name `modsecurity` succeeded. This was not an engine failure.

## Earlier bounded paired controls and observations (historical scope)

Native reproduction (source retained alongside this record):

```
c++ verification/gaps/DEBUG-PRELUDE-LOAD-001/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2611-native
/tmp/t2611-native
```

No transaction is created. The only following rule is inert, ordinary fruit
text with `pass,log`. There is no destination, filesystem load or debug output.
The native helper emits only synthetic load-result metadata:

- Stepwise prelude then rule: terminators absent, LF, CRLF all accepted; retained level 9; second load returns one rule.
- Combined LF-separated prelude and following rule: each level 0 through 9 accepted and retained identically.
- `-1` and `apple` rejected; native level remains 0 on these fresh failed loads.
- Boundary `10` accepted and retained as 10 by native. Rust still rejects values outside the delivered ordinary 0–9 range. This pre-existing broader numeric-range gap remains open here, not misclassified as an invalid native setting.

At the found revision Rust's explicit whitelist was `0 | 4 | 5`, so the exact
runner prelude deterministically returned a syntax load error, and levels 4/5
without a destination returned a configuration error. Existing invalid-level
regressions explicitly asserted rejection of 9. The new permanent
`message_logging::debug_prelude_load` module tests fresh public clients, every
ordinary level, all three prelude terminators, a following retained rule,
default EngineConfig, and ordered labelled memory sources. It also checks
fresh-load independence, last directive retention, malformed values, missing
value, a following unknown directive and missing required directive separator.
No transaction execution is added to this study. Existing assertions that used
9 as an invalid-input control now use a nonnumeric fruit label instead; the
error assertions remain intact.

The Rust public contract is `Engine.load` for one complete string, or
`Engine.load_sources` for ordered labelled in-memory units (which insert a
missing boundary LF). Both compile a fresh immutable ruleset. Repeated
`Engine.load` calls do **not** mutate a native-style incremental ruleset.
For the single runner prelude plus ordinary rules, combined ingestion retains
the intended setting; this is not a claim about arbitrary stepwise defaults,
failed-load rollback, duplicate identifiers or source composition. No host
policy option is replaced or bypassed. Full native debug events remain outside
this fix; see `ordinary-debug-verbosity.md` and existing debug gap records.

## Earlier bounded checks (superseded numeric limit)

Follow-up paired evidence at native 3.0.17 SHA context `ff99bff28eb4ca612fc69b709d3f7e0eb281188c` (public artifact `6afbe239-99a4-429c-86af-d74b3a322a25`): ordinary synthetic load-only checks found native accepts exact `SecDebugLogLevel 03` and retains 3, and accepts `12` and retains 12. Rust previously rejected both; this follow-up removes those admission differences. Inputs are memory-only; no destination or transaction was used. Values above 12 and broader debug event semantics remain unverified/unsupported; this is not a general numeric-range compatibility claim.

Permanent coverage now includes zero-padded `03` and numeric `12` followed by an inert rule, checking retained effective values and absent destination. Focused command `cargo test -p modsec --locked --test message_logging debug_prelude_load::` passed (2 tests; 244 filtered) on the implementation revision before checkpoint. Existing invalid controls still cover nonnumeric, negative, missing and unsupported out-of-range values.

Exact-head locked build, selected benign regressions (including §2.1), nightly
formatting and all-target Clippy are recorded separately in the PR/check
receipts. No broad workspace tests or detector/security tests are authorized
or run. Author measurements are not independent verification. No prior suite
material or diagnostic artifacts were consumed. Only the narrowly allowlisted
release hash/version and synthetic loading results are recorded here.

## T-2623 general numeric grammar and effective configuration

Measured baseline: `0716afcbc3dc5cb1936efbfbb19b07579fb02b2f` (production
unchanged; brand-new inert example client). Implementation:
`de6f1e6f6e14a1bcda1211805374805ce7572497`. Evidence is in
`DEBUG-PRELUDE-LOAD-001/numeric/`: public native client, raw native/before/after
observations, and a 17-case comparison checker. `before.raw` records the
unchanged production loader, not a historical artifact. Eight positive digit
spellings above 12 were rejected by Rust, while `+3` was incorrectly accepted.
All nine measured deltas are repaired. Fresh native loads accept and retain
13, 17, 42, 99, 256, 300, 00013 and 00256; both engines reject the harmless
signed, alphabetic, fractional, quoted and missing-value grammar controls.
Eleven accepted cases and six rejected cases now agree. No transaction,
destination, callback, file logging, suite execution or instrumentation is used.

The pristine released scanner defines `CONFIG_VALUE_NUMBER` as `[0-9]+`
(line 412), and the directive rule at line 800 uses that token without quotes.
The released parser (lines 1569–1572) passes `atoi` to
`DebugLog::setDebugLogLevel(int)`, which simply stores the int. No 9, 12, 255,
or sampled-value ceiling exists there. The Rust mapping therefore validates
ASCII digits and parses `i32`; the public getter returns `i32`. File-event
levels and host debug thresholds remain unchanged `u8` values; the sole mixed
comparison losslessly widens the event level. This neither changes host event
semantics nor claims full native diagnostic stream compatibility.

The representable nonnegative native-int domain is a source-derived mapping,
not a claim that every member was executed. No extreme values or native
overflow cases were run. Native `atoi` overflow is not a defined compatibility
contract; Rust reports a typed load error when the value cannot fit `i32`.
That unmeasured domain remains outside the claim. Permanent tests use only
ordinary small values, including 256/300 to prevent regression to the old
storage width, and preserve existing defaults, labelled memory composition,
load independence and error assertions. API widening is necessary to expose
the retained value; no unrelated public API is changed.

Reproduce the new inert clients only (do not run any suites):

```sh
c++ verification/gaps/DEBUG-PRELUDE-LOAD-001/numeric/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2623-native
/tmp/t2623-native
cargo run -p modsec --locked --example debug_level_load
python3 verification/gaps/DEBUG-PRELUDE-LOAD-001/numeric/compare.py
cargo test -p modsec --locked --test message_logging debug_prelude_load::
```

For fresh raw comparisons, redirect the first two client outputs into a copy
of `native.raw` and `after.raw` beside the checker; `before.raw` is permanent
baseline evidence, not expected current behavior. The checker requires exactly
17 cases, 11 native acceptances and all nine expected baseline deltas.

Provenance: release archive SHA-256 matches Appendix A; the four consulted
scanner/parser/debug-log implementation/header files were byte-compared to
the corresponding archive members. `pkg-config --modversion modsecurity`
returned `3.0.17`, and the public runtime returns
`ModSecurity v3.0.17 (Linux)`. Rust: `rustc 1.100.1 (20ddd0171 2026-11-25)`,
Cargo `1.100.1 (3acc79c0c 2026-11-05)`, inherited flags and locked dependencies.
No dependency changed; no direct or indirect §6.4 unsafe/FFI object is affected.
Clean build, targeted regressions including §2.1, nightly formatting and
all-target Clippy are tracked separately on the PR at the exact published head.
Author comparison is not independent verification.

### 中文摘要

T-2623 将此前按样例限定到 12 的加载范围改为发布版语法 `[0-9]+`，
保留非负原生 `int` 可表示值，不截断；有效配置访问器由 `u8` 改为 `i32`。
前导零合法，`+3`、负号、小数、引号、缺值和水果文本仍返回强类型错误。
17 个全新、纯内存公开 API 样例与原版一致：11 个接受、6 个拒绝；修复了
8 个大于 12 的数字拼写拒绝差异及 `+3` 的错误接受。完整输入、原始结果、
命令和版本见上述目录。未运行极值、溢出、事务、日志目标或任何测试套件。
可表示域来自发布源码映射，不是全域实测；不可表示值明确报错，不声称兼容
原生 `atoi` 溢出。宿主事件语义不变；完整原生诊断事件仍未覆盖。
本次加载修复待独立复验，作者结果不能替代独立结论。
