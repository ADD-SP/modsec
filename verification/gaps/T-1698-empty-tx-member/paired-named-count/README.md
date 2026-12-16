# T-1698 same-file named-count prior/corrected pairing

This is participating author-side evidence, not independent verification. It is
an additive paired subset; it does not replace the original native whole-TX
enumeration/count measurements or the original bare-`&TX` Rust load-rejection
record in `../paired-bare-tx/`. Inputs are ordinary local fruit-labelled pass/log
examples only. No network, security testing, interventions, private helpers,
instrumentation, or production FFI/unsafe changes.

## Fixed subjects, sources and commands

The prior source endpoint is task base
`63cd645f76700a19b2e228406216653e611689d5`. The corrected endpoint is this PR
head `fdc47524654881a05e88724fb4d2bc13ae8b37fd`. `raw/revisions.txt` contains the
actual checked-out `git rev-parse HEAD` values. The Rust target directories were
separate: `/tmp/t1698-target-prior` and `/tmp/t1698-target-current`. Earlier
`fixed` outputs from the initial implementation are also retained; final results
are prefixed `current` and were rerun on the final implementation.

The same physical `.conf` files and `transactions.txt` under `fixtures/` were
opened by unchanged local public ModSecurity v3.0.17 and both Rust endpoints. Each
configuration is loaded once, then the three fresh transactions GET, POST, GET
`/fruit` HTTP/1.1 are processed in order. Native calls `processURI` then
`processRequestHeaders`; Rust request construction is the public equivalent and
has no separate `processURI` method. Both clients retain ordered rule ID, message,
and data. Native performs public TX exact-key / named-value reads; Rust performs
public `tx_get` and retains typed host errors.

The native source is `native.cpp`; build uses `c++ -std=c++17 -Wall -Wextra
-Werror` and the recorded `pkg-config --cflags --libs modsecurity` output.
`paired-bare-tx/t1698_pair.rs` is the exact temporary Rust public-API program.
`raw/commands.txt`, `raw/exit-status.txt`, `raw/fixture-sha256.txt`, allowlisted
environment, compiler output and all per-engine stdout/stderr preserve the run.
To rebuild native using the repository copies:

```sh
cd verification/gaps/T-1698-empty-tx-member/paired-named-count
c++ -std=c++17 -Wall -Wextra -Werror native.cpp $(pkg-config --cflags --libs modsecurity) -o native
for f in fixtures/*.conf; do n=$(basename "$f" .conf); ./native "$f" fixtures/transactions.txt >"raw/native-$n.stdout" 2>"raw/native-$n.stderr"; done
python3 check.py
```

For Rust, create detached worktrees at the exact endpoints above, copy
`../paired-bare-tx/t1698_pair.rs` to each worktree's
`crates/modsec/examples/t1698_pair.rs`, and run the seven commands recorded in
`raw/commands.txt` with the corresponding separate target directory. The original
paired source snapshots and lockfiles are preserved under `../paired-bare-tx/`.
`check.py` verifies all 21 corrected-vs-native ordered message triples and checks
the known prior empty-assignment failure, miss/hit behavior, and named/nonempty
controls. It does not suppress or normalize a failed command.

## Fixture compatibility boundary

The first same-file set used general `&TX` count and `TX` collection targets.
Unchanged native v3.0.17 loaded all of those files, while both Rust endpoints
rejected the count target at load; those Rust runtime outcomes were unavailable
and are retained in `../paired-bare-tx/`. An intermediate native variant switched
counts to `&TX:seed` / `&TX:fruit`, but Rust then rejected the unsupported whole
`TX` variable. For this paired subset, the shared fixtures replace bare `&TX`
counts with named counts and omit the unsupported whole-`TX` rule. All other
rules and the transaction file are retained. Prior native whole-TX counts and
whole-TX apple predicates remain in the original native evidence. Thus this
paired subset proves named key counts/readbacks and downstream behavior only; it
does not claim Rust whole-TX enumeration compatibility. The fixtures contain no
other collections or `MATCHED_VAR_NAME`.

## Observations and bounds

All seven final paired configurations load in both Rust versions and native. All
21 native URI/header calls return 1; all corrected Rust calls return
`Ok(Continue)`. `check.py` confirms corrected Rust and native retained messages
match exactly in order, ID, `msg`, and `data` for each transaction. Named counts
and fruit/seed readbacks match their measured meaning. The literal empty-member
assignment neither creates the `fruit` key nor interrupts following actions or
rules. A normal conditional `SecRule` misses on GET and hits on POST; the POST
empty assignment does not abort corrected processing. The final GET is a fresh
transaction. Nonempty `TX.fruit=apple` is the storage/control case.

Prior Rust on the same files reports `Err(State(InvalidName("")))` at the empty
assignment: the ordinary SecAction emits only its earlier message, and the
conditional POST hit likewise emits only the earlier message; conditional GET
misses continue as in native/corrected. Named and no-assignment controls match
corrected. Public host `tx_get("")` and `tx_get("TX.")` remain typed
`InvalidName("")` in both Rust versions, before and after processing; these are
not treated as absent storage. Native public lookup reports empty-key absence,
not an invalid-name error. Raw observations are retained without conflation.

The correction is implemented in the shared rule-assignment state path, not as
multiple evaluator skip/continue sites. It is enabled only in internal rule
context, only for literal `TX.` targets with a plain assignment, and only after
the RHS is expanded. Relative assignment behavior and public host validation
remain unchanged. Permanent tests exercise SecAction, conditional SecRule hit/miss,
matched collection-candidate replay, chain-member execution, typed invalid host
names, nonempty controls and fresh transactions.

The original public-comment minimal file loads on all three subjects and retains
ID 916980 `candidate` followed by ID 916981 `continued` on all three fresh
transactions only after the correction; prior fails before messages. The
original result and limits remain fully documented in the top-level gap README.
No coverage claim is made for dynamically expanded empty names, other assignment
forms, full Rust TX enumeration, persistence, concurrency, audit-file behavior,
or engine-wide compatibility. No dependencies or lockfiles changed. No product
unsafe or FFI objects were changed; the author assessed the local evaluator path,
with no identified §6.4 object impact.

This entire pairing was run by the author/participating Designer and is not
independent verification. Clean stable workspace build, tests, Clippy, formatting,
and tests exercised by this PR are recorded in the PR comment and task report,
separately from this ad hoc pairing.
