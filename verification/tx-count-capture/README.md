# TX count capture compatibility (T-2851)

Fixed reference baseline: `ebf56700fc911c6e59ed9756e267a952526f665f`.
`before/` retains pristine v3.0.17 and public Rust API observations on that
baseline, including the unchanged original witness from PR #1373 and ordinary
ID, key and value variants. No traffic or instrumentation is used.

The first coherent fix publishes successful TX-count regex captures before
condition negation and rule actions, using the existing runtime operand
expansion path. Unmatched groups retain prior values, as observed natively.
The three grouped `request_count::tx_capture` tests pass at this checkpoint.

Outstanding: standalone multiMatch round selection, capture snapshots and
observable metadata/effect replay are reproduced in the saved `rounds*`,
`string-rounds` and `numeric-rounds` cases and are being fixed separately.
The Gap remains OPEN pending that work and independent verification.

Reproduce: `OUT=/tmp/t2851-paired bash verification/tx-count-capture/reproduce.sh`.
The script uses only local synthetic inputs, the unchanged installed native
public API and the Rust public API. `SOURCE_ROOT` selects a fixed Rust checkout;
`WORK` selects a private temporary client build. Inherited Cargo settings and
locked/offline dependencies are retained. `generate.py` regenerates ordinary
fixtures only; the original witness is preserved unchanged.
