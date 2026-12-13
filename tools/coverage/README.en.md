# Coverage reporting

This standalone helper summarizes line coverage from the JSON export produced by `cargo llvm-cov --json`. It does not modify Cargo configuration, alter the export, or exclude any source based on its coverage.

## Usage

```sh
cargo llvm-cov --json --output-path /tmp/coverage.json
python3 tools/coverage/report.py /tmp/coverage.json --source-root .
python3 -m unittest discover -s tools/coverage/tests -v
```

Tests include a small real JSON export produced by cargo-llvm-cov 0.9.2 and cross-check its line totals against LLVM's own summary, alongside synthetic fixtures.

The installed cargo-llvm-cov 0.9.2 exposes JSON export through `--json` (also available as `cargo llvm-cov report --json`), not an `export` subcommand. Pass `-` instead of a filename to read JSON from standard input. Output is JSON with covered/total executable lines and percentage for each scope. A scope with no classified executable lines has `status: unavailable` and a null percentage; it is not reported as zero. `--source-root` additionally lists Rust files absent from the export. Exported source files that do not match a known scope are listed under `unclassified_sources` and omitted from scoped percentages; the overall percentage includes every exported source file, including unclassified ones. Resolve these lists before treating a report as complete.

## Scope mapping

Classification is path-based and case-insensitive. A recognized term may occur in any path component: `core`, `engine`, `transaction`, or `rule` maps to core rule engine; `lexer`, `parser`, or `syntax` maps to Lexer/Parser; `operator`, `transformation`, or `action` maps to operators/transformations/actions; `ffi` maps to FFI; `tools`, `verification`, or `coverage` maps to verification tools. A file can contribute to multiple scopes when its path matches multiple groups. The overall scope counts each classified source file once. Unknown sources are never silently assigned to a scope.

No coverage threshold is enforced by this utility. In particular, low-coverage files are retained in every applicable denominator.
