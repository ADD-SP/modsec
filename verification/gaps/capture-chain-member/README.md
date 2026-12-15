# Capture ownership in chained rules

## Native evidence (ModSecurity v3.0.17)

Environment: Debian 13, `pkg-config --modversion modsecurity` = `3.0.17`; synthetic local requests only. The reproducible C++17 probe is `native_probe.cpp`; build and run:

```sh
g++ -std=c++17 native_probe.cpp -o native_probe $(pkg-config --cflags --libs modsecurity)
./native_probe
./native_probe explicit-child
```

The rule chain captures `apple` in its starter, requires `TX:1 == apple` in its second member, then matches `plum` in the child and assigns `TX.child=%{TX.1}`. A later independent ordinary rule denies when `TX:1 == apple`. Fixture pairs are apple/plum, plum/plum, apple/apple, and apple/pear.

Observed without explicit child capture: load result 3; apple/plum, apple/apple, and apple/pear reach the independent rule (intervention 452); plum/plum does not. With explicit child capture: same independent-rule outcomes. This demonstrates that starter capture survives a later failed chain member and remains visible to a later ordinary TX match; it does **not** establish that a child can read starter capture into its own TX assignment. Per-member behavior in the Rust implementation is therefore limited to verified semantics; the probe also exposes this child-read question for follow-up. No security payloads or external traffic.

## Rust regression

`crates/modsec/tests/chained_rules.rs::chained_member_capture_is_owned_by_the_matching_member` covers ordinary starter capture visibility at the child. This probe uses a literal `TX:1` check and separately confirms capture state after an independently failed later chain child.
