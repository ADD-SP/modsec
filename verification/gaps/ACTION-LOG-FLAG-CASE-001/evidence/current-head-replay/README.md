# Paired public Rust replay: retained native Log fixture

The public Rust consumer is `client.rs`. Both executions read the same physical fixture, extracted unchanged from the retained native capture at `../native-capture.tar.gz` (`fixtures/000-review-Log.conf`; SHA-256 `b960530f4f99660dedf3b1cd52b94967c2605616bee046be68766b0a34330c34`). The fixture contains a synthetic ordinary fruit-label SecRule matching PUT, with `Log`, `msg:'case lychee'`, and `logdata:'crate=salak'`. This is not a security scenario.

The old endpoint was programmatically printed from `/opt/tasks/T-1807`: `1ea7a2698df212c8b26103a1d5bf4cb515a726e3`. The new PR checkout endpoint printed from `/workspace`: `0f2d89e5151ed03948a7742000c0402fff0ba269`. The same standalone Cargo client and manifest were used, changing only the `modsec` dependency path; exact command form:

```
cargo run --quiet --manifest-path /tmp/t1808-replay/Cargo.toml -- /tmp/t1808-replay/fixtures/000-review-Log.conf
```

`commands.txt` records extraction, dependency-path values, commands, and fixture hash. `raw-results.txt` preserves both runs. Old Rust rejected `Log` as unsupported; current Rust loaded and returned the message on both fresh PUT transactions and none on intervening PATCH. The paired replay was executed against the exact current PR checkout (not an earlier implementation revision). This establishes only the observed loading/request-header behavior for this one retained fixture and those methods. The fixture was previously captured from native v3.0.17, but this Rust replay itself does not execute native; it is not a fresh native-vs-Rust parity run. It does not establish `nolog`, arbitrary flag capitalization, SecAction/update semantics, ordering combinations, broad compatibility, or equivalence to any differently spelled review fixture.
