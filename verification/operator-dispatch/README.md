# Ordinary operator-dispatch diagnostics (T-2665)

Only local garden-label synthetic transactions are used. No official regression
records, private suites, external traffic, native edits or instrumentation.
Reference: unmodified installed public v3.0.17 API and its original debug log.
`versions.txt` verifies pkg-config and the Appendix A release archive SHA-256;
`native.raw` also retains the runtime identity. The installed released
`src/rule_with_operator.cc` and `src/debug_log/debug_log.cc` were byte-compared
with their archive members (both equal). Existing inherited Cargo flags are used.

## Reproduction

```
bash verification/operator-dispatch/run.sh
cargo test -p modsec --test message_logging --locked operator_dispatch
```

The native client uses the same rule text as garden.conf, with only an explicit
relative debug destination/level added. It loads once and executes GET/POST/GET
against /garden; no network sockets are used. The Rust example selects the
public in-memory level-9 host channel without creating a diagnostic file.
Before evidence was obtained using the unchanged evaluator from assigned SHA
`e455c3896d8676feff5e6739f4a260fa61b47024` and this same example/input.
After evidence uses the bounded repair. Raw outputs are preserved in evidence/.

Minimum distinguishing condition: one REQUEST_METHOD @streq GET pass rule.
The fixture also includes a whole-TX comparison, absent literal TX comparison,
and downstream ordinary witness. Native emits four entries per transaction,
including absent selection. Baseline Rust emits zero entries; repaired Rust
emits the same four entries before their respective outcomes. POST differs only
in method match/delivery; later TX witness results remain unchanged. Both retain
ordered fern/lily/rose for GET and lily/rose for POST. No interference occurs
between the three fresh transactions.

`compare.py` normalizes native initialization boundaries into numbered
transactions, StrEq into Rust's string:Streq kind, target strings into static
family/selection kind, and parameter literals into configured byte lengths.
It compares the 24 ordered entry/outcome records, three phase outcomes and
ordered retained messages. Timestamps are ignored, not transaction boundaries.
It rejects empty evidence. Raw data is garden-only. Native value-level debug
records are retained as evidence but are not implemented or compared as a
parity claim. Host callback order is separately asserted permanently in Rust;
these two separate native output files do not prove cross-file callback order.

Permanent grouped tests cover Off/4/5/9, absent/empty TX, multiple candidates,
negation, transformed/dynamic URI, phases 1–5, borrowed buffers, skip/removal,
repeated phase calls, new-transaction isolation, unchanged effects, load errors,
operator errors, no recipient and callback unwinding. This is not full stream,
all selectors/actions, per-candidate, native wording or value-level parity.
Independent confirmation remains pending. See the §5.5 gap entry for scope.

## Author validation

On production head 1079b285460f327b0e63d8152d06b06ec9ac6a8d:
a genuinely clean container (clean=true, no preheat/shared sccache) passed
`cargo build -p modsec --lib --locked` with inherited production warning flags.
Job job-0000000000004709 separately passed
`cargo test -p modsec --test phase1 --locked` (the §2.1 regressions),
`cargo clippy -p modsec --all-targets --locked -- -D warnings`, and
`cargo +nightly fmt --all -- --check`.
Its message_logging run found five old exact-stream expectations missing the
new entries (253 passed). Those expectations now explicitly include the new
entries/counts, retaining all earlier ordering, filtering, identity and effect
assertions; `cargo test -p modsec --test message_logging --locked` passes
all 258 tests. The follow-up changes only tests and this validation record;
production build and phase1 evidence remain applicable. Formatting and
all-target Clippy are rerun for the changed test code. Independent confirmation
is still pending.
