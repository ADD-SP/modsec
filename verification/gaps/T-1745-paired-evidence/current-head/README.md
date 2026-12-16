# Task-head reproduction and checks

Author rerun on task head `c4b81d3a1847c316d39fc2dd1ed656ea68a5bacc`,
compared to `40053c237bb0751ea4a1d1b4020f764e2fd68432`. Rust builds used
separate target directories, `--offline --locked`, and `RUSTFLAGS=-D warnings`;
144 client invocations exited zero and normalized observations match the
participant's post-fix matrix (`normalized.json`). Native observations are the
participant's preserved original native v3.0.17 outputs; they were not rerun.
The command index preserves the complete actual Rust argv/cwd/status.

Additional cumulative-head checks (individual complete logs in `checks/`):

- `cargo test --workspace --locked`: passed.
- `cargo test --locked -p modsec --test method_units`: 20 passed.
- `cargo test --locked -p modsec --test source_map`: 5 passed.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed.
- `cargo +nightly fmt --all -- --check`: passed after applying rustfmt to the
  pre-existing unformatted assertion in `method_units.rs`.

These are author checks, not independent verification. Evidence does not
establish all §5.3 behaviors or resolve the explicit continued-rule syntax
limit described in the participant report.
