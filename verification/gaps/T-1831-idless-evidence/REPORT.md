# T-1831 participating native measurement (not independent verification)
2026-12-16. Native only; no Rust build, implementation, review or acceptance claim.
No repository edits. Local synthetic pass/log fruit fixtures; no interventions,
instrumentation, network test traffic, security testing or live requests.
Network use was solely public advisory metadata retrieval.

## Reproduce in a fresh reference-image scratch container
Extract this bundle to /tmp/idless (or any directory).
Run:
```sh
cd /tmp/idless
bash run.sh
python3 summarize.py
# Or one exact shared physical configuration/input pair:
./client configs/00-published-minimal.conf inputs.tsv
./client configs/10-new-nolog-p1.conf inputs.tsv
```
run.sh records the exact g++ command, then runs every physical config against
inputs.tsv. Do not separately regenerate configs for the Rust side: use these
same files and ordered input rows. make.py is provenance for initial 15 files;
the three 25/26/27 configs were subsequently written directly, and are canonical
as archived. No need to run make.py.

client.cc is the executable C++ public-API source; client is its compiled binary.
Final build: g++ -std=c++17 -Wall -Wextra -Werror client.cc -o client
$(pkg-config --cflags --libs modsecurity). Build passed; stdout/stderr empty.
Initial compile failed due to incorrectly qualifying namespace-level enum as
ModSecurity::RuleMessageLogProperty; corrected to RuleMessageLogProperty.
Original failed diagnostic is raw/attempt1-build.stderr. No engine changes.

## Provenance
Published source:
https://github.com/ADD-SP/modsec/pull/905#issuecomment-7773457818
Public original Rust observation applies to a3f251fad0f69b1009fe02ba5d1de755cd8cb15f,
not this assignment's moving main snapshot 8cec9a29573b787719676bcd42484e886b6f61c6.
00-published-minimal.conf preserves its three-line reduction verbatim:
```apache
SecRuleEngine On
SecAction "phase:1,pass,msg:'apricot-idless'"
SecDefaultAction "phase:1,pass,nolog"
```
Published native load=1/no messages, Rust missing-id load error. Newly measured
native agrees. The original public archive 369b3224-0a70-4098-8fa6-595af358ebb7
was inaccessible (download_artifact: artifact unavailable). Its four larger
idless files are NOT claimed reproduced verbatim. The four 10-new-* files here
are expressly NEW ordinary equivalent fruit variants, recovered from the public
description and designed for same-file Rust pairing by author agent-4371.
Do not replace or erase the original public archived evidence with these.

environment.txt records only allowlisted platform/version/linker paths,
reference tar SHA-256 and binary hashes. Installed pkg-config and whoAmI both
report v3.0.17. Official tar hash matches Appendix A. Comparing all original
src/headers .cc/.h/.ll/.yy files from that tar against installed source checked
483 files with zero differences (provenance/source-check.txt). No source editing
or instrumentation. Binary identity/linkage is recorded; no rebuild performed.
Native LICENSE is Apache-2.0, archived verbatim.
provenance/advisory.json and advisory.headers preserve the first ten public
upstream security-advisory metadata entries from:
https://api.github.com/repos/owasp-modsecurity/ModSecurity/security-advisories?per_page=10
Queried with curl -L --max-time 30 --silent --show-error -D
provenance/advisory.headers URL -o provenance/advisory.json.
This is a limited metadata check, not exhaustive advisory clearance, dependency
admission, or reproduction of any advisory. No Rust dependency changes.

## Measured outcomes
18 configs: 9 accepted and 9 rejected. Each accepted ruleset reused for four fresh
transactions GET /peach, POST /melon, GET /peach, POST /melon, X-Fruit matching
the URI label. 36 transactions, 180 phase calls. Every actual phase return=1.
No body bytes. Host fruit.invalid; response 200/text/plain. URI API ordering
is URI, method, version. No intervention API called or intervention testing.
Engine configured pass throughout.

- Published minimal accepts load=1 and produces no retained or host messages.
- SecAction absent ID and explicit id:0 each accept load=1; both expose numeric
  0 in retained m_rule.m_ruleId AND host callback RuleMessage and rendered log
  [id "0"]. This is native observed representation, not an invented identity.
- SecAction id (no operand), id: (empty operand), id:apple reject. Preserve
  grammar error distinction from absent ID and valid zero.
- Main SecRule absent ID and id:0 reject with "Rules must have an ID".
  Its malformed ID forms also reject. No relaxation for SecRule supported.
- log without msg accepts but emits no retained or host messages in this probe;
  nolog with msg likewise emits neither. msg:'' fixture rejects in this spelling.
- Four new matrices accept load=9, retaining every applicable idless occurrence
  independently with ID 0 alongside explicit IDs. No overwrite/dedup by ID.
  Final phase-local late log/nolog defaults govern early implicit declarations.
  Explicit log remains eligible; explicit nolog remains silent.
  apricot-later (864211) follows same final phase default. papaya-other has
  the opposite phase/default; messages appear in phase execution order, not
  simple config file order.
- TX ordered effects: first=fig; copy=first; first=lime. Reader 864212 records
  copy=fig;first=lime;silent=pear, proving silent idless declarations execute.
  Explicit-log idless apricot records copy=fig;first=lime.
  Phase-5 idless mango records copy=fig;first=lime.
- TX:start set only for /peach; phase-3 reader 864215 appears only on transactions
  1 and 3, never fresh /melon transactions 2 and 4. Repeats 1=3 and 2=4 checked.
- Every callback ID/msg/data event equals the new retained event stream in these
  fixtures, including phase/transaction/order. HOST is an actual public callback
  with RuleMessageLogProperty; HOST_RENDERED is public m.errorLog() rendering
  of that callback object, not a separate TextLogProperty callback observation.
  Raw rendered messages preserve unique IDs, location, references and wording.
  summary.json removes raw rendering, compares structured fields only, and does
  not merge distinct transaction associations.

Exact per-case outcome: raw/<config-name>.stdout and .stderr, summary.json.
HOST lines are synchronous during calls; RETAINED lines are newly appended
transaction.m_rulesMessages after each phase; PHASE records cumulative counts.
Compiler success and every fixture's stderr are preserved.

## Boundaries / author handoff
No Rust before/after results produced here: author must pair against these exact
physical files. No independent verification, §5.5 closure or broader parity claim.
Audit disabled except original minimal (default); no audit result measured.
No phase-4 rule present; default response body access off. No enabled-body,
body handling, persistent collection, concurrency, repeat-phase, callback
exception, additional metadata or source API equivalence claim.
This native participation is design evidence, not an independent review.
No project code changes or §6.4 inventory change made by this measurement.

Standing check guidance for author: track build, tests, Clippy and formatting
separately with exact command/revision/configuration/scope/outcome; a later
format failure does not invalidate earlier successful tests. Fix and rerun
format first, reuse unaffected valid results; retain all mandated independent
verification. Do not claim my native participation as independent verification.
