# T-1745 participating native measurements

Scope: actual unchanged local v3.0.17 public C++ consumer, not Rust implementation or independent verification. No repository edits. This extends (does not replace) the public #880 independent review #6368710503. Before measuring I inspected T-1745 metadata, #891 discussion (empty) and available same-task artifacts (none). I reused the public review's established Rust residual and did NOT repeat its whole 280-run comparison. This report makes no new Rust execution claim.

## Actual results

24 process executions: 12 fixture configurations x shared/path origins, all exit 0; 22 accepted configurations, 88 transactions; 2 explicit joined-duplicate rejections. See `commands.json` for each exact argv/exit and `raw/*.stdout`/`*.stderr` for all unmodified runner observations. No outputs inferred from source. `SUMMARY.md` provides labels, actual public source/line and host/retained message counts; `summarize.py` confirms exact ordered host/retained correspondence and repeated fresh MANGO counts. All connection/URI/request-header returns in accepted runs were 1. They are not used alone as execution evidence.

The public minimal uses the exact two physical rule texts from review #6368710503:

`fixtures/minimal-rule.conf` (137 bytes):
```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq MANGO" "id:1739101,phase:1,pass,log,t:none,msg:'minimal-MANGO',logdata:'%{MATCHED_VAR}'"
```
`fixtures/lowercase.conf` (48 bytes):
```apache
SecDefaultAction "phase:1,pass,log,t:lowercase"
```

`./client shared fixtures/minimal-rule.conf fixtures/lowercase.conf` loads both with origin `repeated-fruit.conf`. Actual native MANGO message: `1739101 / minimal-MANGO / MANGO`, public line **2**. Repeated fresh MANGO is identical; LYCHEE/GUAVA have zero messages. Distinct path labels and exact byte-concatenated single-file `minimal-joined.conf` ALSO report line 2. This confirms the native half of the published residual, not the repaired Rust half.

Other measured source/line results, identical across shared/path modes except origin labels:
- `early-late.conf`: early `t:none` rule line 2, default line 3, later inherited lowercase rule line 4; ordered messages `early-MANGO/MANGO`, `late-mango/mango`.
- `comments-blanks.conf`: earlier/later rules line 4 and 9; blank/comment lines remain counted; messages `before-MANGO/MANGO`, `after-mango/mango`.
- `continued.conf`: three-physical-line rule begins line 2, public message line **2** (not ending line 4); message `continued-MANGO/MANGO`.
- `crlf.conf`: actual CRLF bytes; rules lines 4 and 6; messages `crlf-MANGO/MANGO`, `crlf-mango/mango`.
- `rule-unit.conf`: starts blank, then comment, rules at lines 3 and 4. Default first, default last, defaults around, and both defaults after all retain those lines. Ordered messages `unit-MANGO/MANGO`, `unit-mango/mango`. Every load has its own fresh parser line origin; earlier unit lengths do NOT accumulate into later rule lines. Repeated origin strings do NOT identify one unique physical load unit.
- `no-trailing.conf`: ends without LF; separate following default accepted; message `no-trailing-MANGO/MANGO` line 2.
- Separate lowercase and trim units accepted, including repeated identical origin labels. Exact joined bytes in `duplicate-joined.conf` rejected; raw error reports line 3/column 46 and duplicate phase-1 default context. That is a parser error location, not a rule-message line; do not infer physical rule attribution from it.

## Reproduction

Within the provided reference image, unpack this archive anywhere (recommended `/tmp/t1745-native`); `cd` to that directory. All argv fixture paths are relative to this directory; do NOT use a product checkout as input/config.

```sh
python3 generate.py
c++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -o client > raw/build.stdout 2> raw/build.stderr
python3 run.py
python3 summarize.py > raw/summarize.stdout 2> raw/summarize.stderr
./client shared fixtures/minimal-rule.conf fixtures/lowercase.conf
```

Initial strict native build exit 0; 24 runner exits individually recorded in `commands.json`; summary assertions passed. Source and executable `client` both retained; rebuild for portability. `generate.py` retains exact fixture byte construction (not needed to execute the already preserved files); inputs never depend on Rust output. Both native origin modes load these same files, same order. Every accepted ruleset creates independent transactions in order MANGO, LYCHEE, GUAVA, MANGO with URI `/fruit?fruit=%20MANGO%20`, HTTP version `1.1`, connection `127.0.0.1:12345` → `127.0.0.1:80`. These are in-process synthetic values, no sockets or network traffic. No headers/body/responses, intervention calls, log files or external rules. Only pass/log fruit rules. `processURI` is called **URI, method, version**. RuleMessage callback uses public `RuleMessageLogProperty`; retained messages are read through `tx.m_rulesMessages` with public `m_rule.m_ruleId`, `m_message`, `m_data`, `getFileName()`, `getLineNumber()`. Callback and retained sequences both printed, including labels/line/source. No instrumentation or product code changes.

## Environment and provenance

`raw/environment.txt` contains only allowlisted OS/compiler/package versions, dependency/link paths, native build flags; no process environment/cache/credential dump. Runtime and pkg-config both v3.0.17. GCC C++ Debian 14.2.0-19, C++17, -Wall -Wextra -Werror, no extra defines. Native `/usr/local/include`, `/usr/local/lib/libmodsecurity.so.3`; source `/opt/modsecurity-3.0.17`.

Reference tar SHA256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; library SHA256 `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`. All 1,455 archived C/C++/lexer/parser source files match installed source tree (`check-source.py`, `raw/source-check.json`). Full archive comparison (`provenance.py`, `raw/provenance.json`) also records 14 differing generated `.deps/*.Plo` build metadata files; these are NOT source changes. Native was not rebuilt or modified. This is available local provenance, not an independently attested binary supply-chain proof.

Local public LICENSE is Apache-2.0 (`native-LICENSE`). Public shipped v3.0.17 release notes (`native-release-notes.txt`) contain fixed-advisory identifiers including GHSA-cxqf-vgrr-xxrv, GHSA-2vqc-36qp-ccmw, GHSA-jx3r-phvx-2jmj, GHSA-vmg8-j66p-vgvw, GHSA-5m93-4h75-3p2w, GHSA-qrch-pjfr-9g47, GHSA-4j47-8qcr-jf59, GHSA-5pww-8rfg-9crf. I inspected this offline public metadata and source provenance, not live advisory services; no exhaustive current-advisory claim and no reproduction of advisory behavior. No project dependency changes; cargo audit/deny optional and not run.

## Limits and handoff

Participating Designer evidence only, explicitly not independent. No Rust builds, tests, Clippy or formatting run; those remain author/reviewer scope. No recommendation that this proves repaired Rust correctness. No byte-range oracle (native public message exposes line/source, not source byte ranges). Lowercase/trim controls do not establish transformation order/multiplicity since these transformations commute/idempotently compose on the inputs. No claim about unsupported transformations, audit sinks, later phases, persistence, concurrency, rollback, or safety. Rust author should compare the EXACT archived physical files and ordered public message contexts; do not turn repeated origin strings into unit identity or normalize away line/source differences.
