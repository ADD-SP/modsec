# Ordinary bare query current captures (T-2613)

Scope: standalone positive phase-1 `ARGS_GET` regex rules with `capture`, no
chains, multiMatch, target additions, unions, keyed/patterned selectors, label
identity changes, dependencies, FFI or unsafe changes. All inputs are inert
fruit/garden text, valid local transactions with a standard Host header. No
external traffic, instrumentation, detector tests or broad suites are used.

## Design and observations

At baseline `7f5be465f5374f8285b21f6b00ab9a6496327863`, successful bare
query matches updated singular value/context but retained the first regex
capture. Subsequent captures therefore used the wrong physical subject, and TX
RHS expansions repeated that first capture. The fix retains successful
range/subject snapshots per physical occurrence and uses the existing replay
schedule. Final capture follows the final successful grouped occurrence,
including when no TX action needs replay. Collection order, labels, action
count/order and all other selector routes are unchanged.

`capture.conf`, `inputs.txt`, `native.txt`, `rust-before.txt` and
`rust-after.txt` retain nine fresh baseline/candidate observations. `effects`,
`no-effects`, `intervening`, `controls` use 13 transactions each; `transformed`
adds four. They cover grouped/interleaved/reversed distinct repeats, equal
repeats, one/no match, empty input/value, nonmatching suffixes, no TX actions,
per-occurrence capture RHS effects, intervening scalar capture overwrite and
preservation, unchanged keyed/string controls, and lowercase subject ownership.
No full-compatibility or native host-API equivalence claim is made. Rust host
readback, idempotence, transaction isolation and state-error assertions follow
the Rust contract, not a native host API differential.

The original two counterexamples in `retained.conf` / `retained-inputs.txt`
come from public #1256 comment **7824067638** at published SHA
`359c35df8d28426d08ee705cb162be096b91f48d`. `retained-native.txt` transcribes
that public observation (reverse full trace follows the explicitly retained
reverse order); this already-confirmed native step is reused, not rerun. The
Rust regression reproduces both cases and compares physical names, values,
trace order and captures after removing only the known `ARGS_GET:` qualifier
from both sides. Full observed Rust output is not normalized. Qualification is
the separate T-2608 change and is not implemented here. No other task's draft or
private fixture was accessed. T-2608's explicit old-capture residual assertions
will need capture-only integration updates once that PR is merged; do not
weaken its name/order assertions.

## Reproduction and provenance

Unmodified installed runtime: `ModSecurity v3.0.17 (Linux)`;
`pkg-config --modversion modsecurity`: `3.0.17`; released source read only at
`/opt/modsecurity-3.0.17`. Ordinary dictionary traversal in
`src/anchored_set_variable.cc` and its public header explains name grouping;
compatibility is judged by public transaction observations, not internal order.
Rust `1.100.1 (20ddd0171 2026-11-25)`, Cargo
`1.100.1 (3acc79c0c 2026-11-05)`. Inherited Cargo settings are unchanged.

```sh
c++ -std=c++17 verification/bare-query-capture/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/t2613-native
/tmp/t2613-native --version
/tmp/t2613-native verification/bare-query-capture/capture.conf \
  verification/bare-query-capture/inputs.txt
for name in effects no-effects intervening controls; do
  /tmp/t2613-native verification/bare-query-capture/$name.conf \
    verification/bare-query-capture/variant-inputs.txt
done
/tmp/t2613-native verification/bare-query-capture/transformed.conf \
  verification/bare-query-capture/transformed-inputs.txt
cargo test --locked -p modsec --test ordinary_macro_setvars bare_query_capture:: \
  -- --nocapture --test-threads=1
cargo +nightly fmt --all -- --check
```

The native runner prints only ordered supplied URI labels, retained rule IDs and
logdata; timestamps/addresses/random IDs are not collected. The native callback
is a no-op, not instrumentation. `native.txt` and `*-native.txt` are raw runner
output except the explicitly transcribed retained observation above. Original
nine-case Rust failure and success outputs remain separate. Exact-head build,
targeted ordinary regressions including §2.1, formatting and affected all-target
Clippy are reported separately on the PR. No coverage/closure claim replaces
independent validation. See `verification/gaps/T2613-bare-query-capture.md`.
