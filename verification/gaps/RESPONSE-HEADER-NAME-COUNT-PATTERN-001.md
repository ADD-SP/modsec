# RESPONSE-HEADER-NAME-COUNT-PATTERN-001

- **Category/status:** unresolved semantic difference; explicitly separate from `RESPONSE-HEADER-REGEX-LOGDATA-001`; not changed by T-1923.
- **Source:** independent post-merge comparison #7779953515 reports a separate count configuration. The exact public rule fragment is `&RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@ge 0"`; the full original 9-rule/12-transaction config was unavailable. The paired evidence therefore labels full count fixtures as reconstructed/new.

## Repro and observed behavior

With response fields `X-Basket=kumquat;Content-Type=text/plain;X-Basket=nectarine`, the public report observed the anchored-name count as **2 in native v3.0.17 and 0 in Rust after attachment**, including in message logdata and TX. A single matching header (including an empty-valued field) is native 1 versus Rust 0 after attachment. Before attachment in phase 1, and for missing/fresh transactions, both are 0. Total response-header counts and literal `&RESPONSE_HEADERS:X-Basket` counts were reported aligned. This is count behavior, not the ordinary value-associated `logdata` mismatch.

The reconstructed matrix uses these equivalent rules with IDs 895102/895202/895302 across phases 1/2/3 and 22 ordered cases (66 snapshots/config), including pre-attached/between-phase, duplicate/reversed, single, empty, negative, missing and fresh controls. Baseline/candidate paired observations are unchanged: 26/66 complete snapshots equal and 40/66 differ. Both clients read the same physical config/cases/key files. See `verification/gaps/evidence/T1923/paired.tar.gz`, including raw data and reproduction scripts; SHA-256 `07aaa7821e426e02f7325ee56f3af8334d97679112aa48a306e6cfbfca1dcfb8`. Reference: installed unmodified ModSecurity v3.0.17. The full original configuration/input archive is unavailable, so the reconstructed run is not claimed as exact replay of all public 20/36 count differences.

No count behavior was modified. Keep this record separate from logdata and from the separate count matched-name formatting observation (`RESPONSE-HEADER-NAME-COUNT-MATCHED-NAME-001`). No gap closure or compatibility claim.
