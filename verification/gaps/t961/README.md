# T-961 native measurements (participating designer, not independent verification)

## Provenance and scope
Measured in an isolated scratch container, 2026-12-15 UTC, using the supplied
/opt/modsecurity-3.0.17 build and /usr/local public C++ API, without modifying
upstream or repository files. Only synthetic local fruit-label rules and local
transaction objects; no HTTP client/server or traffic, instrumentation, security
testing, numeric extremes or third-party artifacts.

Public source: ADD-SP/modsec PR #526 comments 7740141499 and 7740231807.
The latter's code block is actually 985 bytes: fruit= quince has one extra space.
Removing that space produces original.rules, exactly 984 bytes, SHA-256
8a8b5ba6f79878856aafe4171a4c375cd63fcd0edbee688ada552e7afff9e7b7.
transcribed.rules preserves the 985-byte public block (SHA-256
c97782b81ead72e44b939de587c14e0a9c09cfe60611a232167a7a0109b819dd).
Both files produced the same observed outcomes.

The official tar SHA-256 matches Appendix A. 487 archived source/header files
under src/ and headers/ (.cc/.h/.hh/.ll/.yy) were byte-compared against the supplied
build tree: no mismatch or missing file. The installed shared library is
byte-identical to the build-tree library (hash in provenance.txt).
This is not a fresh rebuild or a claim about every generated/third-party file.
Runtime whoAmI and pkg-config both identify 3.0.17. environment.txt records
compiler, loader dependencies and relevant environment; upstream-config.log
records original configuration and feature checks. No production dependency
or Rust crate change. Apache-2.0 license and source SECURITY policy checked.
Known published advisories were checked through the bundled official CHANGES,
whose relevant release excerpts are retained in provenance.txt; no online
advisory freshness or comprehensive vulnerability-free claim is made.

## Reproduce
Extract this archive to /tmp/t961-native in the supplied kon-modsec:swarm-v2
environment. The complete config is each .rules file itself: no Include,
SecDefaultAction, request headers or request body supplied.
Run:
```sh
cd /tmp/t961-native
g++ -std=c++17 -Wall -Wextra native.cpp $(pkg-config --cflags --libs modsecurity) -o native
./native original.rules
./native transcribed.rules
./native minimal.rules
./native nonmatch.rules
for f in stored-*.rules numeric-*.rules nonnumeric-*.rules operand-*.rules same-phase.rules repeated-assignment.rules; do ./native "$f"; done
```
Each invocation loads its complete file once, then creates five independent
transactions, in order GET /fruit, POST /fruit, PUT /fruit, HEAD /typed,
DELETE /negative-control. Each calls processConnection(local loopback addresses),
processURI(uri, method, "1.1"), processRequestHeaders, processRequestBody, then
intervention. These API arguments do not open a connection.
The client reports all call returns, final intervention/status and retained
public tx.m_rulesMessages via rule_message.h (rule.m_ruleId, m_message, m_data).
It uses no native TX-internal reads. There is no nondeterministic-data
normalization: raw outputs retained verbatim in corresponding .out files.
An initial client compile needed a namespace qualification correction for
modsecurity::ModSecurityIntervention; the final source compiles cleanly.

## Actual observations
Every transaction call returned 1. Original and transcription loaded 12 rules
and had empty parser errors. In both, GET and POST continued with no messages;
PUT intervened status453 with 94823:decimal-prefix:; HEAD intervened status454
with 94833:typed-control:; DELETE continued with no messages.
This reproduces the public native observation rather than assuming the public
Rust output is a new measurement; Rust is assigned to the author.

minimal.rules loads 3 rules: initialize fruit=12pear; conditional PUT fruit=+2;
phase2 @streq14 denies453/message94823 decimal-prefix.
PUT matches; the other four methods do not. nonmatch.rules changes only the
expected value to 15: all five do not match or intervene, no messages.

Additional retained controls (each PUT matches deny453/message94823, all other
methods do not match, all data fields empty):
| File stem | Stored | Operand | Ensuing exact-match value |
|---|---|---|---|
|stored-prefix-plus|12pear|+2|14|
|stored-prefix-minus|12pear|-2|10|
|stored-prefix-macro-plus|12pear|+%{TX.step}, step=2|14|
|stored-prefix-macro-minus|12pear|-%{TX.step}, step=2|10|
|numeric-plus|5|+2|7|
|numeric-minus|5|-2|3|
|nonnumeric-plus|plum|+2|2|
|nonnumeric-minus|plum|-2|-2|
|operand-prefix|12pear|+2pears|14|
|operand-nonnumeric|12pear|+pears|12|

same-phase.rules moves only the final exact-match rule from phase2 to phase1;
it still matches only PUT with the same status/message. repeated-assignment.rules
prepends unconditional fruit=quince then fruit=plum before fruit=12pear;
it still matches only PUT with the same status/message (load5).
Thus the reduced stored-prefix observation does not require a phase transition
or earlier repeated unconditional assignments; those original rules cannot be
ignored when interpreting why GET/POST have no final match.

## Limits
Evidence is only the public load results, return values, interventions and
retained messages for these ordinary finite fixtures. Exact-match checks
observe the resulting string indirectly, not internal numeric representation
or implementation order. No implementation root-cause claim beyond these
controlled observations. No broad syntax/member-name, error-path, response,
persistence, log-sink/audit, concurrency or complete-compatibility conclusion.
This is author-side design assistance, not an independent acceptance result.
