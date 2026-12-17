# Requested exact-checkpoint AFTER refresh

Participating Designer agent-5269, author evidence only, not independent.

BEFORE endpoint is actual task workspace.base `42f2c8a8056f3a69dced3375b68fd8c13b395bfe`. Prior AFTER endpoint `07b7017b473a4aee5f8ca2f02b151f4247b6b46a` is retained without relabeling. This requested additional AFTER was actually built and executed at detached endpoint `c70f137426fa2f9893149a27ea742fc6a2ef5ca2`. Product source delta since prior AFTER in crates/modsec/src is formatting only; no claim that prior execution covered this newer SHA.

The previous scratch directory again did not survive the turn boundary. Restored combined artifact `abe45820-67fd-4728-ac9f-a1fa0fe80304`; all SHA256SUMS-combined entries passed before this execution. Inputs and client bytes are identical, but physical/inode continuity across turns is NOT preserved. Original BEFORE native executions used the same physical files as BEFORE Rust. No native measurement was repeated here. Retained original installed unmodified v3.0.17 observations are reused. No completed BEFORE case was repeated.

## Actual new observations

8 ordered fixed transactions x FZ/BFZ/ABFZ. New `serialize_audit_text_native`: 24/24 B/F plus ordered-message comparisons equal reference; 24/24 positive/negative message assertions pass. Existing `serialize_audit_serial`: 9/24 comparisons equal, 15 protocol-only differences remain; 24/24 message assertions pass. Selected B payloads are unchanged and equal in 16/16 rows. Required public examples now produce `HTTP/1.0 202` and `HTTP/1.1 202` on the native text path. Equal1.0/equal1.1, swapped protocols, explicit empty headers, negative HEAD/204 and fresh-positive transaction controls included. Full raw ordered observations are current-after-*.out; exact hex and separately normalized payloads in current-after-*-normalized.json. Comparison stdout distinguishes behavior equality from assertion results.

ABFZ is the full configured Serial control, not all possible audit sections; the new API is Text and no full-envelope parity is asserted. See README.md and AFTER.md for bounded scope, original source versions, public example provenance, normalization and other limitations. No arbitrary protocol/missing-fact or body/logging conclusion.

## Reproduction and separate check outcomes

Follow AFTER.md commands with checkout directory `current`, exact endpoint c70f137426fa2f9893149a27ea742fc6a2ef5ca2, and output label `current-after-{serial,native}`. Comparison invocations:

    python3 /tmp/t2229-pairs/compare.py current-after-serial
    python3 /tmp/t2229-pairs/compare-native.py current-after-native

Build: `cargo build --manifest-path /tmp/t2229-pairs/current/Cargo.toml -p modsec --example protocol_pairs --example protocol_pairs_native --locked`, default dev configuration, exit 0. Six executions using the shared physical inputs/{FZ,BFZ,ABFZ}.conf, transactions.tsv, request-headers.tsv, response-headers.tsv: all exit 0. Both comparison programs exit 0. Compiler/cargo/reference pkg-config versions retained in records/current-environment.txt; full build log retained separately. No source edits to primary /workspace. No product tests, Clippy, formatting, coverage or safety checks performed by Designer. No production implementation commits. No instrumentation, network, interventions, real data, credentials or environment dump. Archive excludes disposable product checkout, binaries and target directory.
