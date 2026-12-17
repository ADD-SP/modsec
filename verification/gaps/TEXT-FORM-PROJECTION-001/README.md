# Ordinary in-memory text projection evidence

This is author evidence for TEXT-FORM-PROJECTION-001, not an independent verdict.
The main baseline is `38e263ebe1d25c0c4ece2cc1f01225ca5fb36467`.
The public C++ client uses unmodified installed 3.0.17; the public Rust client
loads the identical rules and reuses the ruleset across identical garden bodies.
No network or input files are accessed by either client. Outputs contain synthetic
fields only. Native stderr is ordinary library warning logging; `native.raw`
retains all public return values, intervention and retained rule messages without
volatile diagnostic decorations. No instrumentation or custom callbacks are used.

## Reproduce from the repository root

```sh
python3 verification/gaps/TEXT-FORM-PROJECTION-001/generate.py
g++ -std=c++17 -Wall -Wextra -Werror \
  verification/gaps/TEXT-FORM-PROJECTION-001/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2543-native
/tmp/t2543-native > /tmp/t2543-native.raw 2> /tmp/t2543-native-stderr.raw
cp verification/gaps/TEXT-FORM-PROJECTION-001/rust-client.rs crates/modsec/examples/t2543_probe.rs
cargo run -p modsec --example t2543_probe --locked > /tmp/t2543-rust.raw
rm crates/modsec/examples/t2543_probe.rs
cargo test -p modsec --test request_body_contracts ordinary_text_projection --locked
python3 verification/gaps/TEXT-FORM-PROJECTION-001/check.py
```

The checker verifies retained snapshots; compare newly generated `/tmp` outputs
against retained `native.raw` and `rust-fixed.raw` with their CASE/MESSAGE lines.
It checks counts/phase outcomes as well as complete message order, not merely
intervention. `rust.raw` is empty because baseline failed loading;
`rust-baseline-build.raw` retains the load failure. `rust-fixed.raw` records the
repaired public-client run. Raw readback byte lists are not normalized.

## Narrow build provenance

- Reference source archive SHA-256:
  `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
- `pkg-config --modversion modsecurity`: `3.0.17`.
- Public runtime: `ModSecurity v3.0.17 (Linux)`.
- g++ Debian 14.2.0-19, 14.2.0; C++17; `-Wall -Wextra -Werror`.
- rustc 1.100.1 (20ddd0171 2026-11-25); cargo 1.100.1 (3acc79c0c 2026-11-05).
- rustfmt 1.12.0-nightly (cb1dc3302d 2026-12-11).
- Cargo.lock unchanged; inherited Linux flags, including warnings denied, retained.
- Scope: four benign synthetic cases, phases 1–3, 124 messages. No general proof,
  official suite, randomized verification or independent safety verdict claimed.
