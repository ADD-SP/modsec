# Ordinary positive TX unions (T-2581)

Source: public #1191 comment 7822082676, integrated predecessor
2e5576aaa813d985b2db5e8543613d3bfdc25993. Assigned baseline:
e5e2147632c78517bb7d7f36f9da2c1a0a6cc5d9. The confirmed original native
literal-plus-pattern admission is reused, not rerun. No old artifacts or
historical reports were executed. #1240 target normalization is not edited.

## Design and actual results

Use the existing generated target grammar. Lower ordered TX literal/pattern
projections into the existing candidate/effect path without deduplication.
Patterns use stored spelling and native traversal; literals use query spelling
with caseless lookup. Snapshot candidates before effects. Keep single literal
lowering unchanged. No dependencies, public API, FFI or unsafe edits.

Eight fresh ordinary fruit configurations, POST/GET/POST each: native and
final Rust loads accepted; 24 transactions per side continue, no native
intervention. Ordered retained messages/logdata agree through phases 1/2/5.
Native callbacks agree with those records. Rust additionally asserts retained
TX trail and isolation. No Rust callback timing, audit serialization,
multiMatch, chains, arbitrary unions or full compatibility claim.
No instrumentation, external traffic, detectors or security checks executed.

Initial Rust diagnostic on the unmodified assigned baseline rejected all eight
unions at line 3 (before.out). Its harness intentionally continued after each
load rejection; the printed harness pass is not compatibility success.
before-inputs/ preserves its four-line inputs. Final inputs append phase-2/5
echo rules after the unchanged failing line. Final permanent regression
requires successful load. Each native .out is a new public-API execution of
the final input, not the original receipt. compare.py compares ordered retained
records and separately checks native callbacks.

## Reproduction

From repository root, inherited Cargo settings and locked dependencies:

    g++ -std=c++17 verification/tx-positive-union/native.cpp -o /tmp/tx-positive-native $(pkg-config --cflags --libs modsecurity)
    /tmp/tx-positive-native text verification/tx-positive-union/literal-pattern.conf

Repeat native command for each .conf, saving to its adjacent .native.out.

    cargo test -p modsec --test label_semantics --locked tx_positive_union:: -- --nocapture > verification/tx-positive-union/after.out
    python3 verification/tx-positive-union/compare.py

Initial diagnostic used the same Cargo command before implementation with
load errors printed and continued; final regression never suppresses errors.
Native source adapts the existing ordinary public client, not a test corpus.
Native runtime and pkg-config both report 3.0.17. Authentic installed release
source/build provenance reuses applicable public #1221 integrated receipt;
no installed library or release source modified. Versions: rustc 1.100.1
(20ddd0171 2026-11-25), cargo 1.100.1 (3acc79c0c 2026-11-05),
rustfmt 1.12.0-nightly (cb1dc3302d 2026-12-11), Linux GNU.
Build, selected regressions, Clippy and formatting are recorded separately
on PR at their checked revisions.

## Section 6.4 limits

Modified compile lowering and TxSelected evaluator are safe Rust.
Conservative indirect downstream objects: detector::detect_sqli,
detector::modsec_detect_sqli, detector::detect_xss,
detector::modsec_detect_xss. Driver notified; these ordinary tests provide no
Safety disposition. No unsafe contracts or dependencies changed.
