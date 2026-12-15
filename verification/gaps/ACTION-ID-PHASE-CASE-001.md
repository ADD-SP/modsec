# ACTION-ID-PHASE-CASE-001

- Category: compatibility discrepancy; status: fixed, pending independent native recheck.
- Scope: ASCII case variants of the built-in `id` and `phase` action names in complete ordinary `SecRule` and `SecAction` action lists. Default-action phase lowering accepts the same phase-name variants. No other action names or payloads are normalized.
- Discovery revision: `92762f6a7ed660c0b0b771002ec74908c118538c`.
- Native evidence: local unmodified v3.0.17 source is available at `/opt/modsecurity-3.0.17`; native runtime comparison was not performed in this implementation pass. The behavior claim is pending §5.1 independent comparison.
- Regression: `crates/modsec/tests/keyword_case.rs`. Mixed-case names are retained as syntactic entries and select expected phase / numeric identity paths; a conditional rule has matching and nonmatching transactions. Unknown near-matches remain rejected.
- Fix: use `eq_ignore_ascii_case` only at the existing semantic recognition sites for `id`/`phase`; generated action-list parsing and argument spelling remain untouched. No fallback for unknown names.
- Verification: `cargo test -p modsec --test keyword_case --locked` passed (2 tests).
- Limits: this PR has not independently compared unmodified native admission and retained execution effect, nor directly exercised all text/file/labeled source APIs. Existing generated grammar/common compilation paths are unchanged. Those comparisons remain required; this record is not a compatibility proof.
