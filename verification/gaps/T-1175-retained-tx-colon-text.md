# T-1175 — Colon TX references in retained ordinary rule text

Status: implementation and local reproduction recorded; independent review pending. Scope is ordinary phase-1 rule message/logdata/tag fields, synthetic `fruit` labels, `pass,log` only.

## Counterexample and controls

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:117501,phase:1,pass,nolog,setvar:TX.fruit=pear"
SecRule REQUEST_METHOD "@streq GET" "id:117502,phase:1,pass,log,msg:'[c%{TX:fruit}d]|[d%{TX.fruit}d]|[m%{TX:missing}d]',logdata:'[c%{TX:fruit}d]|[d%{TX.fruit}d]|[m%{TX:missing}d]',tag:'fruit-%{TX:fruit}'"
```

The first simple statement assigns `TX.fruit` before the later matching rule; paired colon/dot expressions test retained text lookup, and absent `TX:missing` tests empty-result behavior. POST is the nonmatching-setter control: the retained fields contain `[cd]|[dd]|[md]` and `fruit-`. Fresh GET transactions are exercised by the Rust integration test to prove isolation and message retention.

## Native v3.0.17 observation

The unchanged local installation reports `pkg-config --modversion modsecurity` = `3.0.17`. Probe: `T-1175-native.cpp`; raw output: `T-1175-native.out`. Reproduce with:

```sh
g++ -std=c++17 verification/gaps/T-1175-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1175
/tmp/t1175
```

Both cases load two rules. GET yields `msg=[cpeard]|[dpeard]|[md]`, same logdata, `fruit-pear`; POST yields `msg=[cd]|[dd]|[md]`, same logdata, `fruit-`. Probe uses only local synthetic requests. No policy settings or security scenario.

## Rust regression and boundary

`crates/modsec/tests/retained_tx_colon_text.rs` asserts colon and dot expansion after phase-1 assignment, missing-member empty substitution, a fresh transaction, and nonmatch behavior. Run:

```sh
cargo test -p modsec --test retained_tx_colon_text --locked
```

The scoped implementation routes retained ordinary text's TX colon spelling through the existing general macro evaluation path. It does not alter static templates, defer expansion past the existing action point, add unknown-variable fallback, or change the host API. No other variable families or security behavior are claimed by this record.
