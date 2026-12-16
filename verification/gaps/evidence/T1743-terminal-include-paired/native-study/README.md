# T-1743 participating native observation (2026-12-16 UTC)

Author-team participating Designer `agent-4153`, not independent verification or a product implementation. Public source context: #878 issue comment **7766516036**, exact continued `bilberry-7!` child. No other studies/artifacts retrieved. No repository edits. Product comparison, permanent regressions and bilingual §5.5 Git entry belong to the assigned author; this source-only archive is supplied for that use.

## Reproduce

Prerequisites: Appendix-A unmodified installed libmodsecurity 3.0.17, public headers, C++17 compiler, pkg-config, Python 3 and Bash. The original scratch tree is `/tmp/t1743-native-study`; exact captured configurations are `fixtures/*.conf` and `fixtures/manifest.tsv`. Example original input: `fixtures/minimal-child-eof-root-lf.conf` includes the absolute path `/tmp/t1743-native-study/fixtures/minimal-child-eof.conf`. `fixtures/SHA256SUMS` preserves exact original bytes. The generator rewrites absolute Include paths only within its own newly created tree; never supply an existing unrelated fixture directory.

```sh
# After extracting the source-only archive:
cd /tmp/t1743-native-study
LC_ALL=C TZ=UTC bash run.sh "$PWD/fixtures"
LC_ALL=C TZ=UTC python3 provenance.py > provenance.stdout 2> provenance.stderr
cat validation.stdout
```

Any other extracted directory also works: `bash run.sh "$PWD/fixtures"` regenerates the self-created absolute paths and manifest there. The compiler command is in `run.sh`, builds `/tmp/t1743-native-probe` OUTSIDE this archive. The client is executable C++ source (`probe.cpp`), not a compiled binary. There are no archived executables, object files or libraries. No network or live traffic. Calls operate only on local configurations and synthetic transactions. No security testing, policies, disruptive actions, instrumentation, production library linkage or product-code changes.

## Actual outcomes

77 public load groups: **72 accepted; 5 expected unknown-fruit-action rejections**. 72 accepted groups each execute separate **PUT /grove, GET /grove, PUT /grove** transactions (216 total), using `processURI(uri, method, "1.1")`, loopback address strings/ports as synthetic connection metadata, no actual sockets, empty headers/body, connection → URI → request headers → request body.

For the exact minimal EOF child, base label bytes are `b'bilberry-7!"'` (hex `62696c62657272792d372122`). The retained double quote is real. Exact effective label and host-delivered message are:

| Child ending | Root Include ending | Actual bytes after base label |
|---|---|---|
| EOF | EOF | none |
| EOF | LF | `\n` |
| EOF | CRLF | `\r\n` |
| LF | EOF/LF/CRLF | `\n` + root ending |
| CRLF | EOF/LF/CRLF | `\r\n` + root ending |

Direct file and same-byte memory loads without Include preserve only the child's suffix. **Nested Includes concatenate endings from inner to outer**; all 27 child/middle/root EOF/LF/CRLF combinations were measured. Example `nested-child-lf-middle-crlf-root-lf` retains and delivers `b'bilberry-7!"\n\r\n\n'`. Complete properly quoted controls always retain/deliver only `b'bilberry-7!'`, without quote/suffix; their file, memory and included cases all pass. See `labels.tsv` for every exact label.

Rich cases retain the same terminal shape while adding earlier valid labels/actions and downstream phase-2 TX readback. On PUT the ordered callback/retained rule IDs are **91401, 91402, 91403, 91405, 91404**, messages **apricot, fig, grape, bilberry label, pear**, and data bytes **apricot, apricot-fig, apricot-fig, apricot-fig-pluot, apricot-fig-pluot**. GET yields IDs **91402, 91403, 91404**, labels **fig, grape, pear**, all data `-fig`. Fresh PUT exactly repeats first PUT, not GET state. Minimal GET has no messages. All executed stage return integers are 1; this is not used as proof of matching. Actual ordered host callbacks, retained messages and readbacks supply matching evidence.

