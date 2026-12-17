# T-2259 participating Designer BEFORE evidence

Author-side evidence, **not independent verification**. Measured by agent-5339.

## Endpoint and scope

Task `workspace.base` and actual fresh detached source worktree endpoint both:
`d51f6b1e69ef31fa880991cc476f0ba2b0d32a51`.
No product source or test edits. The source-built Rust consumer is inserted only in
an external disposable worktree. Installed `/usr/local` v3.0.17 is used through
pkg-config; runtime `whoAmI()` is in each native stderr. No native modification or
instrumentation. No network transaction, intervention API or security testing.

24 finite synthetic configurations, each a single shared physical rule file and
one shared transaction TSV read directly by BOTH consumers. Six ordered fresh
transactions per accepted configuration share the loaded rules: added-only hit,
miss, both hits, reversed query order, original-only hit, fresh miss after hits.
Five phase snapshots per transaction, retaining ordered rule IDs, messages and
expanded logdata. `TX.hits`, saved matched name and cumulative trace are witnessed
by later rules; these are public log observations, not inspection of native private
storage. Rust `messages()` and native `m_rulesMessages` are read directly.

GET HTTP/1.1, Host localhost, empty bodies, response200 HTTP/1.1 with Content-Type
text/plain, loopback endpoints (no sockets). Native calls
`processURI(uri, method, "1.1")`; method-control messages confirm method observation.
Response200 is supplied configuration, not measured intervention status. Request
body access On, audit Off. Public-reconstruction fixtures also enable response
body access; other fixtures leave default response body access (empty input).

## Actual outcome versus assertions

- Native accepts18, rejects6. Rust accepts5, rejects19.
- 13 load discrepancies: plain named targets and native ASCII keyword case,
  including mixtures and public residuals; see `summary-before.json`.
- Five common accepts × six transactions × five snapshots = **150 paired ordered
  message snapshots agree**. Matching load rejection in six cases is also recorded.
- Native accepts18 ×30 =540 phase snapshots; Rust accepts5 ×30 =150.
  Independent expected-value assertions on all **690** observed snapshots pass.
  These assertions are separate from pairwise equality.
- Exact message spelling is case-sensitive (`BeRrY` vs `berry`); changed message
  spelling and other target name preserve original positives without adding the
  intended target. By contrast native named query key matching accepts `TRAY`
  for incoming `tray`, reporting actual `ARGS_GET:tray`. The initial hypothesis
  that query-key case would miss was disproved and the expectation corrected;
  no product or input was changed to make that assertion pass.
- Single-quoted target is rejected by both, as are missing message, missing
  target (canonical/lower keyword), unknown target, extra operand. Raw errors
  retain actual engine wording/path. Rust error typing is not inferred from these
  display strings; typed assertions belong to implementer's regression tests.
- Accepted altered-label examples observe count1 for added-only, count2 for both
  hits, and count0 for misses. Trace order original then added survives reversed
  query order; later phase2+ readback remains stable. Fresh miss has no prior TX
  leakage. This is observed public effect order, not an internal execution proof.

## Public provenance

Read all five full #1078 discussion bodies through `next_offset=null`. Relevant
public comment7800172837 is retained verbatim. `public-extraction.json` documents
exact fence SHA256 and inline residual lines checked against that full body.
Three `public-exact-*` fixtures retain the published directive bytes, kumquat
operator, seed/basket labels, 82400–82406 rule IDs and the explicitly published
positive/negative URI strings. They reconstruct facts NOT specified there (full
historical rules, witness labels, chosen storage name, unspecified URI values).
No original complete historical fixture bytes were in that comment; no claim of
historical full-file hash or original inode continuity. Other `public-*` fixtures
reuse just exact directive lines with new ordinary apricot rules and IDs83500+;
they are not claimed as the full public example. Current comparison input hashes
and physical-file identities are recorded separately.

## Reproduction

From a repository containing the exact commit, extract this source-only directory:

```sh
git worktree add --detach /tmp/t2259-repro d51f6b1e69ef31fa880991cc476f0ba2b0d32a51
bash run.sh /tmp/t2259-repro reproduced-before /tmp/t2259-repro-bin
python3 compare.py reproduced-before
```

`run.sh` compiles with `RUSTFLAGS='-D warnings' cargo build --locked -p modsec
--example t2259_pairs` and `g++ -std=c++17 -Wall -Wextra -Werror` with installed
`pkg-config --cflags --libs modsecurity`, then directly reads preserved fixture
files. Do NOT call `generate.py` or `public-examples.py` when repeating AFTER:
actual files must remain unchanged. Those scripts document initial construction;
`metadata.json` and the checked-in fixture files are authoritative (two additional
controls were added directly after initial generation).

Raw LOAD, SETUP, RETURN, MSG records are in `raw/before/`. `comparison-before.json`
retains observed ordered semantic records and comparisons; `summary-before.json`
is compact. Normalization selects MSG fields (transaction ID, phase, ordinal,
rule ID, message, expanded logdata) without changing content. IDs are fixed input
labels, not native random transaction IDs. Return values remain raw and separate:
native1 and Rust `Ok(Continue)` are not asserted as equal raw representations.
No timestamps/addresses/random IDs are collected in message records.

## Build/check records and limitations

Locked Rust consumer build at exact base: PASS (`raw/before/rust-build.txt`).
C++ consumer build: PASS (`native-build.txt`), with runtime3.0.17.
Expected-value assertion evaluation: PASS. Build and assertion commands are
separate. No production tests, Clippy, formatting, workspace/official suites,
coverage, Safety, fuzz/random or acceptance result is claimed by this measurement.
The author owns production edits and regression tests.

`versions.txt` allowlists only compiler/tool versions, pkg-config flags, uname
OS/architecture and AppendixA source archive hash. No full environment, credentials
or cache settings collected. Installed native runtime is reused, not rebuilt or
byte-certified; optional-feature inventory partial. Cargo build reused available
artifacts and locked dependencies, not a pristine dependency/cache reproduction.
Audit/error sinks, scalar TX original addition, ByTag, suffix syntax, other
directives, arbitrary grammar, persistence, concurrency, chains and nonempty bodies
are out of scope. No compatibility or acceptance claim beyond these records.
