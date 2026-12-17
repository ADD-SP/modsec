# T-2407 ordinary request-header plural TX readback

This evidence is limited to benign synthetic fruit-label requests and ordinary pass/log rules. The original public comparison/reproducer is documented in public PR #1149 comment 7807121766. Its minimal source fixture uses rule IDs 894001/894002 and these two fresh-transaction rows:

```text
two\tX-Fruit-Kiwi=PEAR;x-fruit-kiwi=PlUm
nohit\tX-Fruit-Other=X-Fruit-Kiwi
```

The first transaction matches a slash-selected request-header value and stores singular and plural macros in `TX.trace`; phase 2 reads it. Before the fix, phase-1 retained logdata had the correct plural physical value/name, but later TX readback had the scalar `PlUm` pair instead. The no-hit control remains empty. The durable grouped regression is `crates/modsec/tests/request_count/headers.rs::plural_header_match_metadata_survives_tx_assignment_for_later_rule`.

`author-before-after-40aa8595.tar.gz` is the participating Designer's source-only finite comparison package at the earlier 40aa859 checkpoint (SHA-256 `97d6ded14663ed58097e27048692e2b935fe0c64142d915b0541ecbc3b0e7594`). It retains the original and altered synthetic inputs, native and Rust public-API clients, unmodified public-consumer source excerpts, build/run commands, raw observations, and controls for literal, slash, name, count and lowercase selectors. It predates this fix; it is not evidence of AFTER behavior for the present head. The Designer was asked to rerun Rust AFTER at the current checkpoint; report is pending.

No request traffic, intervention, credentials, actual policy, offensive/security test, instrumentation, or production native implementation was used. This package records a finite observable mismatch only, not general compatibility.
