# T-2351 participating Designer BEFORE evidence

Author evidence, NOT independent review or acceptance. Measured by agent-5567.
Rust source endpoint: a85210313d11e716aa7dacc4864204c645cd2d40, actual T-2351 workspace.base, cloned into an initially clean disposable local checkout. Only a standalone public-API consumer was added there; production untouched. Installed unmodified pkg-config/runtime ModSecurity v3.0.17 is the reference. Compiled both consumers from retained source. Normal inherited Cargo configuration, locked dependencies; cache use allowed, not an uncached-build claim. See versions.txt and separate build logs. No product tests, Clippy, fmt, coverage or Safety tests performed by this measurement.

## Inputs and observations

Six fixed configurations, same physical .conf files and cases.tsv used by both consumers. Hashes/inodes checked before and after the final corrected paired execution; preserve these physical files for AFTER. Each config has its own native ModSecurity and RulesSet, Rust compiled ruleset, initially fresh in-memory state; four ordered independent transactions POST, GET without binding, PUT, GET without binding. Empty bodies and headers, /fruit-ledger, HTTP/1.1. Native requires a local connection setup with loopback metadata; no network calls. Rust does not have an identical constructor step and no rule reads connection data. Phases 1/2 only, no response/logging phase claim. No intervention calls.

Named binds apple via setrsc; altered binds pear; empty uses missing TX initcol expansion; initcol named is a binding mechanism control; absent has no binding; switch binds apple then rebinds pear in PUT. Two local storage members seed=lychee and pulp=guava. Missing member and impossible-fruit rules never match. URI predicate logs for every transaction; actual POST predicate logs only for POST, discriminating native processURI(uri,method,version) argument order. Initial request spelling and transaction order are read from the same TSV.

Both accept all six final configurations and complete 48 phase calls. There are 134 ordered public messages each with identical (config,transaction,rule id,message label) order. 64 retained logdata records differ. In named first POST, native direct rule 87506 exposes RESOURCE:apple::::seed|lychee; Rust exposes RESOURCE:seed|lychee. Native second member is RESOURCE:apple::::pulp|guava versus RESOURCE:pulp|guava. Pear label changes the native prefix, not Rust. Empty/absent native identities are RESOURCE:::::seed and RESOURCE:::::pulp; Rust remains RESOURCE:seed and RESOURCE:pulp. Switch PUT native seed prefix is pear. Values match. Same-rule TX copies followed by later SecAction and phase-2 readbacks retain the same identity difference. This is a public observable discrepancy, not an assertion about internal representations.

SecAction's own singular MATCHED_VAR_NAME/MATCHED_VAR fields are empty on both; the TX copied names/values retain the direct match. After nonmatch and missing-member checks, readbacks of actual RESOURCE values agree. Fresh no-binding transactions have no named-bucket values; absent/empty scopes retain unbound values across transactions on both. observe.py separately asserts counts, phase success, URI/POST witnesses and negative rules; its comparison records actual observed differences, NOT a passing compatibility assertion.

Raw stdout and stderr are retained. Normalization selects MSG rows only, preserving order, config, transaction label, rule id, msg and expanded logdata unchanged. Phase records remain raw because native 1 and Rust Continue have different representations; successful completion is explicitly checked, never treated as sufficient compatibility evidence. Native default warning log strings include only fixed synthetic labels/loopback, nondeterministic timestamps/IDs and paths; no audit/error-log semantic equivalence claim. Native m_rulesMessages and Rust tx.messages()/message_logdata_bytes are the comparison channels.

## Public source scope

Read #1109 discussion to next_offset=null and cited #1097 discussion in full. Public #1097 comment 7802315262 is prose without exact fenced rule/input bytes. No historical direct-resource fenced counterexample is supplied by those comments. These are new explicitly bounded ordinary synthetic controls, NOT a claim to reproduce unavailable historical bytes. No added-target replay, argument names, persistent disk storage, scenarios, official suites or corpus involved.

## Attempts preserved

attempt-empty records the initial setrsc missing-TX control: native accepts/executes it, Rust returns State(InvalidCollectionKey) and exits early. This is disclosed unsupported scope, not silently counted as paired passing coverage; final empty control uses supported initcol missing-TX. attempt-shared-native-engine records an adapter defect: a single native ModSecurity object shared across configurations retained prior unbound collection state unlike separate Rust rulesets. Corrected by creating a fresh native engine per configuration, then rerunning the pair. Those prior extra-message differences are not engine findings. create.py is initial source generation history, NOT final fixture reproduction; use retained final .conf files.

## Reproduction (source-only archive)

Extract to a local directory PAIR. Clone repository into disposable SRC; checkout exact endpoint. Do not edit production. Copy client.rs to SRC/crates/modsec/examples/resource_identity_pair.rs. Build using inherited settings:

```
c++ -std=c++17 "$PAIR/client.cpp" $(pkg-config --cflags --libs modsecurity) -o /tmp/t2351-native
cargo build --locked -p modsec --example resource_identity_pair --manifest-path "$SRC/Cargo.toml"
(cd "$PAIR" && sha256sum -c inputs.sha256)
/tmp/t2351-native "$PAIR" > "$PAIR/native.raw" 2> "$PAIR/native.stderr"
"$SRC/target/debug/examples/resource_identity_pair" "$PAIR" > "$PAIR/before.raw" 2> "$PAIR/before.stderr"
python3 "$PAIR/observe.py"
```

For AFTER use exact author-requested production checkpoint in another disposable clone, same retained client and physical fixtures. Record actual endpoint and build/run logs, and write after.raw/after.stderr. Never replace BEFORE records. No broad compatibility, metadata not exposed here, message wording, internal bucket identity, audit log, response, persistent state, expiry or deletion claim.
