# Paired Rust source observation (T-1691)

Both observations read the same ordered physical fixture files used by the native probe, `../native-ordered-evidence/fixtures/{on,before,default,after}.conf`, from disk (SHA-256s: `f0c10dc3ec2ca943399c61335dcc9ed0467a5fb160a63701231aed536ea289e2`, `14913a8d30b2d2ce124ef16d27a1f9bb750054e4a6b5156e9ae1abafb47ac96b`, `dfd260bee3f6bebde4046d6f95faf0bf38261c28720e93bf232c7ec429a83cee`, `5fa8997f85b431d92d4362c6658629595ba24914811052ac9bde2e023ed99862`). They were individually supplied to the same public `Engine.load_method_sources` candidate in source order. Requests were synthetic method `PEAR` or `PLUM` and URI `/fruit?fruit=PEAR` or `/fruit?fruit=PLUM`; three fresh transactions (hit, miss, hit) were created on the resulting ruleset. The exact small public-API probe and lockfile are in this directory. It was compiled separately at each revision with distinct `CARGO_TARGET_DIR`s and the same locked offline Cargo resolution (`Cargo.lock` SHA-256 `485bea3bbed5730d4436d2b3f7c29d618a4bd899eafccf409eda01cd57700c01`). No environment dump or live traffic.

## Before

- Source revision: `84ce5d1a00af37c691fd3d57280ca5c2eb05cbb6`
- Worktree: detached from the task's actual workspace base.
- Command: `CARGO_TARGET_DIR=/tmp/target-before cargo run --locked --offline --quiet --manifest-path /tmp/rust-paired/Cargo.toml`
- Probe dependency path: `/tmp/modsec-before/crates/modsec`; source IDs: `on.conf`, `before.conf`, `default.conf`, `after.conf`.
- Raw public result:

```text
load=error:default.conf: line 1: directive is outside the method-unit composition subset
```

No ruleset/transactions were published after this failed candidate.

## After

- Source revision: `90180eeb0e0a7b79aa0404f1aeee5542bb391d27`
- Command: `CARGO_TARGET_DIR=/tmp/target-after cargo run --locked --offline --quiet --manifest-path /tmp/rust-paired/Cargo.toml`
- Probe dependency path: `/workspace/crates/modsec`; same source IDs/texts, source order, request sequence, and arguments as before.
- Raw public result:

```text
load=ok
method=PEAR uri=/fruit?fruit=PEAR outcome=Continue rule_ids=[1100, 1102, 1200, 1202]
method=PLUM uri=/fruit?fruit=PLUM outcome=Continue rule_ids=[]
method=PEAR uri=/fruit?fruit=PEAR outcome=Continue rule_ids=[1100, 1102, 1200, 1202]
```

The `pass,log,t:lowercase` phase-1 default matches both ordinary rules around the declaration; PLUM misses; a fresh later PEAR transaction reproduces both IDs. This demonstrates only the declared synthetic method case, not general compatibility. Native paired run and detailed source/system/message readbacks are independently retained in sibling directory `../native-ordered-evidence/`.

## Clean exact-head checks

Clean container checked out `90180eeb0e0a7b79aa0404f1aeee5542bb391d27`, `clean=true`, no shared Cargo cache; Cargo lockfile and stable production compiler were used. Separate commands/outcomes:

- `cargo build --workspace --locked` — exit 0.
- `cargo test --workspace --locked` — exit 0, all workspace test targets and doc tests completed.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` — exit 0.
- `cargo +nightly fmt --all -- --check` — exit 0.

The cargo test output lists `tests/method_units.rs` and its default transformation regression as a run test target. No dependency was added or changed. Each result applies to the stated exact head; documentation/evidence-only follow-up does not alter Rust source.
