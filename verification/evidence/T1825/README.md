# T-1825 participating designer: actual native label measurements

## Identity and scope
Measured by agent-4359; participating design evidence, NOT independent verification or Rust testing. Public origin: ADD-SP/modsec PR #901 comment #7773216061, tested integrated Rust version there bc276b674a61fc0e181fde87e66ad4cba6900965. Native measurement only here: installed unchanged ModSecurity v3.0.17 public C++ API, reference source archive hash verified (environment.txt). No repository edits, instrumentation, security scenarios, traffic, real corpora, intervention rules or binaries in this artifact. Fixtures are benign offline fruit labels. All code added here is a consumer outside the project.

## Reproduce
In the prescribed image, extract this directory to any scratch path, then `sh run.sh`. The exact common input is `fixtures/cases.tsv`; each invocation uses one `fixtures/*.conf` as its first argument, same TSV second. Example:

```
c++ -std=c++17 -Wall -Wextra -Werror client.cpp $(pkg-config --cflags --libs modsecurity) -Wl,-rpath,/usr/local/lib -o /tmp/t1825-native-client
/tmp/t1825-native-client fixtures/equivalent-pattern.conf fixtures/cases.tsv >out.stdout 2>out.stderr
```

The original run compiled `/tmp/t1825-native/evidence/client.cpp` to `/tmp/t1825-native/client`, working directory `/tmp/t1825-native/evidence`; then iterated `fixtures/*.conf` with that client and `fixtures/cases.tsv`. Build, per-config execution, and normalization outcomes are separate: C++ build passed; 6 runs exit0; final normalization/assertions passed. No Cargo build/test, Clippy, formatting, Miri or sanitizer result is claimed.

Only versions, explicit build flags, architecture, source/library paths/hashes and selected configured libraries are collected; no process environment dump. No source/dependency changes or Rust release-age admissions.

## Provenance and exactness
`public-comment-7773216061.md` is the original public evidence text. `published-{values,names}-pattern.conf` reproduces its three-line pattern declarations, IDs, actions and message strings verbatim. `published-*-exact.conf` changes only the selector to literal X-Note: new explicit counterparts, not separately published originals. TSV and `equivalent-{exact,pattern}.conf` are NEW EQUIVALENT inputs using the same PATCH URI, Host, fruit values and timing described publicly, not recovered original archived bytes. The prior artifact 63ddee18-268c-4df7-8196-49de8dc6d916 was unavailable (download returned `artifact unavailable`). Thus no false claim of identical original artifact bytes. The six physical config files and single TSV can be transferred unchanged to Rust for paired work.

## Calls and observations
One ruleset loaded per config, then 10 TSV rows repeated twice in order =20 fresh transactions/config. Each transaction calls processConnection with inert loopback labels (API data only, no socket), processURI("/orchard/quince","PATCH","1.1"), addRequestHeader Host; optional pre-phase response header additions in row order; processRequestHeaders; optional between-phase additions; processRequestBody; processResponseHeaders(200,"HTTP/1.1"). No phase runs between individual header additions. No logging/response-body phase is evaluated. All setup/add/phase return integers actually equal1. That integer is NOT an intervention/status result; no intervention API was used or equivalence inferred from phase integers.

At each phase snapshot client reads public retained tx.m_rulesMessages (m_rule.m_ruleId, m_message, m_data) cumulatively and TX values via tx.m_collections.m_tx_collection->resolveFirst. Raw stdout hex encodes message/data/TX bytes without loss (empty hex with present differs from missing). Raw stderr retains native existing warning logs. CASE lines map native ID to repeat/case; normalization omits only nondeterministic ID and decodes hex. It retains every snapshot's phase integer, cumulative message ID/text/data order and all 15 TX presence/value pairs. No timestamps/IDs merge across transactions.

## Actual results
6 configs x20 transactions x3 phases =360 snapshots. All load. Both repetitions agree exactly after repeat-index removal.

* The two published pattern configs produce exactly the same retained IDs/messages/data as their literal counterparts. Before-phase attachment gives IDs790001,790002,790003 cumulatively at p1,p2,p3. Between-phase attachment gives no p1 label, then 790002 and790003. Never attached/fresh-final gives none. Empty X-Note still matches @rx .*; negative fruit still matches that permissive operator. Names and values both work.
* New equivalent controls make literal name, quince, lychee and empty predicates observable as retained messages and actual TX bytes. Positive single headers set quince and X-Note snapshots; duplicate headers separately match both quince and lychee predicates. Empty sets present-empty TX.empty_pN, unlike missing. Negative durian still sets value=durian/name=X-Note, but neither quince/lychee nor empty. Before/after timing is respected; p1 TX.quince_p1 remains at p2/p3 only when attached before p1. Fresh transactions have no TX state from preceding transactions.
* IMPORTANT: not all exact/pattern metadata are equal natively. For duplicate row [X-Note=quince,Content-Type=persimmon,X-Note=lychee], permissive value predicate @rx .* yields exact TX.value_pN/logdata **quince**, but pattern yields **lychee**. Pre-attachment exhibits this at p1/p2/p3; between-attachment at p2/p3. Explicit @streq quince and @streq lychee each match on both configs. This measured ordinary ordering distinction must be retained, not normalized away. `normalize.stdout` lists final phase TX details.

## Assertions and setup correction
`normalize.py` verifies 60 snapshots/config, all calls1, two repetitions equal, both published pairs identical, expected published timing IDs, and equivalent name/quince/lychee/empty/value/fresh TX values. Initial normalization incorrectly assumed complete equivalent pair equality; it failed on duplicate value metadata. Raw outcomes were not changed. Final assertions explicitly preserve the actual quince-vs-lychee distinction. `setup-history.txt` retains that correction. No product failure or broad semantic diagnosis is inferred from an incorrect initial assertion.

## Sources, licenses, advisories and limitations
Reference provenance/license checked locally: mandated tar SHA256, installed pkg-config/runtime3.0.17, installed library hash, local source LICENSE (Apache-2.0, copied) and local CHANGES excerpts retained. Original public comment reports advisory GHSA-qf32-9h56-9jp3 affecting <=3.0.17 with3.0.18 patched. That published advisory information is acknowledged, not independently fetched/reproduced here; no network interaction is permitted in this assignment. v3.0.17 is the mandated reference, NOT claimed advisory-clean. No security behavior was evaluated.

This is finite native measurement for normal labels only, not independent verification, acceptance, Gap closure or comprehensive compatibility. No Rust outcomes measured here. Adjacent count/@rx declaration discrepancy is separately reported by original public comment; not tested or altered here. No error-declaration matrix is claimed. There is no public empty collection attachment analogous to a Rust empty slice: native never-attached/missing has no additions; whole attached-empty host distinction is unmeasured. No reattachment/error ordering, case variants, byte extremes, status/protocol semantics, counts, phase4/5, concurrency, unsafe clearance or full audit/error-log equivalence. Direct TX resolves only named keys created by these rules, not arbitrary collection serialization. Source tree was not instrumented or modified.
