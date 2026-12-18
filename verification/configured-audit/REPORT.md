# Configured concurrent audit persistence (T-2722)

Baseline d2672995639f1db0fa05c2ce44bb4bb8aa9081f6, post PR #1308.
Fresh ordinary public API apple/pear pair: native creates index.log and records
on processLogging, Rust accepts the same directives but creates neither on
process_logging. Inputs are embedded in reference.cc and the permanent
configured_audit_garden example. Raw baseline observations and environment are
adjacent. No native source changes or instrumentation, network, hooks or
non-private storage were used.

Commands:
```
c++ -std=c++17 verification/configured-audit/reference.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2722-native
/tmp/t2722-native > verification/configured-audit/native-baseline.txt
cargo run -p modsec --example configured_audit_garden --locked > verification/configured-audit/rust-baseline.txt
```

Design: preserve no-I/O configuration loading and the safe default TSV host
adapter. Add explicit host authorization of a private storage parent to RuleSet,
resolving the actual configured paths within it once. Its transactions then
serialize and persist selected records automatically at logging, using native HTTP
indexes, record append/reopen behavior and transaction-creation civil time.
No caller-created per-transaction sink or independent record root is needed.
Authorization is a Rust API integration boundary, not inferred from rule text.
Unsupported serialization must fail explicitly, not silently drop selected logs.
This task does not claim full serializer parity or close unrelated gaps.
