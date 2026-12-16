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
