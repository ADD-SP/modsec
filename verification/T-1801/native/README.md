# T-1801 native measurements

42 fresh in-memory engine/ruleset fixtures, each reused for 18 independent synthetic GET transactions (756 total). v3.0.17 accepts all final fixtures. Public connection/URI/header-stage calls return 1 in all transactions. `summary.tsv` is derived from retained `raw.tsv` and checked by `summarize.py`; it is not a Rust comparison or independent verification.

## Reproduce

Use the provided kon-modsec:swarm-v2 reference environment. Extract this directory to `/tmp/t1801-native` (or supply its actual absolute path to the client). Required source archive SHA and installed library digest/components are in `environment.txt`.

```
cd /tmp/t1801-native
python3 generate.py  # optional: final generated fixtures already retained
 g++ -std=c++17 -Wall -Wextra client.cc $(pkg-config --cflags --libs modsecurity) -o client
./client /tmp/t1801-native > raw.tsv 2> stderr.txt
python3 summarize.py > assertions.txt
```

The executable reads only `inputs.tsv` and the exact named `fixtures/<fixture>.conf`. One fresh ModSecurity and RulesSet per fixture; reuse both for its complete contiguous input sequence. All transactions use `processConnection("127.0.0.1",12000,"127.0.0.1",8080)`, then `processURI("/fruit/<fixture>/<index>","GET","1.1")`; deterministic transaction ID `fruit-<fixture>-<index>`. No network sockets/traffic. Header `Host: fruit.invalid`, `X-Mode` from inputs. `-` denotes an omitted header, input bucket `empty` denotes an explicitly empty X-Bucket header. X-Write and X-Delete omitted for `-`; control writes also send X-Mark equal to the literal bucket token (`empty` for the empty-string bucket). X-Empty is ALWAYS omitted. Header order follows client.cc. Call only processRequestHeaders afterward; examine public tx.m_rulesMessages before destructor. No intervention queries, private collection APIs, instrumentation, bodies, clock manipulation, or persistence outside in-memory engine lifetime.

## Sequence and observations

Indices 0..3 independently inspect fresh apple/pear/plum/empty buckets; 4..7 write fruit values and persistent sibling marks. Index 8 executes the tested ordinary SecAction declarations then writes cherry to the selection. 9..12 inspect all four buckets separately. 13 repeats the same tested declarations, reads the persisted cherry and intentionally removes GLOBAL.value. 14..17 inspect all four independently again. GLOBAL.mark is never removed and identifies the selected bucket. GLOBAL:value exact-match rules and count rules distinguish actual absence from an empty log expansion. Separate TX:bucket count markers distinguish missing from present-empty values; `seeded` messages/counts verify prior same-transaction TX state before tested declarations.

In BOTH tested textual action orders, a MIXED ordinary SecAction's computed initcol selects the TX bucket AFTER the same declaration's ordinary setvar has assigned or removed it. This was measured, not inferred from textual order. Split declarations instead expose their declaration order: bind before assignment sees prior state, assignment before bind sees changed state. Prior apple -> pear is the strongest discriminator. Missing/empty selection is the valid empty-string bucket, distinct from an uninitialized GLOBAL selection. Repeated mixed and split rebinds select pear. Static apple/pear/empty and unbound controls are included. All selected writes remain cross-transaction visible until intentional removal; tested sibling fruit buckets and marks remain unchanged. No statement about all action kinds or blanket parity.

Literal empty setvar syntax was rejected in exploratory runs; final accepted empty assignments use `setvar:tx.bucket=%{REQUEST_HEADERS.X-Empty}` with omitted header. Final empty static control similarly uses a missing-header macro. The `initial-rejected-*` files preserve preliminary parser rejection logs only; their intermediate generated rule directories were superseded, so these logs are NOT reusable final-fixture evidence. The rejected count macro was replaced by ordinary rule count discriminators. Every final fixture and final client is retained exactly.

## Limitations, provenance, dependencies

Header-stage, pass/log, single-threaded, one local installed reference build, GLOBAL only. No expiry/clocks, session/identification, disk stores, alternate backends, remote/live inputs, original official tests, security policies, attacks or vulnerability tests. No production linking changes or Rust changes. This is participating-designer measurement, not an independent reviewer/Safety result. The author must run before/after Rust against these same physical fixtures, metadata and transaction order and establish the actual Rust gap. Exact TX missing/empty distinction is in count markers, not macro summary rendering. StdErr retains native server logging, normalized TSV omits timestamps/random fields and reads rule id/message/data in original list order.

Reference archive SHA matches mission Appendix A. Runtime identifies v3.0.17; installed config.log reports LMDB_FOUND=2 and LMDB_LDADD empty, and local source compile condition uses in-memory GLOBAL when WITH_LMDB is undefined. Observed fresh per-engine controls additionally guard isolation. Apache-2.0 reference license and local published CHANGES/SECURITY metadata reviewed; no new production dependency. Existing local v3.0.17 release notes identify fixed advisories; this is NOT a fresh online advisory database audit, nor were any advisory inputs exercised. No Rust dependency changes, cargo audit/deny, Clippy, Rust formatting or Rust test runs apply to this native-only scratch work. §6.4 project-authored unsafe reachability must be assessed by author against actual Rust diff; these measurements do not establish it or satisfy independent per-object Safety evidence.
