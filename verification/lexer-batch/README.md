# Offline lexer observation batch CLI

This isolated tool runs the T-006 `modsec-syntax` lexer against a TSV batch. It preserves input as bytes and emits raw token byte hex plus half-open byte spans and lexer diagnostics. It does not compare results, assign verdicts, or normalize output.

## Reproducible build and run

Use the exact T-006 revision `ef0dffc82d6ac680745c5335b09d096334155df3`, then run:

```sh
verification/lexer-batch/build.sh /path/to/extracted-T-006 cases.tsv
```

The script requires that exact Git revision when `.git` metadata is present and always verifies the staged `crates/modsec-syntax` file tree against a pinned SHA-256 digest. The tree digest also permits verification of a non-git source archive. Modified, missing, or additional crate files are rejected before compiling. The disposable Cargo project uses the explicit checkout path and is removed afterward; no machine-specific dependency path is committed. Each non-comment input row is `case-id<TAB>hex-encoded-source-bytes`; IDs must be printable ASCII (no tabs, control characters, or spaces). Output is TSV: token rows carry ID, type, start, end, token category, and exact byte hex; diagnostic rows carry ID, type, start, end, and lexer error kind. Every accepted case ends with an `ID<TAB>end-case` row, including empty inputs (which otherwise produce no token or diagnostic rows). Malformed rows fail the batch with a line-numbered error. Spans are zero-based half-open offsets in that case's original byte array. Empty input bytes are allowed. Output is streamed; if a later row is malformed or I/O fails, earlier complete output may already have been written. Treat output from any nonzero exit as partial/untrusted and retain the exit status; the CLI does not roll back or atomically publish output.

Reproducible tooling pins are Rust/Cargo/Clippy `1.100.1` (`rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, `clippy 0.1.100 (20ddd01716 2026-11-25)`) and rustfmt `nightly-2026-12-12` (`rustfmt 1.12.0-nightly (cb1dc3302d 2026-12-11)`). The scripts verify the installed versions and use `--locked`; the committed `Cargo.lock` is copied into the disposable project. Install those toolchains/components before running the scripts. `check.sh` additionally executes a normal staged batch and verifies its exact output, and checks malformed-input and stdout-write failure paths.

Mapping: lexer token categories are emitted verbatim by category name (`directive`, `word`, `quoted`, `whitespace`, `newline`, `comment`); token bytes and diagnostic kind are not rewritten. The underlying lexer is intentionally a limited scanner, not the full ModSecurity lexer. Its classifications and errors are observations only, not compatibility judgments. The CLI does not retain a separate raw input copy in output; the input TSV is the source record and should be archived alongside output.

Run tests and checks against the same explicit extracted checkout (the committed manifest's relative dependency is only a placeholder):

```sh
verification/lexer-batch/check.sh /path/to/extracted-T-006
```
