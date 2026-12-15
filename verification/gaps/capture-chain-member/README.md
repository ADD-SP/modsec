# Capture ownership in chained rules

## Native evidence (ModSecurity v3.0.17)

Environment: Debian 13, `pkg-config --modversion modsecurity` = `3.0.17`; synthetic local requests only. The reproducible C++17 probe is `native_probe.cpp`; build and run:

```sh
g++ -std=c++17 native_probe.cpp -o native_probe $(pkg-config --cflags --libs modsecurity)
./native_probe
./native_probe explicit-child
```

The rule chain captures `apple` in its starter, requires `TX:1 == apple` in its second member, then matches `plum` in the child and assigns `TX.child=%{TX.1}`. A later independent ordinary rule denies when `TX:1 == apple`. Fixture pairs are apple/plum, plum/plum, apple/apple, and apple/pear.

Observed without explicit child capture: load result 3; apple/plum, apple/apple, and apple/pear reach the independent rule (intervention 452); plum/plum does not. With explicit child capture: same independent-rule outcomes. This demonstrates, for this synthetic probe, that starter capture remains visible to a later ordinary TX match after a subsequent link fails. This is distinct from whether a child can read the starter capture into its own TX assignment, which this probe does not establish. No security payloads or external traffic.

## Rust regression

`later_matching_chain_member_replaces_prior_member_capture` in `crates/modsec/tests/chained_rules.rs` covers starter apple / matching child plum capture precedence. `grouped_conditions_capture_only_on_complete_match` covers the grouped-condition failure behavior; it is not a direct regression for the separate native failed-link fixture above. The existing child-owned capture test covers child capture flowing to a later ordinary TX rule, not child access to starter capture.
