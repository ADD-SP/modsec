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

Classification uses explicit, case-insensitive repository path roots, not keyword heuristics. `crates/engine` maps to core rule engine; `crates/lexer` and `crates/parser` map to Lexer/Parser; `crates/operator(s)`, `crates/transformation(s)`, and `crates/action(s)` map to operators/transformations/actions; `crates/ffi` maps to FFI; and `tools/verification`, `tools/verify`, and `tools/coverage` map to verification tools. Roots are matched as exact consecutive path components (so `score_engineering` and `my_actionable.rs` do not match). A source matching more than one mapped root is rejected as ambiguous. Unknown sources are never silently assigned to a scope. Update this mapping explicitly if the repository's crate layout changes.

Malformed export structures and repeated canonical source paths are errors rather than partial reports. This includes aliases such as `a/../file.rs` and duplicates across data bundles; a repeated path is rejected instead of double-counted or overwritten.

No coverage threshold is enforced by this utility. In particular, low-coverage files are retained in every applicable denominator.
