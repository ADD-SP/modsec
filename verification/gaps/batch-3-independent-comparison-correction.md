# Batch 3 independent comparison correction (T-3055)

This focused replacement carries forward the bounded independent comparison record originally associated with T-3020. It supersedes the inaccurate “no paired execution” wording in PR #1457; it does not replace or delete that PR's history, comments, original evidence, or subsequent mainline record updates. PR #1457: https://github.com/ADD-SP/modsec/pull/1457. Its immutable body is corrected by this record and the public correction comment `7844029769`.

## Provenance and measured results

The four bounded reruns were documented in `verification/gaps/batch-3-independent-rerun.md` at evidence/report commit `0ec7f9af1d48a58b2a49f944d3f648c71648039a`, testing checkout `5fbd1caff7e172f4381fcca225baa75dc8601849`. The later correction at `54b492c22502bf397c899f79332981e7a10f818c` correctly reconciled this with the initial Rust-only checks at `30bf3e78367ba9b5a9654e8ac43ad2a098e70134`. Independent reviewer reruns and reassessment are recorded in public PR #1457 comments `6412153600` and `6412563862`. These are historical measurements, not newly executed on this PR's current main base. Reference stated by the report: unmodified `/usr/local` ModSecurity 3.0.17; official source archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; local synthetic fixtures only.

Commands/results as recorded and independently rerun at the cited report head:

* `WORK=/tmp/t2906-3020 OUT=/tmp/t2906-3020-results bash verification/value-transformation-rounds/reproduce.sh` — 151/156 equal; cases 045–049 differ.
* `bash verification/mixed-numeric-projection/reproduce.sh /tmp/t2531-current; python3 verification/mixed-numeric-projection/summarize.py /tmp/t2531-current` — 334/334 sampled equal; native accepted 197. Historical 46-case residual matrix not exhausted.
* `bash verification/ordinary-directive/reproduce.sh` — exit 0; simple/minimal variants load, while original full `record-rules` is rejected by Rust for unsupported whole-TX collection.
* `bash verification/unit-inventory/reproduce_selection.sh /tmp/unit-selection-3020` — 13 screened cases, 13/13 paired actual agreement, but only 2/13 original assertions pass and 4323 original occurrences lack execution receipts; crosswalk 5/5 and receipt 2/2 pass.

Initial distinct Rust-only checks at `30bf3e78367ba9b5a9654e8ac43ad2a098e70134` were `cargo test -p modsec --test message_logging plural_selector_identity --locked --offline` (2), `... singular_continuation_identity ...` (1), `cargo test -p modsec --test request_fields value_transformation_rounds --locked --offline` (2), and `cargo test -p modsec --test default_action_groups implicit_transform_action --locked --offline` (3). They are regression checks, not paired comparisons.

## Outstanding findings and limits

All six remain pending/unverified, with no closure or parity claim: `T2483-001` and `T2524-SINGULAR-001` were not included in the four paired reruns; `T2906-ARGS-UNCHANGED-MM-001` retains five observed differences; `T2531-001`'s historical residuals are not exhausted; `T-2474-001` remains partial due whole-TX support; `UNIT-SELECTION-IDENTITY-001` retains assertion failures and missing receipts. Exact-SHA provenance for all historical author evidence archives, complete variant/scope coverage, and broader configuration equivalence were not established. The intervening current-main JSON records contain later updates and are intentionally preserved; this correction does not overwrite or roll back them. No external traffic, sensitive payloads, or new parity tests were run for this record-only carry-forward.

See also `verification/gaps/batch-3-independent-rerun.md` and `verification/gaps/batch-3-independent-verification.md` at PR #1457 history for the source-level account and earlier correction chain. All evidence limitations remain open.
