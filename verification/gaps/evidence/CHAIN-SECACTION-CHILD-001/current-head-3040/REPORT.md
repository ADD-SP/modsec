# Supplemental current-head paired-input run

## Subject and provenance

This is author-side supplemental evidence for PR #894's exact task head
`3040d42d346bd833b768168a1fb4fe3641a0e527`, not independent verification. It
closes the earlier report's specific limitation that the Designer's paired
Rust run stopped at `e34825987b74c599a27428b4293080ec73f6bb14`. The additional
commit only restores the chain reset across `SecComponentSignature` and adds
its typed-error regression; this run checks the whole existing fixture matrix
on the new exact head.

The physical native fixtures, `inputs.tsv`, C++ client, native v3.0.17 raw
observations, and Rust-before results are from the Designer's source-only
archive (artifact SHA-256
`178c198a7099ed41921832f112a0e2c88d0c7b4c868dad10dee2f739ee9275ad`). Its
native report and provenance remain in the parent evidence directory. The
archive's earlier paired report compares native and Rust base/fix, and
explicitly records that standalone SecAction message origin lines differ in
Rust. I reused those unchanged reference and base observations; native was not
rebuilt or rerun in this supplemental pass. No claim of independent native
confirmation is made.

All 13 identical physical configurations were run in `file` and `text` modes
against this current Rust revision. Each invocation loaded one ruleset and
processed the same seven ordered fresh transactions; host return/stage,
transaction snapshots, root IDs/member extents/order, ordered messages and TX
presence/value observations are retained verbatim under `raw/`. There were 26
invocations / 154 completed transactions. The inputs are ordinary synthetic
fruit query labels and pass/log effects only. The configurations include the
public #885 originals, explicitly labelled reconstructed child-after-action
case, named one/two/three-link controls, tail-only and completed chains,
explicit-ID/phase controls, ordinary default phase, and typed invalid orphan
and disruptive-child controls. The separate dangling two-member EOF case is
not included.

## Reproduction

On the author's primary checkout at the stated SHA, a clean source snapshot was
made with `git archive`; the inspected scratch-only public Rust API consumer
from the Designer archive was copied into that snapshot's examples directory.
No product source was changed to run the consumer. The exact build command was:

```sh
CARGO_TARGET_DIR=/tmp/t1751-target-head-3040 \
RUSTFLAGS='-D warnings' cargo build --offline --locked \
  --manifest-path /tmp/t1751-head-3040/Cargo.toml \
  -p modsec --example t1751_pair
```

Build passed. Each fixture was then run with the resulting executable in both
modes using the same physical `inputs.tsv`; the command form was:

```sh
/tmp/t1751-target-head-3040/debug/examples/t1751_pair \
  file|text <physical-config.conf> <physical-inputs.tsv>
```

The actual stdout/stderr files are under `raw/`. The recorded comparison was
run against the retained same-input native results:

```sh
python3 /tmp/t1751-pair/rust/compare.py
```

The checked comparison source is `compare.py` in the archived participating
bundle; it parses public readbacks and asserts load acceptance, group
root/identity/extent/order, each host/stage outcome, transaction sequence,
ordered messages (excluding only the separately reported source-line field),
TX presence/value, file/text agreement, and repeated-hit/fresh-state equality.
Its machine-readable output is `comparison.json`; actual summary stdout is
`comparison.stdout`. Native source-line and Rust message-origin differences
are retained in the comparison rather than normalized away. Specifically,
standalone SecAction messages still have Rust `origin=None`/line 0 where native
reports the declaration line. Therefore this is scoped agreement on chain
attachment and execution behavior, not complete observable-context parity.

## Outcome and scope limits

The comparison reports PASS for all 13 fixtures on current Rust: every native
accepted configuration is accepted with the same measured effective group
identity/extent/order and ordered message/TX behavior; both invalid controls
remain rejected; all 154 transactions complete; the separately retained
historical Rust base/fix comparison remains available in the parent report.
In the named three-link case the whole group runs ahead of intervening
independent actions, while those actions retain identity and relative order.
Hit, prefix miss, starter miss and repeated fresh transactions preserve the
measured TX presence/value distinctions. The documented SecAction origin-line
difference is the only intentionally separated observable field in this
comparison.

The consumer uses public APIs and does not inspect compiler internals. This is
not a new native run, independent review, §6.4 Safety assessment, official/CRS
run, random test, full malformed-placement matrix, or test of includes,
incremental loading, callbacks, audit/intervention, concurrency or other
phases. No FFI, `unsafe`, dependencies, network, live traffic or sensitive
inputs were involved.
