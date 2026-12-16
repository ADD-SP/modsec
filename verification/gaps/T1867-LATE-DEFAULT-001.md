# T1867-LATE-DEFAULT-001

- **Category/status:** confirmed load/behavior compatibility discrepancy; implementation present in T-1876, independent native rerun and post-fix review pending. Do not close until independently verified against unmodified v3.0.17.
- **Original evidence:** public PR #919 comment 7777131240 at tested integrated SHA `d74f10d86cf713d8fa66b3653bc6d0c88d6a0fec`; full comparison artifact `417ffa27-3b2a-4a2e-8708-0bd5bfb35e73`. The report's minimized input and results are preserved here.
- **Minimized input, ordered physical units:**

  `00.conf`
  ```apache
  SecRuleEngine On
  SecRule REQUEST_HEADERS:X-Fruit "@streq kiwi" "id:986400,msg:'late'"
  ```

  `01.conf`
  ```apache
  SecDefaultAction "phase:1,pass,log,t:lowercase"
  ```

- **Original paired observation:** native v3.0.17 sequential physical-unit loads return `1,0`; matching `KiWi` creates the phase-1 `986400`/`late` message without intervention. Native combined bytes also accept. Ordinary Rust split and combined compilation rejected at `00.conf:2` with “rule requires phase:1 and pass or deny”; both composed APIs also rejected. Explicit local phase/pass/log removed that failure. Public native output and provenance are in artifact above. This record does not claim arbitrary repeated native RulesSet load equivalence.
- **Root cause:** compiler loaded defaults in source order. It retained later transformation vectors for pre-declaration rules but did not use the characterized phase-1 ordinary default to supply omitted rule phase/action requirements.
- **Implementation in T-1876:** keep phase-default pre-scan data (including the lowered default) while retaining the ordered validation pass. For an ordinary rule with no explicit phase and no chain parent, a future phase-1 default can provide the inherited pass/log action metadata; the existing phase-selection and local action semantics remain in the shared compiler. Transform selection continues to use the effective transformation slot. No arbitrary fallback, unsupported action, or special rule ID handling is added.
- **Permanent public regressions:** `crates/modsec/tests/late_default.rs` checks combined ordinary `Engine::load`, split ordinary `load_sources`, composed sources, matching `KiWi` after lowercase, message `late`, nonmatching `plum`, local `t:none`, and retained missing-default failure. The original input is preserved above. Multi-label, before/after, phase-2 and other native controls require the assigned independent native measurement before expanding behavior claims.
- **§6.4 scope:** production change is safe Rust in `crates/modsec/src/compile.rs`; it introduces or modifies no unsafe function/method/block/impl, FFI call, unsafe invariant, dependency, or unsafe-reachable path. The added tests and docs are also safe. No §6.4 object is directly or indirectly affected by this change.
- **Author checks:** failing regression reproduced before implementation on the initial T-1876 checkout: focused test failed with `missing phase and pass or deny` for combined and split composed compilation. Targeted post-fix result and full check ledger are recorded in the PR. Native controls and exact build/test commands are to be appended after independent measurement; no native claim is inferred from Rust tests.
