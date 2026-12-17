# T-2259 ByMsg-only scope correction AFTER

Author evidence measured by participating Designer agent-5339, NOT independent.
Requested and measured endpoint: 521d39455800ec99e3c750bf887cdf7beb22e6a1.
Previous measured endpoint: cdc5f37546c4a664975da0373c4e46ad89512a11.
Original BEFORE task workspace.base: d51f6b1e69ef31fa880991cc476f0ba2b0d32a51.

The entire production delta since the previous measurement is a single change
in compile.rs's tag_target_updates loop: restoring original variable spelling
for ByTag target additions. No ByMsg production delta. Previous evidence remains
applicable to its own exact endpoint; this report additionally measures the new
endpoint, rather than attributing older execution to a different commit.

## Results

24 unchanged ordinary fruit pass/log configurations, six transactions per
accepted configuration, five public phase snapshots per transaction. Native
accepts18/Rust19; 18 commonly accepted configurations yield540/540 equal ordered
message snapshots. All expected-message and API-specific phase-return assertions
pass. All48 raw TSV files (24 per engine, including load errors and returns)
are byte-for-byte identical to the previous measured endpoint's observations;
see endpoint-reuse-scoped.json. No observed endpoint behavior change in this
ByMsg scope. Prior normalization and public-example provenance remain applicable.

One disclosed load disagreement remains: upper-single, directive
`SECRULEUPDATETARGETBYMSG 'BeRrY' 'ARGS_GET:tray'`, Rust accepts and native rejects
expecting a variable at the single-quoted target. Passing message assertions do
not override this load difference. No full compatibility claim or ByTag test
claim is made. BEFORE and intermediate records retain original SHA provenance.

## Reproduction and preservation

After host reset restored source-only artifact9083b296-0364-4239-8c77-c874403e9fca;
no cross-turn inode continuity claimed. Verified every preserved inputs.sha256
entry without regeneration. Both clients read the same physical .conf and .tsv
paths this run, recorded in physical-scoped.txt. Fresh disposable source checkout
/tmp/t2259-scoped at exact requested endpoint. Primary checkout untouched/clean.

From extracted evidence directory:

```sh
sha256sum -c inputs.sha256
git -C /path/to/repository worktree add --detach /tmp/t2259-scoped 521d39455800ec99e3c750bf887cdf7beb22e6a1
bash run.sh /tmp/t2259-scoped scoped /tmp/t2259-scoped-bins
python3 compare.py scoped
```

Build: `RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example t2259_pairs`
PASS, dev profile, exact endpoint above, public client only; C++17
`-Wall -Wextra -Werror` plus pkg-config modsecurity PASS. Comparison run PASS as
report generation, not blanket compatibility. No product tests, formatting,
Clippy or coverage run. Native runtime/public interface v3.0.17; version/compiler/
archive-hash/platform allowlist in versions-scoped.txt. Raw ordered records and
build logs raw/scoped; normalized comparison-scoped.json; summary-scoped.json
separates assertions from behavioral comparison. No nondeterministic fields are
retained in selected message records; transaction, phase, message order, ID,
message and logdata associations preserved. Return conventions checked separately.
Rust tx.messages(), C++ tx.m_rulesMessages and processURI(uri,method,version).
No instrumentation, product edits, intervention calls, network traffic,
credentials, security tests, Safety work or broad suite execution. Source-only
archive contains clients, inputs, scripts, observations and reports, no binaries.
