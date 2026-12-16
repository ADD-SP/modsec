# Exact-fixture public API replay

Actual public Rust consumer in `client.rs`; both runs read the same physical `fixture.conf` (SHA-256 `a584939d5e3c0e5ee5559ab7192de7d3e6b597ee11db670c9e0092a8514bd6ed`). Old checkout endpoint was printed programmatically as `1ea7a2698df212c8b26103a1d5bf4cb515a726e3` (`/opt/tasks/T-1807`); current PR endpoint was `d3107617b339816996ea9aa0743f9d6b91264f51` (`/workspace`). The fixture is a synthetic ordinary fruit-label SecRule matching PUT, with mixed-case `LoG`, and `msg`/`logdata` labels. It is not claimed byte-identical to the unavailable original public review fixture.

Commands (from repository root; manifest dependency path switched only):

```
cargo run --quiet --manifest-path /tmp/logclient/Cargo.toml -- /tmp/logclient/fixture.conf
```

Old endpoint rejected `LoG` as unsupported. Current endpoint loaded; independent fresh transactions yielded the message on matching PUTs and none on PATCH. Scope is this one loading and request-header behavior; it does not establish comprehensive v3.0.17 compatibility, update-action semantics, all flag spellings, or full cross-version parity. Raw outputs are adjacent. Author-side reproduction, not independent review. Native v3.0.17 was not part of this specific replay; prior retained native capture is separate evidence. Test command `cargo test -p modsec --test log_flag_case --locked` passed 5/5 at current endpoint.
