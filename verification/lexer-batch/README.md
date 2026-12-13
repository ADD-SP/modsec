# Offline lexer observation batch CLI

This isolated tool runs the T-006 `modsec-syntax` lexer against a TSV batch. It preserves input as bytes and emits raw token byte hex plus half-open byte spans and lexer diagnostics. It does not compare results, assign verdicts, or normalize output.

## Reproducible build and run

Extract the designated T-006 snapshot, then run:

```sh
verification/lexer-batch/build.sh /path/to/extracted-T-006 cases.tsv
```

The script creates a disposable Cargo project, injects the explicit checkout path, and removes the project afterward. There is no machine-specific dependency path committed in this repository. Each non-comment input row is `case-id<TAB>hex-encoded-source-bytes`; IDs must be printable ASCII (no tabs, control characters, or spaces). Output is TSV: token rows carry ID, type, start, end, token category, and exact byte hex; diagnostic rows carry ID, type, start, end, and lexer error kind. Every accepted case ends with an `ID<TAB>end-case` row, including empty inputs (which otherwise produce no token or diagnostic rows). Malformed rows fail the batch with a line-numbered error. Spans are zero-based half-open offsets in that case's original byte array. Empty input bytes are allowed.

Mapping: lexer token categories are emitted verbatim by category name (`directive`, `word`, `quoted`, `whitespace`, `newline`, `comment`); token bytes and diagnostic kind are not rewritten. The underlying lexer is intentionally a limited scanner, not the full ModSecurity lexer. Its classifications and errors are observations only, not compatibility judgments. The CLI does not retain a separate raw input copy in output; the input TSV is the source record and should be archived alongside output.

Run tests and checks against the same explicit extracted checkout (the committed manifest's relative dependency is only a placeholder):

```sh
verification/lexer-batch/check.sh /path/to/extracted-T-006
```
