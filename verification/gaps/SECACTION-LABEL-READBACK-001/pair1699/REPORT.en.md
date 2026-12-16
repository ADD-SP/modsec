# T-1699 missing-TX event-label repair evidence

## Scope and finding

Participating-author evidence on the corrected Rust checkpoint `ac74f74f78a5bd4de095d31cc8f9892cebbfdd24`; this is not independent verification or Gap closure. The Designer's shared-matrix report and full source-only bundle are retained in [`evidence/REPORT.md`](evidence/REPORT.md). The original native-only study and T1637 evidence remain linked from the parent Gap README. No original four larger inputs were available across isolation; the four cases here are clearly marked reconstructions, not byte-identical reruns.

The actual six missing-TX controls separate this issue from present-empty TX coverage. `TX:never` is absent, not present-empty. Native v3.0.17 omits the declared SecAction event both with no ordinary message update and with `msg:'apricot-update'`; the previous Rust head retained an empty event. Four new larger configurations with prior TX writes and downstream witnesses reproduce the public symptom; after correction, the extra event is omitted while later retained records and TX readbacks remain.

## Reproduction and outcomes

The unchanged local v3.0.17 public C++ consumer and Rust public example consume the exact same physical configs and input files under `evidence/six/` and `evidence/native-baseline/`. Native raw outputs and source are preserved; no binary is archived. Rust before/prior outputs came from the Designer's actual compiled `a4147a006766c2c12ec2142171c42f9187059b43` and `63cd645f76700a19b2e228406216653e611689d5` worktrees. Corrected Rust used detached worktree SHA `ac74f74f78a5bd4de095d31cc8f9892cebbfdd24`, `CARGO_TARGET_DIR=/tmp/target1699-fixed`, `RUSTFLAGS='-D warnings'`, and `cargo run --locked -p modsec --example pair1699 -- CONFIG INPUT`. Exact commands, actual SHA, source, six fixtures, normalized outputs, all stderr/raw outputs and statuses are retained in `evidence/`.

The correction matches native first-call ordered retained records and six original shared TX readbacks in 132/192 accepted configurations; all 36 explicit-empty-message configs are rejected on both engines. The 60 retained differences remain visible and are attributable to the separate `SecAction RULE:id` source-readback/`data` behavior documented in the participating matrix report; they are not claimed fixed. The six missing-TX configs are now equal to native in first-call retained records and the shared TX readbacks. Four reconstructed cases retain `977202|present|picked=[]`, `977203|empty|`, `977205|seed-control|`; Rust no longer inserts `977201`. All six configs load, and each of three fresh transactions completes two phase calls with `Continue`. Present-empty, nonempty fruit, prefix/suffix, matching/missing SecRule, ordinary update and fresh-transaction controls are retained in the full matrix.

The independently measured repeated-call accumulation difference also remains separate and open. Only first-call parity is summarized by `fixed-comparison.tsv`; every call remains in raw and normalized records. `RULE:id` metadata and repeated `process_request_headers` behavior were not changed by this patch.

## Engineering regression and limits

Permanent `action_update` coverage now asserts absent and present-empty TX macros omit only a declared SecAction's empty expanded message event, including an ordinary `msg` update; a nonempty prefix/suffix, nonempty fruit label, action TX write/readback, matched SecRule empty label, and fresh transaction controls remain. This does not discard empty messages generally, skip action execution or change error admission.

On this checkpoint, author-side commands passed: focused regression (1/1), `cargo test -p modsec --test action_update --locked` (36/36), `cargo test -p modsec --test phase1 --locked` (90/90), and `cargo +nightly fmt --all -- --check`. These are tracked separately from the matrix build/run. No clean workspace build, workspace-wide tests, Clippy, coverage, official/CRS, random-volume, performance, independent review, or §6.4 safety verification is claimed. No FFI/unsafe was changed. No live traffic, network, instrumentation, interventions, credentials, security testing, or non-fruit inputs were used. Local dependency/source license/advisory limits are in the paired report; no dependencies changed.

Status remains open pending current-head independent review and any requested verification; this author report does not close the Gap.
