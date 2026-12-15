# SETVAR-TX-BARE-001: bare TX setvar value

- **Category:** semantic difference (transaction-local state / later-rule visibility)
- **Status:** fixed in PR #283; requires independent post-merge confirmation before closure.
- **Discovered on:** PR #283 head `f5a2067447178fe3628859140481a33571ded513`.
- **Scope:** bare `setvar:TX.flag` on an ordinary TX variable. No claim about persistent collections or unsupported collections.

## Reproduction

Rules:

```apache
SecRuleEngine On
SecAction "id:45901,phase:1,pass,nolog,setvar:TX.flag"
SecRule TX:flag "@streq 1" "id:45902,phase:1,deny,status:459"
```

A benign GET `/` transaction was run through the public transaction APIs, twice independently with the same compiled rules. Reference command (from `/workspace`):

```sh
c++ -std=c++17 /tmp/bare.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/bare && /tmp/bare
```

`/tmp/bare.cpp` constructs `ModSecurity`, loads the rule string with public `RulesSet::load`, creates `Transaction`, calls `processConnection`, `processURI`, `processRequestHeaders`, and reads `intervention`. Environment: installed `pkg-config modsecurity` version `3.0.17`; source `/opt/modsecurity-3.0.17`; no network or external target.

Observed native output:

```text
load=2 err=
tx=0 headers=1 intervention=1 status=459
tx=1 headers=1 intervention=1 status=459
```

Thus the public reference loads successfully and bare setvar assigns a value matching `1`, visible to a later rule, in each separately created transaction. At the PR head, Rust regression `cargo test -p modsec --locked --test bare_tx_setvar` likewise observes later-rule denial and TX value `1`, and checks fresh-transaction isolation. This establishes the intended behavior but is not an independent Rust-vs-reference automated harness comparison. It does not test explicit assignment, empty/miss, unset, same-name update, invalid inputs, or all transaction state paths.

## Regression

`crates/modsec/tests/bare_tx_setvar.rs::bare_tx_setvar_assigns_one_for_later_rules_and_is_transaction_local` preserves the checked Rust behavior. Reproduce with:

```sh
cargo test -p modsec --locked --test bare_tx_setvar
```

Independent review should assess the measured scope and the remaining untested variants. Keep this record open pending independent post-merge confirmation.
