# T-2089 participating-designer BEFORE measurements

Actual task base executed: `2b5fb9ce193b30f2aede5b42b18be0853830b2ea`.
This is measurement/design input, NOT independent verification or a production change.
Public source: PR #1014 full comment 7791964909, read with read_discussion,
next_offset=null. public-comment.md retains the complete body. Clients and the exact
22 inputs were extracted from its published fenced source, then freshly compiled.
New variants are generated separately by materialize.py. The historical 4 fixtures
retain their exact published labels (not fruit); all newly chosen labels are fruit.

## Measured results

Exact 22: 10 normalized agreements (7 accepts / 3 rejects), 12 native-accept /
Rust-reject. All 12 remain retained by case key below under parent
TERMINAL-TAG-LITERAL-001; case-key qualified IDs are evidence identities, not claims
that all observations share a root cause:

- TERMINAL-TAG-LITERAL-001/open-no-outer
- TERMINAL-TAG-LITERAL-001/bad-after-text
- TERMINAL-TAG-LITERAL-001/bare-cr
- TERMINAL-TAG-LITERAL-001/double-lf
- TERMINAL-TAG-LITERAL-001/crlf-blank
- TERMINAL-TAG-LITERAL-001/no-outer
- TERMINAL-TAG-LITERAL-001/text
- TERMINAL-TAG-LITERAL-001/space-text
- TERMINAL-TAG-LITERAL-001/min-cr
- TERMINAL-TAG-LITERAL-001/min-double-lf
- TERMINAL-TAG-LITERAL-001/min-crlf-blank
- TERMINAL-TAG-LITERAL-001/min-space-text

The assigned six ending cases preserve native terminal bytes exactly:
- bare-cr/min-cr: 6d616e676f22090d
- double-lf/min-double-lf: 6d616e676f22090a0a
- crlf-blank/min-crlf-blank: 6d616e676f2220090d0a0d0a
Missing-quote/text residuals are measured separately and NOT repaired/closed here.
No introduction history or root-cause equivalence is inferred.

28 added configurations cross seven exact physical tails (CR, CR CR, LF LF LF,
CRLF CRLF CRLF, LF CRLF, CRLF LF, CRLF CR) with open/closed tags and EOF/following
statement. All seven open EOF variants are native-accept/Rust-reject; native retains
mango + double quote + TAB + every tail byte. All seven open-next controls reject
on BOTH implementations. No concatenation into an accepted configuration occurred.
Closed variants retain mango only. Closed controls agree except:
- variant-cr-closed-next: native accepts both rules, Rust rejects;
- variant-cr-cr-closed-eof: native accepts one rule, Rust rejects;
- variant-cr-cr-closed-next: native accepts both rules, Rust rejects.
These three additional related observations have the corresponding case-key IDs
under TERMINAL-TAG-LITERAL-001; no claim that broad bare-CR statement support is
part of the implementation assignment. Single closed CR at EOF agrees.

Totals: 50 configurations, native accepts 40, Rust accepts 18, normalized agreements
28 (18 accepts, 10 rejects), 22 native-accept/Rust-reject. Every Rust-accepted
configuration matches ordered native COUNT/MSG/TAG projections at every phase.
summary.json lists per-case admission/equality/request-header tag bytes;
*.projection.json retains every normalized observation in order, including message
and data bytes. *.raw preserves all return values, parser errors and observations.

Native keeps IDs 208901 then 208902 for new following-statement closed controls;
messages pear/plum, data kiwi/lime, tags mango/peach. OPTIONS,GET,OPTIONS,POST each
use fresh transactions on reused rules. Request-header cumulative counts are
[1,0,1,0] at EOF and [2,0,2,0] when the following rule is accepted. Historical two-rule
fixtures retain earlier metadata and duplicate labels unchanged. These are retained
record snapshots, not extra event emissions. Tags are compared as exact hex bytes.

## Reproduction

Restore this source-only archive so its root is `/tmp/t2089-before`. In an authorized
repository containing the exact task-base commit:

```sh
git worktree add --detach /tmp/t2089-before/product 2b5fb9ce193b30f2aede5b42b18be0853830b2ea
cp /tmp/t2089-before/probe.rs /tmp/t2089-before/product/crates/modsec/examples/t2089_before.rs
bash /tmp/t2089-before/run.sh
python3 /tmp/t2089-before/project.py > /tmp/t2089-before/projection-check.log
```

run.sh materializes the physical fixtures from exact source JSON plus generator,
checks fixture hashes, compiles C++ using installed unmodified public v3.0.17, runs
it against `manifest`, then builds/runs Rust from source with an initially empty
`CARGO_TARGET_DIR=/tmp/t2089-before/clean-target`, `RUSTFLAGS=-D warnings`, `--locked`.
Delete only that target directory before replay if an empty-target rebuild is wanted.
Both programs read identical absolute paths under `/tmp/t2089-before/fixtures`.
No implicit final newline is added. No policy includes or outside input. Public
Rust Engine.load receives the exact ASCII file text; native RulesSet.loadFromUri
receives its physical path. This difference in API entry point is explicit.

Actual commands: run.sh, project.py; original-commands.sh is public historical
context, NOT the command used for this measurement. materialize-original.py is
historical context only; materialize.py is the actual generator. Do not execute
original-commands.sh to reproduce this task. Version allowlist in versions.txt;
Cargo.lock copied from exact baseline as Cargo.lock.baseline. No dependencies changed.
Supplied image: kon-modsec:swarm-v2. Installed configure prefix/static settings,
compiler/runtime versions and official archive hash are recorded. The native source
was not edited/rebuilt here; installed public library and newly built API client
were used. No instrumentation or intervention calls.

## Normalization, checks and limitations

Projection removes only FILE path headers, API-specific RETURN/URI_RETURN records
and exact ERROR wording. It retains admission, TX identity/method, stage, counts,
message indices, rule IDs, message/data bytes and ordered tag indices/bytes.
Rejected projection equality means same admission, NOT identical diagnostics.
No nondeterministic timestamps/IDs are emitted or collapsed.
Raw native phase return values are 1, Rust Ok(Continue); these are not equated as
integers. Silent native server callback; comparison uses retained public
Transaction.m_rulesMessages from rule_message.h, not external log destinations.
processURI order is URI, method, version, with version `1.1`.

Separate actual checks:
- C++ build: g++ -std=c++17 with pkg-config flags, exit 0.
- Rust clean-target example/library source build and execution: locked, warnings
  denied, exact baseline, exit 0. All 50 configurations actually read.
- Native execution: exit 0; all 50 read; runtime v3.0.17.
- Before/after physical fixture hashes: all 50 pass.
- Projection/KAT assertions: exit 0, exact matrix counts and all Rust accepted
  ordered projections match. projection-check.log retains per-case summary.
- Rust unit/integration tests, workspace tests, Clippy, formatting, coverage,
  official suites and CRS: NOT RUN in this measurement-only assignment.

No transaction traffic; calls only local synchronous public APIs. Empty request and
response bodies; synthetic URI /pear, method order OPTIONS/GET/OPTIONS/POST,
Host pear.invalid, loopback endpoint metadata, supplied response 200/HTTP/1.1.
Response 200 is input, NOT an intervention result. Status/intervention, captures,
persistent collections, unrelated rule types, Unicode, concurrency, callback/audit
file delivery and full grammar are not covered. No production edits, unsafe changes,
security research or network interaction. Finite benign comparison only; no broad
compatibility claim and no gap closure. AFTER measurements require author request
with a production checkpoint and were not run here.
