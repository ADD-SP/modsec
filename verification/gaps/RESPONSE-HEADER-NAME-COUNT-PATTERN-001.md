# RESPONSE-HEADER-NAME-COUNT-PATTERN-001

- **Category/status:** unresolved semantic difference; explicitly separate from `RESPONSE-HEADER-REGEX-LOGDATA-001`; not changed by T-1923.
- **Source:** independent post-merge comparison #7779953515 reports a separate count configuration. The exact public rule fragment is `&RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@ge 0"`; the full original 9-rule/12-transaction config was unavailable. The paired evidence therefore labels full count fixtures as reconstructed/new.

## Repro and observed behavior

With response fields `X-Basket=kumquat;Content-Type=text/plain;X-Basket=nectarine`, the public report observed the anchored-name count as **2 in native v3.0.17 and 0 in Rust after attachment**, including in message logdata and TX. A single matching header (including an empty-valued field) is native 1 versus Rust 0 after attachment. Before attachment in phase 1, and for missing/fresh transactions, both are 0. Total response-header counts and literal `&RESPONSE_HEADERS:X-Basket` counts were reported aligned. This is count behavior, not the ordinary value-associated `logdata` mismatch.

The reconstructed matrix uses these equivalent rules with IDs 895102/895202/895302 across phases 1/2/3 and 22 ordered cases (66 snapshots/config), including pre-attached/between-phase, duplicate/reversed, single, empty, negative, missing and fresh controls. Baseline/candidate paired observations are unchanged: 26/66 complete snapshots equal and 40/66 differ. Both clients read the same physical config/cases/key files. See `verification/gaps/evidence/T1923/paired.tar.gz`, including raw data and reproduction scripts; SHA-256 `07aaa7821e426e02f7325ee56f3af8334d97679112aa48a306e6cfbfca1dcfb8`. Reference: installed unmodified ModSecurity v3.0.17. The full original configuration/input archive is unavailable, so the reconstructed run is not claimed as exact replay of all public 20/36 count differences.

No count behavior was modified. Keep this record separate from logdata and from the separate count matched-name formatting observation (`RESPONSE-HEADER-NAME-COUNT-MATCHED-NAME-001`). No gap closure or compatibility claim.

## Integrated-main follow-up

On reconstructed public-report-derived inputs rebuilt against current main parent `1e40bc75ac8961c8f5174e39a0794acd00ea228a` and candidate `cfe96a59bcfcaf11cff1d948f6c829990440a0d1`, numeric-only count records were exact native/Rust matches in all 66 snapshots at both revisions. The earlier pre-main candidate `4796d030d07de335d6ab880f95bb4c0a9969786c` showed the reconstructed anchored-name count as 0 versus native 1/2, but this behavior is already corrected at the current-main parent and is unchanged by T-1923. The name-bearing `counts` config still differs on regex matched-name spelling and corresponding TX name fields; that is tracked separately in `RESPONSE-HEADER-NAME-COUNT-MATCHED-NAME-001`. Evidence and raw outputs: `verification/gaps/evidence/T1923/current-main/`. Because the full original private 9-rule/12-transaction inputs are unavailable and this is author-participating reconstructed evidence, retain this Gap as open pending exact-source replay/independent verification; no count change or closure is attributed to T-1923.

The source-derived public #923 `counts.conf` and all 12 public transactions were additionally rebuilt on the exact current-main parent and candidate (36 snapshots per revision): native/Rust exact MSG+TX equality was 36/36 on both. This confirms the prior numeric count difference is absent for that public recovered input at current main; it does not identify which intervening mainline change supplied the behavior. The run does not alter count semantics in T-1923. Raw paired outputs and reproduction are in `verification/gaps/evidence/T1923/current-main/public-recovery/`; private original fixture not recovered; independent confirmation remains pending.

## T-2673 fresh bounded exclusion after #1272

At `dd33f44312c7eb75878142b81898e922a3695c55`, a fresh author-side public-API
comparison against Appendix A verified unmodified v3.0.17 found no difference
for 33 ordinary X-Plant transactions observed in phases 1/2/3/4. Physical
attachment before phase 1, between phases 1/2 and between phases 2/3 is
distinguished. Duplicate/reverse, mixed physical case in both orders,
single/empty/lower-only, unrelated, missing/fresh and reuse controls are retained.
Actual numeric anchored-name count is 2 for duplicates/mixed-case, 1 for
single/empty/lower-only, 0 before attachment or missing. The ordinary pear
predicate is retained after attachment for both mixed-case orders. Literal
counts and totals are separate controls. Callback and retained IDs/messages/
logdata/tags and subsequent TX read rules agree byte-for-byte (1870 lines per
engine); public Rust TX getter assertions also pass.

See `verification/response-plant/` for exact configs/inputs, separate public
clients, actual raw streams, commands, summary and permanent regression. No
production change or metadata-only count renaming is proposed. These inputs
exclude the recorded residual in this bounded current-version scope, not all
possible response semantics or exact replay of unavailable private originals.
Independent confirmation remains pending; retain the historical record and
open status. No root-cause repair or Gap closure is attributed to T-2673.
