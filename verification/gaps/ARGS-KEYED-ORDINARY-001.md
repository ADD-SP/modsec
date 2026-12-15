# ARGS keyed ordinary TX macro probe

- Category/status: bounded v3.0.17 oracle evidence; open for independent review.
- Scope: ordinary `TX` assignments using `ARGS_GET` / `ARGS_POST` keyed macros, colon and dot spellings, phase visibility and synthetic URL-encoded inputs only.
- Discovery: PR #345, original Designer evidence artifact `5e5cd1a9-48c3-46f9-bbe2-36c8c41a3b72` (tar archive). The original exact source, output and environment are retained alongside this record; they are recovered evidence, not a new rerun.

## Reproduction

Unmodified installed ModSecurity reports `ModSecurity v3.0.17 (Linux)`. Exact C++ source: `ARGS-KEYED-ORDINARY-001-probe.cpp`; exact captured output: `ARGS-KEYED-ORDINARY-001-native.out`; original environment and command capture: `ARGS-KEYED-ORDINARY-001-native.environment`.

Original commands (artifact environment):

```sh
g++ -std=c++17 -Wall -Wextra -pedantic /tmp/query_form.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/query_form
/tmp/query_form > /tmp/query_form.out
```

The source creates ten synthetic inputs: single, duplicates in both orders, absent key, uppercase key, mixed-case duplicate key, empty value, query-only, form-only, and fresh transaction. For each of six macro spellings (`ARGS_GET`/`ARGS_POST`, each with `:`/`.` and lowercase family names), it loads rules assigning the macro result to `TX:first` in phase 1 and `TX:second` in phase 2, then sets a label only when the resulting value equals red/blue/green/yellow. It records load and transaction API return values and direct TX observations. Requests are local synthetic API transactions; no HTTP network or security payloads.

Observed: all six spellings load (return 6). `ARGS_GET` resolves query values in both phases; `ARGS_POST` is absent before body processing and resolves form values in phase 2. Duplicate selection is last value in source order (`red&blue` -> blue; reverse -> red; analogous form values). Key matching is case-insensitive (uppercase and mixed-case probes return the lowercase-key value); absent and empty keys resolve as empty TX values and do not set a label. Query/form isolation and fresh-transaction absence are shown in captured output.

Boundary: this is probe evidence for the listed ordinary synthetic cases, not a complete ModSecurity compatibility claim. No header/cookie/file collections, encoded input, alternate content types, malformed body, persistence, security scenarios or live traffic are covered. It is not represented as a rerun on different inputs.
