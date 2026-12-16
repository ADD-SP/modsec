# RESPONSE-SEGMENTS-001: response body segment intake regression

- Category: functional regression coverage; status: implemented, self-verified on the PR head.
- Scope: synchronous response-body completion from borrowed fragments; absence versus explicit empty input; response-body matching and readback. No streaming-parser claim.
- Source: `crates/modsec/tests/response_body_submission.rs` tests `segmented_response_body_coalesces_for_phase_four_and_readback`, `one_segment_response_body_borrows_without_copying`, and `segmented_response_empty_and_absent_remain_distinct_and_duplicate_is_typed`.

## Replay input and expected behavior

The test uses the following ordinary local synthetic rules and response headers:

```apache
SecRuleEngine On
SecResponseBodyAccess On
SecResponseBodyMimeType text/plain
SecResponseBodyLimit 5
SecResponseBodyLimitAction ProcessPartial
SecAction "id:990401,phase:4,pass,log,msg:'P4'"
SecRule RESPONSE_BODY "@streq pear" "id:990402,phase:4,pass,log,msg:'PEAR'"
```

With `Content-Type: text/plain`, submit borrowed fragments `pe` and `ar`. Expected: ordinary phase-four processing continues, the `PEAR` label is logged, and whole-body and retained-body readback equal `pear`. A single nonstatic borrowed segment `pear` must retain the input pointer and match the same label. Never submitting leaves `response_body() == None`; submitting an empty segment yields `Some(&[])`; a duplicate submission returns a typed attachment error. These are local pass/log assertions only.

## Reproduction

From the repository root, run:

```sh
RUSTFLAGS='-D warnings' cargo test --locked -p modsec --test response_body_submission
```

Expected: the shared `response_body_submission` binary passes all 11 tests, including the three named above. This is author self-test evidence, not an independent native v3.0.17 comparison. No policy, official suite/scenario, live traffic, intervention, or security testing is covered.