Metadata is read through the public `RulesSet::m_rulesSetPhases`, `Rules::at`, `RuleWithActions::msg(&fresh_tx)` getter BEFORE phase execution. These terminal labels contain no macros, so this getter measures the effective loaded label without depending on initialized TX state. It is not an unavailable internal parser field. Host delivery is captured with `setServerLogCb(..., RuleMessageLogProperty)`, recording public `RuleMessage::m_rule.m_ruleId`, `m_message`, `m_data`. Retained messages are separately enumerated via `Transaction::m_rulesMessages` after request headers and body. `META` phase field is native container slot (2=request headers, 3=request body), not SecLang phase number.

Public declaration file/start-line metadata remains the physical minimal child line 2, including nested cases; rich included child line 1; rich/complete direct statement line 6. Retained provenance matches getter provenance. Unknown `fruitAction` rejects with load=-1, physical child line 2/column 62 and “Expecting an action”, including three parent endings. Native does not provide the Rust typed error contract; error strings are recorded as bytes and no transactions follow load failures.

## Files and commands

- `generate.py`, `probe.cpp`, `run.sh`, `validate.py`: portable fixture generator, public client source, exact build/run, substantive known-answer validations.
- `fixtures/`: 82 exact physical source files, manifest (77 load groups) and SHA256SUMS.
- `native.stdout`: complete raw structured outputs, lossless hex byte encoding. `native.stderr`: empty. No nondeterministic fields were printed or normalized; semantic strings are exact hex.
- `build.stdout`, `build.stderr`: empty successful compiler output. `generate.stdout`, `validation.stdout`: original command outcomes.
- `labels.tsv`: derived label byte table; validation independently checks all metadata, host/retained IDs/messages/data, freshness, stage returns, source provenance and diagnostic child location.
- `provenance.py`, `provenance.stdout`, `provenance.stderr`: allowlisted source/version/build/library checks; native LICENSE/SECURITY.md copied unchanged. No full environment, credentials or caches captured.

Build: `g++ -std=c++17 -Wall -Wextra -Werror probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1743-native-probe` — exit 0. Native run — exit 0. Python known-answer validation — exit 0. Local provenance verification — exit 0. Compiler/runtime/pkg-config versions, optional-component discoveries, relevant native build flags and dynamic dependencies are recorded in provenance. Runtime identifies ModSecurity v3.0.17; release archive SHA matches Appendix A; 1455 release source/header/parser files match the installed source build; installed headers match source; installed library hash matches source-build library. This does not claim an independently rebuilt native library.

## Limits / open boundaries

Native-only participating-design evidence; **no Rust before/after run, Rust tests, build, Clippy or formatting run**. No independent review, gap closure or compatibility-wide claim. There are no product/unsafe/FFI/dependency changes in this work; no newly affected project §6.4 object. Product indirect impact must be assessed against the author's real diff.

This task intentionally does not change or measure memory Include support, ordinary-space residuals or absorbing following declarations. Complete quoted control and no-Include memory are separately measured. Request/response bodies, response phases, audit logging, persistence, chains and official/CRS suites are not measured. Callback and retained RuleMessage observations are not a complete audit/error-log equivalence claim. Native diagnostic results do not verify Rust source mapping or typed errors.

Advisory/license/source check is strictly local/offline: inspected official LICENSE and SECURITY.md, verified release archive identity/source/header match. No local comprehensive known-advisory inventory available; online retrieval not performed under no-network scope. This is an explicit limitation, not advisory clearance. No new Rust dependencies or lockfile changes; cargo audit/deny optional and not run.

Provenance-check repair: first installed-header comparison assumed every installed public header originated under `headers/modsecurity`; upstream also installs `reading_logs_via_rule_message.h` from `examples/`. The initial checker stopped on missing assumed location (not differing bytes). `provenance-initial.*` preserves that exit-1 attempt. The corrected checker checks the unique example source when needed and passes all 25 installed public headers. Native build/run/validation had already passed and were unaffected; only provenance was rerun.
