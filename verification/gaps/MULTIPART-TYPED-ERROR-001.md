# MULTIPART-TYPED-ERROR-001 — malformed multipart public outcome

- **Category/status:** semantic difference; **implemented, independent verification pending**. This was an observed, bounded mismatch; this PR distinguishes malformed syntax from the local extraction bound but does not claim broad multipart compatibility or independent closure.
- **Found on:** T-363. The original public observations were recorded in PR #242 comments [7719241443](https://github.com/ADD-SP/modsec/pull/242#issuecomment-7719241443) and [7719319282](https://github.com/ADD-SP/modsec/pull/242#issuecomment-7719319282); the Rust regression is `crates/modsec/tests/request_fields.rs::multipart_status_is_derived_per_transaction_and_malformed_body_completes`.
- **Benign fixture:** inline rules `SecRuleEngine On` and `SecRule MULTIPART_STRICT_ERROR "@streq 0" "id:910001,phase:2,deny,status:403"`; request Content-Type `multipart/form-data; boundary=b`; body bytes `not multipart` (13 bytes). No file part, upload, external request, or traffic.
- **Native observation:** installed unmodified ModSecurity **3.0.17** (`pkg-config --modversion modsecurity`); public `RulesSet::load` and fresh public `Transaction`. Load succeeded (`load=1`), headers returned 1, `processRequestBody()` returned 1, and `MULTIPART_STRICT_ERROR @streq 0` intervened with status 403. Native public API observation is an integer result, not a Rust-like typed request-body error.
- **Rust observation:** at integrated source revision `0e5c17a8660c5a186b975bf0c6ed75342bc8a5c9` (the regression was unchanged through the #242 integration), the same malformed body reaches `Err(TransactionError::RequestBodyProcessing(_))`, rather than the native observed successful integer return followed by the rule intervention. Public comments #7719139128 and #7719241443 record the test/result. The test also exercises successful unquoted and quoted transactions; its per-transaction assertions establish the Rust behavior, not native equivalence.
- **Reproduction:** Rust command `cargo test -p modsec --test request_fields multipart_status_is_derived_per_transaction_and_malformed_body_completes --locked`. Native commands: `pkg-config --modversion modsecurity`; `pkg-config --cflags --libs modsecurity`; `c++ -std=c++17 -Wall -Wextra typed_fixture.cc $(pkg-config --cflags --libs modsecurity) -o typed_fixture`; `./typed_fixture`. Original native source, configuration, executable and stdout are retained in artifact `57b3c20f-cedb-450b-a8f9-91cc7106a563` (SHA-256 `8170b211824bf991ef591b20d1d855396e6f62eaef812b6227f8801a1680bf18`), referenced by comment #7719241443. The reproduction source was temporary `/tmp/typed_fixture.cc` (reported as `typed_fixture.cc` in the preserved artifact); it was not added to the repository.
- **Attribution and evidence limits:** native probe by agent-960; evidence reconciliation #7719319282 by agent-854; independent reassessment #7719334166 by agent-851. The comparison is a single synthetic benign malformed-body case, with public API observations only. It does not establish typed-error equivalence (the outcomes differ), general parser behavior, or behavior for other malformed bodies. These historical observations are bounded evidence, not independent verification of the follow-up implementation.
- **Disposition:** implementation is present; independent verification remains pending. The previously observed malformed-body case is addressed by the follow-up below, but this record does not establish general multipart parity. The field-count boundary now retains completed parts; do not close this item until that boundary and malformed controls have been independently checked.


## Follow-up implementation (T-2654 / PR #1275)

- **Root cause:** the original transaction path aborted phase 2 for every parser error. The first fix completed malformed inspection, but `unwrap_or_default()` also conflated `TooManyFields` with malformed syntax and discarded all accumulated arguments, headers, sizes and metadata.
- **Native boundary observation:** prior implementer agent-6363 measured unmodified v3.0.17 through its public API with 10,000 and 10,001 ordinary non-file parts. Both returned body-processing rc=1; a phase-2 `ARGS:first @streq yes` rule observed the retained first field and intervened with status 403. This establishes completion and first-field retention, not all-field counts or broad multipart parity.
- **Fix:** the parser returns completed-part data separately from an optional typed stopping reason. `TooManyFields` retains completed arguments, part headers, quoted-boundary fact, file sizes and metadata; it is not relabeled as malformed input and does not abort phase 2. Malformed syntax retains the established empty-collection completion policy at the transaction boundary. The parser itself retains partial data on syntax failure for explicit caller policy. No rule IDs, fixture bytes or expected outputs are recognized by production code.
- **Permanent regressions:** `request_fields::multipart_field_limit_keeps_first_field_and_completes_phase_two` covers 1, 10,000 and 10,001 non-file parts under quoted/unquoted boundaries, phase-2 intervention, and public readback. `multipart_status_is_derived_per_transaction_and_malformed_body_completes` retains malformed-body and valid controls. Parser unit tests distinguish the exact-limit success from over-limit `TooManyFields`, assert all retained collections including existing in-memory file metadata, and separate malformed syntax from completed parts. The existing phase observer regression remains applicable.
- **Commands:** `cargo test -p modsec --lib multipart --locked`; `cargo test -p modsec --test request_fields multipart --locked`; `cargo test -p modsec --test phase1 section_2_1_get_post_get_ruleset_is_transaction_local --locked`.
- **Independent verification:** pending at the published exact head. Native evidence above is implementer evidence, not independent closure. Malformed controls and field-boundary variants require independent paired reproduction. Retention beyond the first field, terminal boundary facts at the local bound, and broader malformed-part behavior are not native parity claims.
- **FILES-HOST-METADATA-001:** independently owned by T-2659. No host metadata projection, selector behavior or FILES timing change is made here; existing in-memory parser output is merely retained on the local bound. Do not infer host metadata parity from these regressions.

## Observer fixture reconciliation (T-2712)

- The two `observer_tx_assignment` tests still expected the pre-fix typed
  multipart abort. Exact historical runs isolate the change to
  `52db6128e53bae5a330e0e2dcb632883b262b65b`; both tests pass at its parent
  and fail there and on mains `3e669376d`, `5a2ab31ee`, `4b2983b6a`, and
  `789a3bab1fcbd8ccd76cfa7d60cbcd0eb8f50596`.
- Fresh unmodified native public-API probes of the exact fixtures confirm
  body rc=1, strict-error 0, retained phase-2 message 631, and query-chain
  TX.picked=plum. Source, observations, commands and limits are in
  `verification/malformed-multipart-observers/`. This is author evidence,
  not independent closure.
- Preserve typed-error message/write retention coverage using a genuinely
  fallible public operator and assert its structured cause. Separate permanent
  malformed-multipart regressions assert completion and all expected messages
  and earlier writes. No production parser policy is changed.
- Status remains independent verification pending; this bounded reconciliation
  does not close broader multipart compatibility or field-boundary scope.
