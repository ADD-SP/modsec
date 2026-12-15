# T-1265 paired phase-one retained-tag fixture results

Scope: benign synthetic labels only; native ModSecurity 3.0.17 versus this Rust
implementation. The identical physical `rules.conf` and `inputs.tsv` in this
folder are used by the native client and the Rust regression. Native observations
and unnormalized stdout/stderr are preserved in `REPORT.md`, `raw.stdout`, and
`raw.stderr`; exact inputs and fixture SHA-256 values are in `SHA256SUMS`.

## Reproduction

Native: use the isolated v3.0.17 environment recorded in `environment.txt`,
rebuild the newly authored `client.cpp` with the compile and run commands in
`commands.txt`, from this directory. The participating designer's clean scratch
run completed successfully; `loadFromUri=3`, six transaction/phase returns were
1, matching POSTs retained message IDs 99011/99012/99013, and the final GET had
no messages. See `raw.stdout` for every tag byte as hex.

Rust: from repository root, run
`cargo test -p modsec --test rule_messages --locked
phase_one_tag_bytes_preserve_order_duplicates_empty_and_encoding_per_occurrence`.
The test loads this exact `rules.conf` using `include_str!` and iterates every
row of this exact `inputs.tsv`, decoding the supplied hex bytes directly. On
head `5ead61670f33f408482a3c039353dcdb420d7c23`, the test passed. It verifies
ordered duplicate tags, an empty-valued expansion versus no tags, Latin-1 and
UTF-8 repeated occurrences, absent versus present-empty `X-Missing`, retained
message values, and a fresh nonmatching transaction. This is the same ruleset
and same row inputs as the native measurement, not a reconstructed fixture.

## Comparison

All six rows agree on the observable retained tag bytes and occurrence counts:
Latin-1 `fruit:` tag bytes are `66727569743a70ea636865`; UTF-8 bytes are
`66727569743a70c3aa636865`. Two following occurrences retain `duplicate`,
then an empty expansion. The second message has one empty tag; the third has
zero tags. Repeats retain their respective encoding without cross-transaction
leakage. Absent and present-empty `X-Missing` both expand to an empty tag. The
fresh GET retains no messages. Message text is `fruit tags`, `empty tag`, and
`no tags`; native `m_data` is empty. Existing Rust ordinary message regressions
also continue to cover message and logdata preservation.

Native measurement was performed by a participating designer and is therefore
not an independent verification. It covers only these six synthetic rows and
ordinary phase-one retained tags; it does not cover audit sinks, callbacks,
other phases, or general compatibility. No production library, fixture-specific
branch, or lossy fallback was introduced.
