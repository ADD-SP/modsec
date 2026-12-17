# Historical conditional-zero counterexample

Source: public PR #946 comment 7780669907, full comment body read from the PR discussion. That report compared the installed unmodified public ModSecurity v3.0.17 API with Rust at `f32c3daf762409f2409ee8d0a680a9eda1db924e`; it also source-built the same consumer at pre-fix parent `ea06f184db8425b3af56f8db8a527f9a75df5ad9`. Its historical results are kept separate from the current replay files.

Minimal rule file (only benign synthetic fruit-label pass/log behavior):

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:96401,phase:1,pass,nolog,skip:0"
SecAction "id:96402,phase:1,pass,log,msg:'fruit-longan',setvar:TX.fruit=longan"
```

Historical native result: load returned 2; on both POST and GET, phase 1 observed rule 96402 and `TX.fruit=longan`. Rust at the cited fixed-main endpoint and pre-fix parent rejected load with `line 2: invalid skip argument`. Changing only zero to one made both accept: POST skipped the longan action; GET observed 96402/longan. The cited comment also reports standalone-vs-conditional coverage, phase carry results and limitations; it is the authoritative full historical record.

The permanent test `conditional_zero_skip_is_a_noop_and_positive_skip_still_skips` checks POST/GET/POST fresh transactions, TX readback, positive skip behavior, and the paired fixture `conditional_zero.conf` adds a final `%{TX.fruit}` logdata readback. Current paired replay used installed pkg-config/runtime v3.0.17 without modifying its library, and shared physical fixture files. Exact commands and current raw outputs are in `rerun-commands.txt`, `native-after.txt`, `rust-after.txt`, and `summary-after.txt`. The paired harness processes GET twice; the Rust integration regression separately covers POST and GET. Missing, nonnumeric, signed, decimal, and overflow count cases remain covered by phase1 tests.

Scope: targeted ordinary skip count behavior only; no chains, skipAfter, suites, real policies, security tests, traffic, or instrumentation. No project-authored unsafe code or FFI is introduced/affected by this parser change; its indirect effects are confined to `compile.rs` rule loading and `evaluate.rs` conditional skip execution, protected by existing conditional positive-count and standalone phase-carry tests.
