# T-2229 combined author-side evidence

Participating Designer agent-5269 measured AFTER at exact detached source endpoint `07b7017b473a4aee5f8ca2f02b151f4247b6b46a`. This is author evidence, not independent review. BEFORE remains actual task fork `42f2c8a8056f3a69dced3375b68fd8c13b395bfe`. See README.md for original input provenance, public #1072 examples, reference version, normalization and limits.

## Continuity limitation

The prior turn's physical temporary directory did not survive workspace reset. The BEFORE source/input/raw-record archive `9edf4423-6f17-4f13-865f-95c175fef7f5` was restored byte-for-byte; all its SHA256SUMS passed before AFTER. Thus this is exact-byte continuity, NOT original inode continuity across turns. During AFTER both consumers' recorded input paths refer to this one shared restored input set. Native was not rerun: retained native BEFORE observations are compared without inventing new native execution. Both original consumers had used identical physical input files during paired BEFORE. No product files were edited. The AFTER source checkout was a fresh local shared clone detached at the requested endpoint, with two temporary public API examples added only there.

## Observed results versus assertions

Across 8 ordered transactions x FZ/BFZ/ABFZ:

| Path | B/F + ordered message parity with retained unmodified v3.0.17 | Known message assertions |
|---|---|---|
| BEFORE serialize_audit_serial | 9/24 | 24/24 |
| AFTER existing serialize_audit_serial | 9/24 | 24/24 |
| AFTER new serialize_audit_text_native | 24/24 | 24/24 |

All 16 selected B payloads match in every path. New Native Text F payloads match in all 24 observations, including status, header spelling/value/order and explicit zero headers. Original Serial F discrepancies remain in 15/24 observations, consistent with preserving the legacy path. Specifically public-10 becomes HTTP/1.0 202 and public-empty becomes HTTP/1.1 202 on the new path. No whole envelope parity claim: the new path is bounded Text, not Native full Serial A formatting. ABFZ supplies the same complete selected serial configuration but the new path renders its own Text envelope. Public messages and known positive/negative controls remain equal. Stage returns are retained as observed, not equated across API return types.

## Checks, commands and environment

Build: `cargo build --manifest-path /tmp/t2229-pairs/after/Cargo.toml -p modsec --example protocol_pairs --example protocol_pairs_native --locked`, dev profile, exit 0. Rust/cargo versions match BEFORE; scoped versions recorded in records/after-environment.txt. Six consumer executions exit 0. Product regressions, Clippy, rustfmt, coverage and safety not run by this Designer; author owns those checks.

Reproduce AFTER from the archive's source clients and input files (source clients differ only in selected serialization API and required public context type):

```sh
P=/tmp/t2229-pairs
git clone --shared /workspace "$P/after"
git -C "$P/after" checkout --detach 07b7017b473a4aee5f8ca2f02b151f4247b6b46a
test "$(git -C "$P/after" rev-parse HEAD)" = 07b7017b473a4aee5f8ca2f02b151f4247b6b46a
cp "$P/src/rust.rs" "$P/after/crates/modsec/examples/protocol_pairs.rs"
cp "$P/src/rust-native-text.rs" "$P/after/crates/modsec/examples/protocol_pairs_native.rs"
cargo build --manifest-path "$P/after/Cargo.toml" -p modsec --example protocol_pairs --example protocol_pairs_native --locked
for m in FZ BFZ ABFZ; do
 for kind in serial native; do
  bin=protocol_pairs; [ "$kind" = native ] && bin=protocol_pairs_native
  "$P/after/target/debug/examples/$bin" "$P/inputs/$m.conf" "$P/inputs/transactions.tsv" "$P/inputs/request-headers.tsv" "$P/inputs/response-headers.tsv" > "$P/records/after-$kind-$m.out" 2> "$P/records/after-$kind-$m.err"
 done
done
python3 "$P/compare.py" after-serial
python3 "$P/compare-native.py" after-native
```

Text normalization removes only the public A marker and single metadata line plus Z marker, then separates B/F at their blank line (bounded ordinary fixtures contain no embedded line breaks). It retains start-line and header payload octets exactly. Native and Serial normalization is unchanged. Full raw hex remains available, including framing not compared. Sources, fixed inputs and screened output only: no binaries, product checkout, cache, full environment, credentials, instrumentation, sinks, intervention calls, network traffic or broad suite/scenario execution. No missing-fact or arbitrary protocol behavior conclusion; no safety assessment. Original README limitations remain applicable.
