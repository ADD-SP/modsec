# T-943 native IP member macro observations

Participating design evidence, NOT independent verification or a Rust result.
Date: 2026-12-15. Baseline: unchanged local ModSecurity v3.0.17 public C++ API.
All transactions are benign offline synthetic fruit inputs. No connection stage,
sockets, server, traffic, instrumentation, source edits or repository edits.

## Reproduction

In kon-modsec:swarm-v2 (or the provided image with identical /usr/local v3.0.17):
extract this directory under /tmp; run: bash run.sh.
The script compiles client.cc using:
g++ -std=c++17 -Wall -Wextra client.cc $(pkg-config --cflags --libs modsecurity) -o client
and calls ./client fixtures/original.conf first, followed by the six named
diagnostic fixture files. Each executable invocation creates a fresh engine and
ruleset. Eight fresh transaction objects share that engine and ruleset. Fixture
generation is optional: python3 generate.py; exact fixtures suffice.

Inputs are the client.cc Input array, in order:
1. /read, no fruit, binding melon (missing member).
2. /read, melon, binding melon (write and read).
3. /read, no fruit, binding melon (fresh transaction, same engine).
4. /read, plum, binding plum (alternate binding).
5. /read, no fruit, binding plum.
6. /read, no fruit, binding pear (unused binding).
7. /seed, melon, binding melon (original expirevar path).
8. /read, no fruit, binding melon (immediate read; no deliberate sleep).
Each transaction uses processURI(uri, "GET", "1.1"), adds X-Fruit-Binding and,
when nonempty, X-Fruit-Key, then processRequestHeaders(). No processConnection
is called; no address or real identifier is supplied. X-Fruit-Binding is ignored
by the original/unbound configs. No logging phase is called.

## Exact original fixture vs variants

fixtures/original.conf preserves exactly the supplied #504 public-comment text,
including nolog and the expirevar action, without initcol or added rules.
The citation is supplied task report 7737192305 at
add545432e61540104f6ec9160f917688a248eba. I did not execute that Rust revision
or independently retrieve its historical run input. Therefore this evidence does
NOT establish that the historical reported run used the supplied fixture.

Original loads 3 rules, no parser error. All eight URI/header calls return 1,
no intervention, status remains initialized 200. All retained message lists are
empty. In particular, nolog does NOT provide a retained logdata observation.
No conclusion about the value of original rule 929003's unretained logdata may
be inferred merely from this empty list.

Variants are explicitly distinct, not replacements for the original:
- unbound-colon / unbound-dot: original read action changes nolog to log, adds
  static msg 'fruit-read', reads melon and plum with delimiters.
- bound-colon / bound-dot: same, plus a preceding SecAction
  initcol:ip=%{REQUEST_HEADERS:X-Fruit-Binding}.
- unbound-appended: preserves all original rules; appends log rule 929004,
  reading both colon and dotted melon macros in msg and logdata, plus plum.
- bound-appended: same appended probe with the explicit binding SecAction.

## Measured public results

All variants load without parser errors (3,3,4,4,4,5 rules respectively).
All eight processURI and processRequestHeaders results are 1; no intervention.
The /seed transaction has no retained message. Each /read has exactly one:
929003 for colon/dot variants, 929004 for appended variants.

Both %{IP:melon} and %{IP.melon} expand identically in the measured msg/logdata.
Missing members expand to empty strings, not errors. Present members expand to
ripe. Retained .m_message and .m_data were read directly from public
tx.m_rulesMessages (modsecurity/rule_message.h), with .m_rule.m_ruleId.

For colon/dot data 'melon=<...> plum=<...>', transaction results are:

| tx | Unbound melon,plum | Explicit bound melon,plum |
|---|---|---|
| 1 | empty,empty | empty,empty |
| 2 | ripe,empty | ripe,empty |
| 3 | ripe,empty | ripe,empty |
| 4 | ripe,ripe | empty,ripe |
| 5 | ripe,ripe | empty,ripe |
| 6 | ripe,ripe | empty,empty |
| 7 | no message | no message |
| 8 | ripe,ripe | ripe,empty |

Thus this build DOES allow unbound writes/reads and retains those values across
fresh transactions sharing the engine; do not assume unbound means absent.
Explicit binding separates the fruit keys. A new executable invocation starts
with missing values. Appended probes match these values and show colon/dot
agreement in retained message AND data. Raw error-log output likewise contains
the expanded values; no server log callback was installed, so stock fallback
logs appear interleaved with client output. The next line's leading '1' is the
header result, not a separate transaction.

## Evidence and limits

outcomes.txt is unmodified raw stdout/stderr, including generated synthetic
transaction IDs. outcomes-normalized.txt changes only each [unique_id "..."]
to [unique_id "<generated>"]; transaction numbers preserve distinct association.
retained-summary.txt extracts only config/load/retained lines without changing
values. environment.txt records compiler, pkg-config, runtime library hash,
linked dependencies and build flags. upstream-build-config.h records features.
The baseline archive hash matches Appendix A:
f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
No source instrumentation or native rebuild was performed; runtime whoAmI,
pkg-config, and the installed library identify v3.0.17.

First six transactions never select /seed, separating ordinary macro observations
from member expiry. Transactions 7/8 exercise only immediate readback; this report
makes NO claim about timed expiration, deadline boundaries, deletion, other
persistent backends, other phases, audit output, TX/GLOBAL compatibility, Rust
errors, or independent correctness. No public API collection internals are read.

Sources/license/advisories: upstream LICENSE is Apache-2.0; source archive is
the task-provided /opt official release, hash checked; upstream SECURITY.md and
build config are preserved. Published upstream GitHub security advisories were
retrieved as metadata only from
https://api.github.com/repos/owasp-modsecurity/ModSecurity/security-advisories
and saved in published-advisories.json (default first page, 30 entries; not an
exhaustive advisory audit). Several entries list 3.0.17 as affected. Nothing was
tested from those advisories; the frozen official version remains a research-only
compatibility baseline, not a production dependency. No Rust dependency changes
were made, and cargo audit/deny were not required or run.
