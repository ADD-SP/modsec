# LOGDATA-MISSING-MATCH-001: absent match variable is not a processing error

- **Category / status:** stale compatibility expectation; corrected in the regression; related behavior still requires independent integrated confirmation.
- **Observed Rust endpoint:** `436b261e285a5d19595efdd617663ae58f52d9e8` (before the regression-only correction).
- **Scope:** `SecAction` with no match context, `logdata:'%{MATCHED_VAR}'`, and subsequent `setvar:TX.copy=%{RULE.logdata}`. Do not generalize to all missing variables or contexts.
- **Permanent regression:** `crates/modsec/tests/current_rule_dynamic_logdata.rs::secaction_missing_match_logdata_assignment_continues`.

## Exact input

```apache
SecRuleEngine On
SecAction "id:975987,phase:1,pass,nolog,logdata:'%{MATCHED_VAR}',setvar:TX.copy=%{RULE.logdata}"
```

The test retains this rule text and GET transaction, and asserts `Outcome::Continue` and checks ordered phase-1 readbacks: ID 975988 (`&TX:copy @eq 1`) and ID 975989 (`TX:copy @rx ^$`). This proves the assignment is present and empty while preserving the exact original `SecAction` text. A participating author's native v3.0.17 public-API run used this verbatim input. Its report and raw observation are preserved as public evidence in PR #881 comment `7767924118` and the task artifact `T-1764-native-original-and-augmented-fixtures.tar.gz` (SHA-256 `024f0057f1d77be7cf037831f90fbbd3cee9368c787eb42c1f36167fad6203fb`). The artifact was inspected as data, not executed. Endpoint and command details are reported below; this is participant evidence, not independent verification.

## Evidence and interpretation

The companion run used upstream ModSecurity v3.0.17 (`/opt/modsecurity-v3.0.17.tar.gz`, SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`), C++ public API, `g++ -std=c++17 -Wall -Wextra -Werror` and `pkg-config --cflags --libs modsecurity`. It loaded the exact input with GET, called `processURI`, `processRequestHeaders`, and `processLogging`, and inspected public TX resolution and retained messages/callbacks. Results: load and all three calls succeeded; `TX.copy` changed from absent to **present empty**; `TX:MATCHED_VAR` remained absent; no messages or callbacks were retained. Thus the old `unwrap_err()` / “missing TX variable `MATCHED_VAR`” assertion represented an obsolete assumption. Empty assignment is observable even though the `nolog` action suppresses a retained event.

The artifact's augmented-original control appended distinct readback rules: `&TX:copy @eq 1` (ID 975988) and `TX:copy @streq ''` (ID 975989). On GET, only 975988 was retained/called back (phase 1, `copy-present`, empty data); the streq operand did not establish empty-string membership. A separate `@rx ^$` empty-membership control did. The exact `SecAction` input was not changed to manufacture these observations. Companion PATCH/GET behavior belongs to a separate custom fixture and is not evidence for this case.

The native reproduction script compiles the temporary client and executes the local synthetic fixtures; the artifact includes raw output, source and environment. No engine code, live traffic or instrumentation was involved. Related public reports include PR #864 comment `7767166715` (residual four-case reproducer) and PR #881 comment `7767924118`; their distinct fixtures must not be conflated with this original SecAction case. These observations do not prove broad compatibility or replace independent post-merge comparison. See also `TX-ASSIGNMENT-ABSENT-001.md` for adjacent but distinct assignment semantics.

## Resolution

The original strict-missing assertion was replaced, not weakened to accept either outcome. The exact original rule remains a permanent regression with positive `Continue` and ordered present-empty downstream assertions; the `nolog` SecAction itself emits no message. Existing tests for genuinely missing values in other contexts, unrelated interpolation guards, and primary/readback controls remain. The focused test target passed 11/11 on the observed endpoint. Independent integrated comparison remains separate work.
