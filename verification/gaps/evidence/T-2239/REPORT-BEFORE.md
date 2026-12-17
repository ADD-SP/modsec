# T-2239 participating Designer BEFORE

This is author-team evidence measured by agent-5297, NOT independent verification.
Endpoint: task workspace.base `7d86a62ff85ae688d389ff7f2fa8720cda1e6959`.
A clean local shared-object clone was detached to that exact commit in `/tmp/t2239/base`; no product file was edited. Public PR #1047 discussion was read in full, pages 0 and 20, through next_offset=null. `public-comment.txt` retains complete #7799398236. `cases/minimal-unbound.conf` is byte-for-byte the Apache fenced block from that public comment, with its original ending newline. It is not a replay of the unavailable #1039 original physical fixture.

## Method and commands

Both newly authored source clients read the SAME physical `cases/*.conf` and `inputs.tsv`, filtered by configuration. Each configuration starts a fresh process on both engines, avoiding native state carried across ruleset objects. Transactions WITHIN a configuration are ordered and reuse its ruleset. 7 accepted configurations, 37 transactions per engine. No network, intervention calls, instrumentation, production edits, corpus, official suites, or unsafe investigation. Only local ordinary fixed synthetic fruit pass/log rules.

Native uses installed unmodified pkg-config modsecurity 3.0.17 and reports runtime `ModSecurity v3.0.17 (Linux)`; the release archive digest matches Appendix A. The C++ client explicitly calls `processURI(uri, method, "1.1")`. Both use connection 127.0.0.1:12345 to 127.0.0.1:80, Host fruit.invalid, optional identical X-Bucket, HTTP/1.1, response status 200, empty bodies/response headers. Ordinary method and URI witnesses 974020/974021 check adapter arguments in extended cases. Rust uses typed Request and public `tx.messages()`; native uses public `tx.m_rulesMessages`. All requested connection/request/response/logging returns are recorded. Rule-message snapshots are cumulative after EACH phase; repeated rows are observations, not additional rule executions.

Reproduce from a clean product checkout at the endpoint:

```sh
# unpack this package as /tmp/t2239; source-only package does not include product checkout
# if /tmp/t2239/base is absent:
git clone --shared --no-checkout /path/to/modsec /tmp/t2239/base
git -C /tmp/t2239/base checkout --detach 7d86a62ff85ae688d389ff7f2fa8720cda1e6959
bash /tmp/t2239/run.sh before
python3 /tmp/t2239/assertions.py before
```

run.sh compiles C++17 with `$(pkg-config --cflags --libs modsecurity)` and runs `cargo build --locked --manifest-path /tmp/t2239/client/Cargo.toml`. `generate.py` documents authored inputs but must NOT be rerun for AFTER: preserved physical files are authoritative. The external client's Cargo.lock fixes its dependency graph; no product dependency was edited. Existing cache/default compilation may be reused; no uncached build claim.

## Actual findings

- Exact minimal public case: native and Rust log 963002=fig and count 963003. Native additionally logs direct positive 963004 and phase2 positive 963006; Rust logs neither. Neither logs negative-kiwi 963005. All phases complete. Three ordered fresh transactions reproduce this.
- Prepending ordinary binding `resource=fig-crate` makes all ordered normalized rows agree: 106 per engine. Altering member seed to pulp, fig to mango, kiwi to pear, and IDs to 973xxx reproduces the unbound omission (91 native versus 64 Rust rows), not hardcoded original labels.
- Sequence starts with genuinely absent pulp: count zero and empty macro on both. Native does NOT log the negated direct `!@streq plum` predicate; Rust does. POST writes plum, fresh GET retains plum; PUT changes to pear; later direct pear predicate and phase2 witness fire on native but are absent on Rust. Ordinary OPTIONS writes kiwi; macro/count observe the changed value but Rust direct kiwi predicate is absent.
- PATCH writes `%{TX.absent}` to pulp after a nonempty value: both count one and read empty. Native logs empty `@rx ^$` and negated plum, including fresh GET after the empty write. Rust logs negated plum but omits empty match. This is observably different from absent; no hidden storage representation is inferred.
- Selected lime-crate initially hides unbound pear (count zero/empty macro). OPTIONS writes kiwi into that selected bucket; selected GET logs kiwi direct and later predicate on BOTH. Fresh unselected GET returns pear, not kiwi, on both. Thus keyed/unbound ownership is observably separate. The wider selection configuration still differs on unbound/absent predicates, not a full configuration pass.
- Separate computed-empty control completes both but selected transaction reads plum/count-one on native versus empty/count-zero on Rust. Separate missing-TX control completes native but Rust phase1 returns State(MissingVariable("missing")) then PreviousExecutionFailed on later phases. These are explicitly NOT merged with the direct-predicate cause.

Normalized equality (all load/return/ordered snapshots): minimal-unbound 91/64 unequal; minimal-bound 106/106 equal; altered 91/64 unequal; sequence 445/386 unequal; selection 446/419 unequal; computed-empty 111/111 unequal; missing-tx 111/77 unequal. Equal row counts are not equality.

`assertions-before.json` separately records measured native-derived observable expectations: native 14/14, Rust 5/14. These assertion outcomes are not substituted for raw behavior comparison. See `comparison-before.json` for missing/extra normalized rows. All native requested phases returned 1; Rust completed except the selected missing-TX transaction.

## Raw, normalization, checks, limitations

`raw/native-before.tsv`, `raw/rust-before.tsv` retain actual ordered public observations/returns; native stderr preserves original existing error logs with synthetic values and nondeterministic transaction IDs. Normalization retains rule ID/message/logdata and full order at each transaction/phase, maps native return 1 and Rust Ok(Continue) to COMPLETE, and omits native-only processURI return rows (raw retained). No timestamp, address, or unique ID is part of normalized rule-message records; no transaction is merged. Exact engine wording in failure returns is preserved.

Build: native C++17 compilation passed; Rust external client `cargo build --locked` passed at the endpoint. Harness execution and sha256 input checks passed. No product test, Clippy, formatting, workspace, coverage, official/CRS/random, or Safety claim. Versions and narrowly allowlisted build variables are in versions-before.txt. No process-environment dump, credentials, executable, dependency cache, or unrelated host settings are included.

Harness development corrected (1) RuleMessage value-vs-pointer C++ access, (2) invalid parameter-less @streq empty witness to valid @rx ^$, and (3) native cross-configuration state retention by per-configuration fresh processes. Preliminary attempt outputs are NOT authoritative evidence and excluded from final source-only bundle. Final sources, shared inputs, hashes, and final execution are included.

Scope is public rule messages/returns, finite ordinary fruit values. No full audit-log, callback-log equivalence, expiry, deletion, restarts, storage backend variants, broad selector/macro behavior, or interventions assessed. Original #1039 fixture not claimed. Exact-checkpoint Rust AFTER is pending a concrete author request; original physical inputs remain in place for it.
