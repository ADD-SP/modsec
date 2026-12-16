# DEFAULT-ACTION-TX-SETVAR-001: phase defaults execute scalar TX assignments on matched rules

- Category: semantic difference; completed-phase table behavior implemented, awaiting independent review.
- Scope: explicit numeric-phase rules/actions; scalar `TX` assignment, increment, deletion, and ordinary runtime macro RHS expansion. No omitted-phase selection change.
- Discovered on: T-830 implementation checkout `4d0c6a30885dd7190cbdfcb770eab146ad2e7ec3`.

## Official observations

Designer agent agent-2211 measured installed unmodified public libmodsecurity v3.0.17 using only public APIs, no instrumentation or network traffic. Retained evidence artifact `9a21e190-599a-4f67-9a29-1b2659ccb048`, SHA-256 `cc4a31f99cbeaa89579f5ebdbc745696a5633bd95fa524007712e31bc21586ab`, contains exact configs, client, commands and full raw results. The following results are retained here so the evidence is not artifact-only: 40 complete explicit-phase configurations loaded once and reused for fresh PEAR, APPLE, PEAR transactions (120 records); all loads returned 4, parser errors were empty, and no transaction intervened. Matched phase-1/2 SecRule and SecAction received same-phase TX effects whether the default appeared before or after the target; cross-phase controls did not. For target-specific `TX.fruit=apple` followed by same-phase default `TX.fruit=pear`, the public TX collection and independent phase-3 reader both observed pear; the target's macro assignment to `TX.plum` observed empty before the default, and default-only `TX.melon=peach` appeared after. Without same-phase default, fruit remained apple and melon absent. APPLE misses left target/default state absent. Phase-2 effects were absent after `processRequestHeaders()` and visible after actual `processRequestBody()`. Unconditional SecAction ran for both methods. Rule message records confirmed inherited msg/logdata for matching same-phase targets. Native nuance: unconditional SecAction did not retain a target message record in this setup despite explicit log; no logging parity is claimed from TX parity.

Representative native replay command from the retained corpus: `client fixtures/rule-p2-after-specific.conf` (URI `/pear`, method sequence PEAR, APPLE, PEAR; phases use `processURI`, `processRequestHeaders`, `processRequestBody`, then phase-3 reader). The corpus supplies exact commands in `run.sh` and assertion script `check.py`; runtime and source provenance are recorded there. This is participating-designer evidence, not independent verification.

## Rust regression and implementation

`crates/modsec/tests/default_action_setvar.rs` preserves assignment/miss, repeated increment, explicit/default ordering, deletion, phase scope, fresh transactions, late-declared defaults, later TX reader, ordinary unconditional SecAction, phase-2 actual processing, runtime macro RHS, and rejected unsupported/malformed forms. Run with `cargo test --locked -p modsec --test default_action_setvar` (8 tests). The new positive case sets TX.seed only on a matching SecRule, inherits TX.copy=%{TX.seed}, asserts a subsequent TX reader, expanded ordinary message, GET nonmatch, and fresh-transaction isolation. Initial test attempt incorrectly expected default msg macro expansion; it was replaced with an ordinary rule message assertion.

The compiler stores supported scalar TX defaults in existing metadata and schedules them as ordinary typed `RuleAction::SetVar` actions after rule actions on the completed phase table, so the existing matched-rule action executor governs application even when the directive appears after the rule. Unsupported targets and malformed assignment forms are rejected rather than silently accepted. The new default-macro runtime shape has Rust end-to-end coverage but native runtime conformance remains pending. A bounded installed-native load probe (`pkg-config --modversion modsecurity` => `3.0.17`; `/usr/local/bin/modsec-rules-check /tmp/default-tx-macro.conf`) returned `Loaded 2 rules. Test ok.` This is load acceptance only and does not establish runtime behavior or default-vs-explicit order. Raw config SHA-256 `7f450ded079927569100f31ca072e9ca3b435fd8ea35c4a84aed6a40fd0d810d`; exact config is recorded in the implementer turn log. Chain/child semantics remain out of scope and are not inferred.

## Reviewer-accessible native evidence

The native probe archive is committed at `verification/evidence/T830-native-evidence.tar.gz` (SHA-256 `ca4fa95df3304e9e1dfaff91a609a2a8c3be7250e1f43b439f9354270c833feb`). It contains the measured fixtures, probe source, environment/version details, configure log, raw output and report. This in-repository copy makes the underlying evidence available to reviewers without artifact-service access.

On the current PR head, `RUSTFLAGS='-D warnings' cargo build --workspace --locked` completed successfully. No new dependencies or unsafe code are introduced in this increment.

### Macro-default increment probe (bounded)

- Native client: `/usr/local/bin/modsec-rules-check`; command: `modsec-rules-check /tmp/default-tx-macro.conf`.
- Version: `pkg-config --modversion modsecurity` => `3.0.17`.
- Raw configuration SHA-256: `7f450ded079927569100f31ca072e9ca3b435fd8ea35c4a84aed6a40fd0d810d`.
- Raw configuration:

```apache
SecRuleEngine On
SecDefaultAction "phase:1,pass,nolog,setvar:TX.copy=%{TX.seed}"
SecRule REQUEST_METHOD "@streq POST" "id:83031,phase:1,pass,nolog,setvar:TX.seed=pear"
SecRule TX:copy "@streq pear" "id:83032,phase:1,deny,status:432,log,msg:'observed %{TX.copy}'"
```

- Raw stdout: ` : /tmp/default-tx-macro.conf  --  Loaded 2 rules.\nTest ok.\n`.
- This checker establishes syntax/load acceptance only; it does not exercise transactions. Native runtime conformance for this added shape remains open. No default-vs-explicit ordering inference is made from this probe.
- Rust configuration is the permanent test `default_setvar_supports_runtime_macro_values_and_rejects_unsupported_targets` in the file above. It tests a matching SecRule, miss, subsequent TX reader, message and new transactions.
