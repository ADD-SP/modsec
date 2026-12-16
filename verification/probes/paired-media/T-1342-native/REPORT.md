# T-1342 participating native measurement (not independent verification)

2026-12-15 UTC. Assigned measurement only; no repository edits, Rust changes, traffic, instrumentation, request-side changes or production linkage. Workspace observation base: b5a4023fa3a0713c116270df4b96aca50378e61e (not a PR head). Author agent-3241 agreed cap, fruit, media, headers and configurations before measurement. Rust observations belong to author, not this report.

## Reproduce

Extract this artifact into scratch, e.g. `/tmp/T-1342-native`. Run `./reproduce.sh`, then `python3 check-observations.py`. Requires provided image's g++, pkg-config and unchanged local ModSecurity v3.0.17. Client source and executable are included. Build: `g++ -std=c++17 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity)`. All builds and 11 final invocations exited 0. Assertion script passed 41 transaction observations (36 common matrix, 3 minimized, 2 isolation after-cases). These are sanity checks on measured output, not independent verification. No Rust build/test/Clippy/formatting executed by this measurement assignment.

Exact main invocation: `./native "$PWD/Reject.conf" "$PWD/inputs.tsv" each`; substitute `ProcessPartial.conf`, and modes `defer-p4` / `defer-p5`. Each mode uses fresh process, each TSV row fresh transaction, same immutable loaded rules within a run. `Reject.conf` SHA256 9cf2c0be2d0b3e8c98149bc2fcf906392d7a67a922f43a6f7583ad56efd142f7; `ProcessPartial.conf` fbcd8cc8296048fba7aa01b89dd22ebb2d66f03ba76d885e3fb9ccc70392516b; `inputs.tsv` e783e4c7c2a2ad04c41a5fce24764721e135b8d39adf84fef0db7acb01f426ab.

Public APIs only: processConnection with synthetic loopback labels (does not open sockets), processURI("/fruit","GET","1.1"), processRequestHeaders, processRequestBody, addResponseHeader Content-Type (TSV value) and Content-Length (actual byte length), processResponseHeaders(200,"HTTP/1.1"), single appendResponseBody (borrowed host fruit string), explicit processResponseBody, processLogging. Rule messages read publicly through tx.m_rulesMessages and rule_message.h (m_rule.m_ruleId, m_message, m_data). Snapshot shows managed getResponseBodyLength/getResponseBody and cumulative retained messages before any poll. Host string printed before/after. Getter-produced allocation released; source inspected read-only to confirm getter ownership. Intervention output initialized status=200, disruptive=0, pointers null on EVERY call; inactive status200 is merely untouched caller default, NOT evidence of an HTTP status transition. No updateStatusCode called.

## Raw measured results

Full stdout and stderr retained separately per action and mode. Raw timestamps/unique IDs not normalized. The normal server-log-callback-not-set warning contains the same synthetic pass/log marker messages; no external logs or effects configured.

| Selected text/plain | append return | managed at append and p4 | immediate intervention | explicit p4 return/marker |
|---|---:|---|---|---|
| Reject pear (4), cap5 | 1 | pear | inactive | 1 / pear |
| Reject peach (5), cap5 | 1 | peach | inactive | 1 / peach |
| Reject banana (6), cap5 | 1 | empty | active,403,disruptive1 | 1 / empty |
| ProcessPartial pear (4) | 1 | pear | inactive | 1 / pear |
| ProcessPartial peach (5) | 1 | peach | inactive | 1 / peach |
| ProcessPartial banana (6) | 0 | banan | inactive | 1 / banan |

For explicitly unselected application/octet-stream, all three lengths and both actions: append return1, empty managed body, inactive intervention, explicit p4 return1, NO phase4 marker. Phase3 marker still executes and phase5 marker executes; phase5 body data is empty. All phase5 returns1. For selected bodies, phase5 markers read the same retained value as phase4. Host fruit string is unchanged in every row: managed truncation/rejection is not mutation of host input.

