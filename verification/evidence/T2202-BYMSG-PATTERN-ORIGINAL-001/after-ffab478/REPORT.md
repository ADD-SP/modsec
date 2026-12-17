# Published-head AFTER author comparison

Measured by participating Designer agent-5211; NOT independent review. Requested and measured PR #1070 head: `ffab478675bb27d64c84081101bda8160f84997b`. read_pr confirmed that head before measurement. Disposable source clone printed that exact endpoint. The primary product checkout was not modified. Historical BEFORE remains actual task fork `7f4af0d951bcc483472c7a8b067d15ef70ee73d9`; previous production AFTER `48f4ae8f652f1acb391c32df4307bd40d81a1b6e` retained separately, not relabeled.

Source-built clients, six unchanged rulesets, 42 fresh transactions per engine. Installed unmodified v3.0.17, native first per fixture, public m_rulesMessages and processURI; Rust public tx.messages(). All 12 executions exited 0 and accepted rules. `after-ffab478` retains actual ordered raw/OBS streams, commands, and path/device/inode/SHA256 identity checks. `exact-comparison.json` verifies all 12 ordered OBS streams are individually identical to the previous production AFTER. Public target_addition passes (10/10 rows); target_noaddition and literal controls pass. Original-only and fresh-original matches are restored, later TX hit counts and both-order added-candidate effects agree.

Full metadata equality still FAILS for altered_addition (13/13 rows) and altered_noaddition (12/12 rows). In altered_addition transactions 2 and 7, rule 220241 emits native `ARGS_GET:crate_37|PAPAYA` versus Rust `ARGS_GET:/^crate_/|PAPAYA`; later rule 220242 emits native `1|PAPAYA|ARGS_GET:crate_37` versus Rust `1|PAPAYA|ARGS_GET:/^crate_/`. Added candidate metadata matches. Noaddition retains the same preexisting original-name residual (transactions 2,4,5,7). Comparison assertions are distinct from Rust integration test assertions; none of those tests were executed here.

## Continuity and reproduction

/tmp again did not survive turn disposal. Restored source-only artifact `f349b34b-95b1-4750-93bc-9086fafd730d` (SHA256 `33c470c0fbab63bfc95d801dfd9ce9bfe881b7054e9916975bd56390f04d3d12`), verified its full manifest before use; no fixture/client regeneration. Cross-turn continuity is byte-identical, not same inode. Within each measured pair engines used the identical physical files. This limitation is explicit, not a claim of physical continuity across turns.

From this restored directory at `/tmp/t2202-delivery`:

```sh
git clone --no-hardlinks /workspace /tmp/t2202-exact
git -C /tmp/t2202-exact checkout --detach ffab478675bb27d64c84081101bda8160f84997b
git -C /tmp/t2202-exact rev-parse HEAD
cp /tmp/t2202-delivery/client.rs /tmp/t2202-exact/crates/modsec/examples/t2202_pair.rs
(cd /tmp/t2202-exact && cargo build --locked -p modsec --example t2202_pair)
c++ -std=c++17 /tmp/t2202-delivery/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2202-delivery/native
python3 /tmp/t2202-delivery/run.py after-reproduction /tmp/t2202-exact
```

Both client builds succeeded; commands/versions and logs retained. Consumer compilation only, not production build acceptance. No integration tests, Clippy, fmt, safety, instrumentation, external traffic or interventions performed. Original reports define projection and bounded scope; no comprehensive compatibility claim. Source/data-only archive excludes the compiled native client and Rust checkout/artifacts. Bilingual product documentation and permanent regressions remain author's responsibility. This report supersedes pending-AFTER statements in historical files only for this exact endpoint.
