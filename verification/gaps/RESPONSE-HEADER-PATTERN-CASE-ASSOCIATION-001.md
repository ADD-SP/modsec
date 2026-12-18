# RESPONSE-HEADER-PATTERN-CASE-ASSOCIATION-001

- **Category/status:** unresolved selector/candidate semantic difference; outside the scoped T-1923 logdata change.
- **Public observation:** post-merge evidence comment #7779953515 reported five label snapshots with an additional case-variant predicate discrepancy. The reconstructed exact rule is:

```apache
SecRule RESPONSE_HEADERS:/^X-Basket$/ "@streq kumquat" "id:894104,phase:1,pass,log,msg:'p1kumquat',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',tag:'orchard',tag:'p1kumquat',setvar:TX.p1kumquat=%{MATCHED_VAR},setvar:TX.p1kumquatn=%{MATCHED_VAR_NAME}"
```

Input order is `x-basket=kumquat;X-Basket=nectarine`. Native retains rule 894104 and its effects; Rust omits the rule. Phase-2 and phase-3 equivalents are 894204/894304. The reconstructed matrix has five such cumulative differences: `case-variant-pre` phases 1/2/3 and `case-variant-between` phases 2/3. No root cause is claimed.

## Evidence and scope

The baseline/candidate raw paired records and same-file reproducer are in `verification/gaps/evidence/T1923/paired.tar.gz` (SHA-256 `07aaa7821e426e02f7325ee56f3af8334d97679112aa48a306e6cfbfca1dcfb8`). The actual full original fixture was unavailable; this rule/input is preserved as a reconstructed observation. Native observations and the Rust mismatch are unchanged before/after the T-1923 fix. The scoped fix corrects the separate retained-logdata association case; it does not alter this selector predicate.

Keep this issue distinct from the named-response-header count records and from `RESPONSE-HEADER-REGEX-LOGDATA-001`. It is unresolved and not a claim of general case-insensitive matching behavior.

## Integrated-main follow-up

The reconstructed public-report-derived case-variant inputs were rerun on current-main parent `1e40bc75ac8961c8f5174e39a0794acd00ea228a` and candidate `cfe96a59bcfcaf11cff1d948f6c829990440a0d1`. The former predicate miss (rule 894104 and phase variants) was not observed at either revision; the candidate's remaining differences in the five cumulative snapshots are only the separate regex matched-name formatting in rule 894105/894205/894305 logdata. This mainline behavior predates T-1923. Preserve the historical public observation and this result as separate-version evidence; the original full private source fixture is unavailable and no independent closure is claimed. Details/raw output: `verification/gaps/evidence/T1923/current-main/`.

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