`each` mode polls after every stage, twice consecutively. For Reject+selected+banana, first append poll is active403 and repeat is inactive with initialized status200. Later polls are inactive. This establishes consuming observation of intervention; append's integer1 is NOT evidence of no rejection.

`defer-p4` mode performs NO intervention poll until after explicit p4; `defer-p5` none until after logging. In the common marker-rule configs, neither delayed poll sees an active intervention, including selected over-cap Reject. Body and phase4 marker effects remain as above. This is not evidence that append was nonrejecting: the otherwise identical immediate-poll run observes its 403.

### Minimized evidence and limit on phase inference

`minimized-Reject.conf` is the first five directives of Reject.conf, with all phase marker rules removed; `minimized.tsv` is ONLY selected banana. All three modes append return1 and retain empty body. Immediate append poll observes403; first poll deferred after p4 OR after p5 also observes403. Repeated poll inactive. Hence explicit phase4 does NOT inherently clear rejection: observed loss depends on the marker-rule configuration. Do not infer status from phase, return integer, retained body or lack of later intervention. Public rule message evidence confirms actual phase4 execution in the common selected configuration, including after immediate rejection observation; client deliberately continues to measure subsequent behavior rather than acting as a connector that stops on reject.

`isolation.tsv` uses selected pear -> banana -> peach on fresh transactions sharing rules. Reject banana observation does not leak to following peach: append1 retained peach, no active intervention; ProcessPartial same isolation. Raw outputs included.

### Original fixture correction retained, not suppressed

Initial proposed fixtures included SecResponseBodyMimeTypesClear immediately before SecResponseBodyMimeType text/plain in SAME physical config. Both were mutually agreed before the issue was observed. Those native runs unexpectedly retained/limited BOTH media values at append and ran NO phase4 markers. Thus they did NOT establish selected/unselected controls. Initial exact configs, original client, build/raw stdout/stderr are retained under initial-clear/. Read-only native source review explains clear/merge interaction; no native changes made. Author and Driver were promptly notified, and agreed configs corrected by removing only MimeTypesClear. Corrected final outputs above have positively observed selected text/plain marker and absent unselected marker. Initial artifacts must not be substituted for corrected configs.

## Environment / source / license / advisory scope

`environment.txt` records uname, compiler, pkg-config flags/version, native runtime linkage, workspace SHA and native library SHA256. Runtime whoAmI reports ModSecurity v3.0.17 (Linux). `/usr/local/lib/libmodsecurity.so.3` used. Official archive SHA256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50 verified. `source-comparison.txt` confirms transaction.cc, rules_set.cc and public transaction/rule_message headers byte-identical to archive. No native source edits or instrumentation. Build provenance is the provided image; native-config-build.txt retains configure command and environment. ldd records optional runtime components (curl, GeoIP, xml2, Lua5.4, PCRE2, maxminddb, fuzzy, yajl); only simple local config/body operations used.

License: local official LICENSE is Apache-2.0; source headers agree. Known published advisory identifiers were checked in provided official CHANGES, with the v3.0.17 section retained in source-license-advisory.txt (including GHSA-vmg8-j66p-vgvw and other release-listed fixes). This is an OFFLINE release-notes check, not a fresh exhaustive advisory database audit; no external network used, no security testing undertaken. No new production dependency introduced, no Rust dependency changed; cargo audit/deny not run and not required.

## Limits

Participating design evidence, not independent Rust verification or safety evidence. Only synthetic ordinary ASCII fruit, cap5, On/AccessOn, single append after headers, two literal MIME types, 200 header status, fresh transactions. No streaming, detection-only, access-off, repeated submission, MIME variants, persistent collections, malformed inputs or other configuration claims. No statement that every rule evaluation consumes pending intervention; only actual marker-rule vs no-rule runs above. No claim that inactive intervention reports real response status. Native library build is preinstalled, not rebuilt in this assignment; source and runtime version checks documented. Production Rust API shape and semantics remain author's assignment.
