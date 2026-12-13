# compare-a

`compare-a` is a standalone, dependency-free Rust 2024 batch comparator for normalized lexer observations. It compares ordered token category, exact bytes, offsets, line/column positions, and ordered diagnostics (code, bytes, span). It is infrastructure only, not a ModSecurity lexer or a claim of compatibility.

## Input contract

Each side is UTF-8 TSV, one record per line; blank lines and lines beginning `#` are ignored. A batch must contain at least one case; empty/comment-only batches are malformed (exit 2), never an equality pass. A case begins with exactly one `case<TAB>ID<TAB>STATE` record. `STATE` is `complete`, `incomplete`, or `fault<TAB>reason`. It may be followed by:

* `token<TAB>ID<TAB>CATEGORY<TAB>HEX_BYTES<TAB>START<TAB>END<TAB>LINE<TAB>COLUMN`
* `diagnostic<TAB>ID<TAB>CODE<TAB>HEX_BYTES<TAB>START<TAB>END`

Offsets are zero-based half-open byte offsets; line and column are positive source coordinates supplied by the adapter. Hex is lowercase or uppercase pairs, empty is allowed. Records retain input order within each case. IDs/categories/codes/reasons cannot contain tabs. Adapters must preserve original observations separately and document any normalization used to produce these fields.

Run `cargo run --offline -- <reference.tsv> <candidate.tsv> <evidence.txt>`. Exit status is 0 only when every case was complete and equal, 1 for differences/missing cases, 2 for malformed input or I/O failure, and 3 when any comparison is unavailable because either side is incomplete or faulted. Precedence is `2` (input/I/O error), then `3` (any unavailable comparison), then `1` (differences), then `0` (all equal): a batch containing both a semantic difference and an incomplete/faulted case exits 3 regardless of case order. Automation must not count status 3 as success. Evidence includes both raw files and parsed differences; retain original adapter outputs alongside it for full provenance.

## Limits and tests

This initial lexer layer does not run either implementation, validate adapter correctness, normalize category aliases, or minimize inputs. It compares only observations declared `complete`; partial token lists cannot establish equivalence. It has no JSON support or streaming mode. `cargo test --offline` includes negative checks for order, positions, bytes, diagnostic payloads, malformed records, incompleteness, and faults.

## Next steps

Add provenance manifests and adapter schemas, build an independent ModSecurity/Rust observation adapter, then implement same-layer-preserving delta minimization. Parser, AST, and compilation require separate contracts and comparators; transaction comparison is out of scope.
