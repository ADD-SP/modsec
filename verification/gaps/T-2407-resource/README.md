# T-2407 ordinary request-header plural TX readback

This evidence is limited to benign synthetic fruit-label requests and ordinary pass/log rules. The original public comparison/reproducer is documented in public PR #1149 comment 7807121766. Its minimal source fixture uses rule IDs 894001/894002 and these two fresh-transaction rows:

```text
two\tX-Fruit-Kiwi=PEAR;x-fruit-kiwi=PlUm
nohit\tX-Fruit-Other=X-Fruit-Kiwi
```

The first transaction matches a slash-selected request-header value and stores singular and plural macros in `TX.trace`; phase 2 reads it. Before the fix, phase-1 retained logdata had the correct plural physical value/name, but later TX readback had the scalar `PlUm` pair instead. The no-hit control remains empty. The durable grouped regression is `crates/modsec/tests/request_count/headers.rs::plural_header_match_metadata_survives_tx_assignment_for_later_rule`.

`author-after-a7885f5e.tar.gz` is the participating Designer's source-only comparison at production checkpoint `a7885f5e90edc70a071de23fe383e9f81e53a86c` (SHA-256 `23d9082d6894c7af3c3860371860eae19680edb429ea8075f63fcc4a1d7f19e7`). It ran the unchanged public native/Rust clients over 82 identical physical fixtures. The public case and slash value, slash name and lowercase-slash cases agree, including the later TX value/name and empty no-hit; all 32 count controls agree. The 11 pre-existing literal-selector differences (4 value, 4 lowercase value, 3 name) are unchanged raw outputs from BEFORE and are outside this slash-selector fix. Immediate retained logdata is not universally equal for those literal controls. This report is participating-team evidence, not independent verification or Safety evidence. The production Rust source at the tested checkpoint is identical to this PR's subsequent evidence-only commit `8994fe2874c82e01aa15ee60772d86acbb86394d`.

`author-before-after-40aa8595.tar.gz` retains the earlier baseline comparison package (SHA-256 `97d6ded14663ed58097e27048692e2b935fe0c64142d915b0541ecbc3b0e7594`); it predates the fix and is superseded for AFTER observations by the package above. The archives retain original and altered synthetic inputs, native and Rust public-API clients, public-consumer source excerpts, build/run commands, raw observations and literal/slash/name/count/lowercase controls.

No request traffic, intervention, credentials, actual policy, offensive/security test, instrumentation, or production native implementation was used. These finite observations do not claim general compatibility.

## Integrated-current-main check

After the initial merge hold, task fork `499c38247b7d8630c73548439b1f9694ecc49d76` was integrated with public main `fdec7db75ee58baa10de1013e0a0fbdd1c17f8d1`; the resulting task checkpoint is `998c7b360e757105c122f8b7802e9a62b1bef652`. The overlapping `evaluate.rs` mainline delta was inspected in full for this behavior: it adds `ARGS_GET_NAMES` slash-candidate ordering/replay and allows an absent RESOURCE macro to select the empty key. Neither new branch selects `REQUEST_HEADERS`/`REQUEST_HEADERS_NAMES`; the existing header TX-retention predicate and the matched-context projection are unchanged by that delta.

On the integrated checkpoint, `cargo test -p modsec --test request_count --locked` passed all 160 tests (including the permanent exact public 894001/894002 mixed-spelling case and its no-hit control), and `cargo test -p modsec --test phase1 --locked three_independent_transactions` passed the §2.1 GET/POST/GET isolation regression. These establish composition with the current-main changes for the exercised local Rust paths only. They do not replace independent review or the participating Designer's determination whether the native AFTER comparison needs rerunning.
