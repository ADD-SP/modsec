# DEBUG-PRELUDE-LOAD-001 — ordinary memory-only debug prelude

- Category: missing functionality; bounded load-time fix.
- Status: bounded ordinary numeric load-time discrepancy fixed; broader debug-level range and diagnostic-event semantics remain open.
- Found at: `b50b3170c47859566b08ae316c34e90c803b141e`, task T-2611.
- Root cause: the directive compiler rejected ordinary numeric spellings outside a fixed single-digit whitelist; it also required a file destination for accepted nonzero levels. Neither restriction models native memory-only ingestion.
- Fix: accept and retain observed ordinary integer values through 12 without requiring a destination; decimal parsing accepts leading zeroes (for example `03`, retained as 3). Explicit destinations still open and fail normally; existing defaults and host debug policy remain unchanged. No production dependency, FFI, unsafe code or object invariants change (directly or indirectly). This does not implement missing native diagnostic event contents.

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

## Paired controls and observations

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

## Checks

Follow-up paired evidence at native 3.0.17 SHA context `ff99bff28eb4ca612fc69b709d3f7e0eb281188c` (public artifact `6afbe239-99a4-429c-86af-d74b3a322a25`): ordinary synthetic load-only checks found native accepts exact `SecDebugLogLevel 03` and retains 3, and accepts `12` and retains 12. Rust previously rejected both; this follow-up removes those admission differences. Inputs are memory-only; no destination or transaction was used. Values above 12 and broader debug event semantics remain unverified/unsupported; this is not a general numeric-range compatibility claim.

Permanent coverage now includes zero-padded `03` and numeric `12` followed by an inert rule, checking retained effective values and absent destination. Focused command `cargo test -p modsec --locked --test message_logging debug_prelude_load::` passed (2 tests; 244 filtered) on the implementation revision before checkpoint. Existing invalid controls still cover nonnumeric, negative, missing and unsupported out-of-range values.

Exact-head locked build, selected benign regressions (including §2.1), nightly
formatting and all-target Clippy are recorded separately in the PR/check
receipts. No broad workspace tests or detector/security tests are authorized
or run. Author measurements are not independent verification. No prior suite
material or diagnostic artifacts were consumed. Only the narrowly allowlisted
release hash/version and synthetic loading results are recorded here.
