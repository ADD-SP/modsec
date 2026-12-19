# Own-rule expiry logdata evidence (T-3424)

Only local synthetic transactions; reference is the installed, unmodified
ModSecurity v3.0.17. Provenance, linkage and tool versions are in `environment.txt`.
No instrumentation or dependency changes. Raw outputs are committed alongside
inputs; `rust-before-lib.out` is the actual author baseline failure at f0004632.

From the repository root:

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 verification/own-rule-expiry/native.cpp -o /tmp/own-expiry-native $(pkg-config --cflags --libs modsecurity)
/tmp/own-expiry-native verification/own-rule-expiry/original.conf
cargo run -p modsec --example own_rule_expiry_probe --locked -- verification/own-rule-expiry/original.conf
cargo test -p modsec --lib --locked ip_macro_in_own
cargo test -p modsec --test collection_state --locked own_rule_expiry_logdata
```

Repeat the two probe commands with each `{ip,global,resource}-{0,60,none}.conf`,
`updated.conf`, `bytes.conf`, and `global-colon-out-of-scope.conf`. The bytes probe
also takes an optional final `bytes` argument to supply `ff 25 7b 54 58 2e 66 72
75 69 74 7d 00` as the header value (otherwise `%{TX.fruit}`). Native uses a
no-op public server-log callback to avoid diagnostic noise; retained public
RuleMessage fields are printed without instrumentation. Rust also prints raw
logdata bytes. For ASCII cases, compare rule ID, message, logdata, tag and later
member readback, ignoring version/load/phase formatting. Invalid UTF-8 display is
lossy on the Rust string view; the byte API and raw native output retain bytes.

Known-answer checks: original own/later data are `d=pear` / `later=`; every matrix
own data is `pear|pear|plum|GET`, and later data is empty only for zero TTL;
updated data is `pear||plum`; bytes data contains two literal copies of the header
value followed by `plum`. Permanent API assertions cover these values. These
probes are observation clients, not a general comparison/normalization tool.

The gap record `OWN-RULE-EXPIRY-LOGDATA-001.md` defines bounded exclusions,
including the separately preserved GLOBAL colon macro-admission error. Tests
cover structured invalid-expiry errors, not equivalence of native error wording.
