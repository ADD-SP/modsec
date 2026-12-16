# Line-coverage source ledger (investigated checkout)

This is a first, declarative ownership map for interpreting integrated `cargo llvm-cov` **unexcluded line exports**. It is not a coverage result, does not state line counts, thresholds or complete accounting, and does not imply acceptance. Investigated checkout: `b213f6c2c7289e83306fc48d6fa5bc30638f6861`. Refresh this ledger whenever source membership or the workspace changes.

## Membership and ownership

Membership means tracked, maintained project-authored source potentially in scope; it is distinct from LLVM's executable-line denominator. LLVM may omit non-instrumented languages and declarations with no executable lines. Do not silently exclude uncovered code. Overlap is intentional; report per-scope lines with documented anchors, and deduplicate project totals by source path and line.

| Scope | Tracked source membership / anchor |
|---|---|
| Core rule engine | `crates/modsec/src/{compile,evaluate,statement,action_list,target_list,variables,collections,state,fields,sources,defaults,validation}.rs`; engine execution and compilation declarations in these files. |
| Lexer / parser | `crates/modsec/src/lexer.rs` (lexer declarations); parser implementation is in `statement.rs` and `compile.rs` (parser/compile entry points). |
| Operators / transformations / actions | `crates/modsec/src/operators.rs` (operator dispatch/types), `transformations.rs` (transformation dispatch/types), `action_list.rs` and action declarations in `statement.rs` (actions). These overlap core. |
| FFI | `crates/modsec/src/regex.rs`, `xml.rs`, `multipart.rs`, `request_body.rs`, `request_body_buffer.rs`, `cookies.rs`, `phrase.rs`, plus `crates/modsec/build.rs` and `crates/modsec/vendor/libinjection/src/**` (C implementation). Relevant ranges are FFI declarations/calls and C wrapper declarations; do not assign whole mixed files without source-line ranges in a detailed report. |
| Verification tools | Tracked `verification/**/*.rs`, `*.cpp`, `*.py`, Rust manifests/build scripts, including workspace members and nonmembers. This includes `verification/unit-replay`, `reference-regression`, `ordinary-labels`, `enrollment-readback`, and standalone probes. |
| Project-wide additional code | Tracked Rust examples, integration/unit/doc tests, build scripts and C wrappers outside the above paths; enumerate directly from Git rather than infer from Cargo workspace membership. |
| Third-party / archived evidence | `crates/modsec/vendor/**` is third-party, identify separately, never silently drop. `verification/**` evidence, copied upstream tests and archived artifacts are not automatically maintained executable project code; classify explicitly by path and purpose. |

These path sets are starting ownership declarations, not exclusive partitions. For mixed files assign function or line-range anchors from the investigated source and permit overlap where responsibilities cross. LLVM line exports alone cannot determine maintained-vs-archived status, ownership, language coverage outside instrumentation, generated-source provenance, function semantics, or whether an unexecuted line is feasible. Those require source review and explicit evidence. No coverage export or build was run for this documentation change; no measured results are available here.

## Repeatable static inventory

Run at the pinned checkout (or record the new SHA when refreshing):

```sh
git rev-parse HEAD
git ls-files '*.rs' '*.c' '*.h' '*.cpp' '*.cc' '*.py' '*.sh' 'Cargo.toml' 'build.rs' '*/build.rs'
git ls-files | grep -E '(^|/)(vendor|third_party|evidence|probes|gaps)(/|$)'
rg -n '^(pub )?(async )?(unsafe )?(fn|struct|enum|trait|impl|mod) ' crates/modsec/src verification --glob '*.rs'
```

Compare outputs against this ledger, verify workspace members from `Cargo.toml`, and inspect tracked C/C++/Python, examples, tests and build scripts. Record every unmatched path as classified (with reason) or **unclassified**; do not turn absence from an export into an exclusion. Generated code requires provenance and treatment documented separately. A future integrated coverage report should pin commit, exact command/configuration, exporter format, path normalization, language limitations, and this ledger revision; refresh membership and anchors against changed source before interpreting results.

## Validation performed

At the investigated checkout, `git ls-files '*.rs' '*.cpp' '*.py'` showed Rust under `crates/modsec` and numerous verification subtrees, plus tracked C++ probes. `git ls-files` also showed vendored `crates/modsec/vendor/libinjection` C sources. Workspace membership is not equivalent to all tracked Rust sources. The commands above are the repeatable inventory procedure; their output was inspected for these classes. This mapping is not an exhaustive symbol/range reconciliation and the remaining unclassified paths must be reported in any eventual measured inventory.
