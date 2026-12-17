# T2148 combined BEFORE/AFTER participating-author evidence

This is author evidence from the participating Engineering Designer, NOT independent verification. No product modifications or implementation commits. Scope and reconstructed public-observation provenance in REPORT.md still apply; its future-tense preservation statement is superseded below.

## Actual endpoints and result

Clean disposable source checkouts: BEFORE `8add7255a0cc919a39e4868d66d2e26d39859593` (actual task workspace.base), AFTER requested production checkpoint `06d1aa7caaf3c9e5475767a4080b77fe71f21c0f`. Build scripts record exact revisions and source-build both public clients. Installed unmodified public v3.0.17 compiled via pkg-config, no instrumentation or reference rebuild.

Same 24 configurations x 16 transactions (384 paired observations per revision; 360 distinct configuration/input pairs): BEFORE **240/384** ordered-message agreements, AFTER **384/384**. Event counts agree in all pairs on both revisions. Core non-multiMatch128/128 remains unchanged; core multiMatch improves56/128 to128/128. Extra transformation controls improve56/128 to128/128. All144 differing BEFORE records now agree; no new differences in this finite measured scope.

For `/basket?harvest=Guava&harvest=Lime`, multiMatch+lowercase+capture, native and AFTER ordered rule214801 values are `Lime,lime,Guava,guava`, final TX.0/1=`guava`. BEFORE was `Guava,guava,Lime,lime`, final=`lime`. AFTER also matches each event's sequential n/path/RHS-dependent pairs and capture logdata, followed by phase1/2/5 witnesses214811/214812/214815 retaining the same final state. Changed orchard/Apricot/Melon controls, same-key physical identical duplicates, URI mixed repeats, lowercase/no-lowercase, capture/no-capture, no-multiMatch, unchanged rounds and alternate-success controls all match their actual native records.

Compatibility projection is ordered `(rule_id,message,logdata)`, not sorted or deduplicated. Public retained messages are native tx.m_rulesMessages and Rust tx.messages(). Raw native phases and both API stage returns are retained separately. Rust public RuleMessage has no phase; do not claim field-by-field phase equality. Witness IDs identify declared phases. Final native captures are public witness logdata, Rust additionally uses public TX readback. Existing report documents method/version arguments and API return differences.

Assertions are separate: one public-order assertion intentionally fails on BEFORE Rust; all three other public-order checks pass. All1536 phase witness checks,768 direct Rust TX checks,1024 sequential multiMatch RHS checks pass. Those self-consistency passes do NOT count as compatibility when BEFORE ordered records differ.

## Physical preservation limitation and resolution

The turn reset removed the earlier /tmp directory despite its intended preservation. Original BEFORE source-only archive `af12371b-e4cc-4703-898d-f4e63063175d` was restored after SHA256 verification (`041b2c0901074242c0258ae9c2e873d53c4ccd5d30184e5f2f4f07eaa7edaaba`). This is byte-exact restoration, NOT continuous inode preservation across turns. Original fixture hashes remain authoritative and unchanged. No fabricated claim of historical physical continuity.

To remove ambiguity, BOTH BEFORE and native were freshly source-built and rerun in this turn alongside AFTER, using the exact same restored physical rule/input files. New native/before/after device+inode+SHA snapshots must agree. Original records are preserved in results/native-before and results/before-original. All24 new native raw outputs and all24 new BEFORE raw outputs are byte-identical to their original saved counterparts. Thus original finding and current full pairing are both retained. Future resets can restore identical bytes but cannot guarantee historical inode continuity; archive is the durable source of record.

## Reproduce

Extract to `/tmp` (fixture-only diagnostic screening expects `/tmp/T2148-pairs`). With source repository objects for both commits:

```sh
git clone --no-hardlinks /path/to/repo /tmp/T2148-repro-before
git -C /tmp/T2148-repro-before checkout --detach 8add7255a0cc919a39e4868d66d2e26d39859593
git clone --no-hardlinks /path/to/repo /tmp/T2148-repro-after
git -C /tmp/T2148-repro-after checkout --detach 06d1aa7caaf3c9e5475767a4080b77fe71f21c0f
bash /tmp/T2148-pairs/source/reproduce-paired.sh /tmp/T2148-repro-before /tmp/T2148-repro-after
```

Build: locked modsec library with `RUSTC_WRAPPER= RUSTFLAGS='-D warnings'` and standalone public Rust client `rustc --edition=2024 -D warnings` PASS separately on both exact revisions. C++17 public client with `-Wall -Wextra` and pkg-config modsecurity PASS. Execution of all fixed observations PASS. Source-only build/run logs included. No test suites, Clippy or formatting checks run, no safety work. No network traffic, interventions, corpus, credentials, instrumentation, policy tests or security research. Allowlisted toolchain/platform/library versions and explicit build settings only, in environment*.txt.

Raw and decoded ordered records, IDs/phase witnesses/logdata/TX, native diagnostic logs with one-to-one normalized transaction IDs and maps, actual assertion results, clients, shared physical fixture bytes, commands and limitations included. Excludes compiled tools, Cargo targets, source checkouts and process environments. Existing finite-scope and optional-feature limitations remain; no full compatibility claim.
