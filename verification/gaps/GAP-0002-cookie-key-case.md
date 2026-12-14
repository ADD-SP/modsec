# GAP-0002: named cookie selector key comparison case

- **Category:** Semantic difference (request cookie dictionary lookup).
- **Status:** Fixed in PR #120; independent comparison/reverification pending.
- **Found at:** `c223e376a4ba2bd3648de96a8a03328f3f1a6c57`.
- **Scope:** Distinction between keyed `REQUEST_COOKIES:<name>` lookup and
  `REQUEST_COOKIES_NAMES` value matching when cookie name case differs.
- **Synthetic input:** `Cookie: Color=blue`.
- **Reference observation:** Local unmodified ModSecurity v3.0.17 probe,
  recorded in PR #107 comment 7708095432: keyed selector
  `REQUEST_COOKIES:color "@streq blue"` matched, while
  `REQUEST_COOKIES_NAMES "@streq color"` did not. Thus keyed dictionary lookup
  is ASCII-case-insensitive in this probe, whereas names retain original case.
  Probe also included a known-answer GET control and duplicate/empty/absent
  controls; see that comment for the full six-input matrix and artifact
  `9c8ef9f8-e1bc-4837-915b-68c8ba3ca684`.
- **Historical Engine result:** At the found SHA, keyed lookup compared the
  cookie key byte-for-byte; `Color` was missed by selector `color`. Cookie name
  enumeration retained `Color`, consistent with the native name-selector
  observation.
- **Expected behavior:** Keyed cookie selection compares names
  ASCII-case-insensitively; names selection preserves source spelling and does
  not case-fold returned names.
- **Repair / regression:** PR #120 changes only the keyed cookie lookup
  comparison and adds Engine controls in
  `crates/modsec/tests/request_variable_rules.rs::cookie_collections_named_duplicates_empty_values_and_absence_execute`.
  The controls assert `REQUEST_COOKIES:color` matches `Color=blue` but the
  names selector does not match lowercase `color` against the enumerated
  original `Color`.
- **Evidence boundary:** Native outcomes are public SecRule/transaction
  observations; this record does not equate Rust and native parsers generally
  or claim full cookie semantic parity. Independent re-verification against
  the native oracle on the repaired PR head remains pending.
