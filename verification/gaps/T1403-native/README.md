# T-1403 native participating measurement

Author-side paired evidence only; not independent review or Rust verification.
All clients/configs are scratch research only; no production libmodsecurity usage,
product changes, hooks, external targets, real corpus, or sensitive header data.

## Reproduce

Run `./run.sh` in this directory in the reference image. This compiles with C++17
and installed `pkg-config modsecurity` (3.0.17), then uses the unmodified installed
`/usr/local/lib/libmodsecurity.so.3`. `environment.txt` preserves compiler,
platform, dynamic dependencies, relevant explicit environment settings, and hashes.
The public source archive hash equals the mission reference. Public header
inspection confirms `processResponseHeaders(int, const std::string&)`,
`processLogging()`, and `m_rulesMessages`; retained message fields are read through
`rule_message.h`, not a nonexistent getLog API. No instrumentation was used.

Build: `c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native`
Run: `./native shared.conf >native.tsv 2>native.stderr`
Check: `python3 check.py`
Each command passed separately, and the complete script rerun passed.
No Rust build, test, Clippy, or formatting result is claimed by this measurement.

## Exact common configuration and ordered inputs

Use the physical `shared.conf` verbatim on both sides; SHA256:
`4d3c67a9065deed92ac7820847c9dfce8f153c773ed77b132f9671d297513b1c`.
It has 102 rules and four directives. `generate.py` records its construction.
Each of phases 1, 3, and 5 tests both keyed name collections with X-Fruit,
x-fruit, X-Color, X-Missing. A writer logs ordinary msg/logdata, assigns the
same expansion to TX.fruit, then an immediately later rule reads TX.fruit in
both msg and logdata. Direct @streq predicates include positive and negative
spelling checks and missing keys; t:none prevents transformation ambiguity.

Reuse one RulesSet across three fresh transactions in A/B/C order:

| Transaction | Request headers (ordered) | Response headers (ordered) |
| --- | --- | --- |
| A | X-Fruit: apple; x-Color: green | X-color: yellow; X-FRUIT: plum |
| B | X-Pear: pear | X-Pear: pear |
| C | X-Fruit: apple; x-Color: green | X-color: yellow; X-FRUIT: plum |

All use GET /fruit HTTP/1.1, local synthetic connection addresses, and response
200 HTTP/1.1. No response header is added before request-header processing.
Call connection, URI, request headers, request body, add response headers,
response headers, response body, logging in that order. No body data is added;
body inspection and audit-file output are disabled. Inspect retained messages
and intervention at p1, p3, and p5. Standard native server messages are preserved
in native.stderr; their generated IDs are not comparison keys.

## Actual observed results

Load accepted 102 rules. Every one of 21 lifecycle processing returns was 1.
All nine intervention observations were inactive, status 200, disruptive 0.

At phase 1, A/C request X-Fruit and x-fruit both expand to bytes `X-Fruit`
(hex `582d4672756974`); X-Color expands to `x-Color`
(hex `782d436f6c6f72`). Missing key expands empty. All response expansions
are empty, and no response direct predicate matches.

At phase 3 and phase 5, request expansions remain the same. Response X-Fruit
and x-fruit both expand to `X-FRUIT` (hex `582d4652554954`), and X-Color expands
to `X-color` (hex `582d636f6c6f72`). Thus key matching ignores ASCII case while
result bytes preserve the input header-name spelling. Values apple/green and
yellow/plum are NOT returned. X-Missing remains empty. Immediate TX readers
return exactly each writer's expansion, including empty overwrites of a
previous nonempty assignment. In B every tested key and TX readback is empty.
C exactly reproduces A after B, with no previous-transaction state leakage.

Direct predicates match only exact stored name spelling: A/C request matches
X-Fruit and x-Color, response matches X-FRUIT and X-color after phase 3. Case-
different predicate values do not match (unlike case-insensitive key lookup).
All missing-key direct predicates fail. Message order is configuration/rule-ID
order. Existing retained messages and logdata remain byte-identical prefixes
when later phases run; phase1 empty response messages are not retroactively
filled at phase3 or logging.

Retained snapshot counts are A=(18,38,58), B=(16,32,48), C=(18,38,58), in
p1/p3/p5 order. There are 324 snapshot message rows including repeated retained
prefixes and 164 actual logged matched messages (stderr). `native.tsv` stores
msg and logdata as hex, preserving exact bytes. `decoded.tsv` is a convenience
view. `check.py` asserts values, direct match validity, counts, ordering,
retained prefixes, returns/interventions, and fresh transaction reproduction.

## Source, license, advisories, and limits

`source-license-advisories.txt` records the installed official source's Apache
2.0 license, SECURITY.md, and published release notes including v3.0.17 GHSA
fix references. This is a local published-source/advisory check, not an online
advisory database scan or security test. No dependency was added or upgraded;
no Cargo.lock change, crate-age exception, cargo audit, or cargo deny is involved.

Only these ordinary synthetic ASCII names and values, one occurrence per key,
one shared ruleset and three transactions are measured. No claims about
non-ASCII names, duplicate-key concatenation, selectors/exclusions, value-only
macros, ARGS_NAMES, RESPONSE_BODY, body processors, persistence, malformed or
unknown macros, or complete compatibility. Preserve real unsupported macro
errors in Rust; this native run does not justify silencing any unknown.
The Rust author must run the exact shared config/input sequence and preserve
its own current revision, client, raw output, comparison, and permanent tests.

## Paired Rust observation (author run)

The permanent Rust client is `crates/modsec/tests/t1403_shared_config.rs`; it
includes this exact physical configuration via `include_str!`, constructs A/B/C
transactions in order, and asserts phase visibility, retained-message counts,
message bytes, logdata bytes, and fresh-transaction behavior. Its source is the
reproduction client (no archive binary/script was executed).

Command from repository root, locked stable configuration:
`cargo test -p modsec --test t1403_shared_config --locked`
Result at revision `cdf92586c68de2d78aaee600b088d00cabccd534` plus the new
Rust test change: 1 test passed. The raw harness output was: `running 1 test`;
`test paired_shared_native_configuration_a_b_c_order ... ok`;
`test result: ok. 1 passed; 0 failed`. Native raw bytes above agree with
Rust assertions: request key outputs `X-Fruit` (`58 2d 46 72 75 69 74`),
response outputs `X-FRUIT` (`58 2d 46 52 55 49 54`), missing outputs empty;
phase-1 retained counts A/B/C 18/16/18 and phase-3 counts 38/32/38. The Rust
test additionally validates corresponding UTF-8 ASCII bytes in public retained
message/logdata accessors. This is a paired targeted observation, not an
independent verification and does not claim full equivalence.
