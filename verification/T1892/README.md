# T-1892 paired ordinary skip-count evidence

Versioned replay materials for the scoped synthetic comparison discussed in PR #946. The two public clients read the same `cases.txt` and `fixtures/*.conf`; fixtures use only inert fruit labels/TX assignments and ordinary pass/log observations. Native client uses the installed, unmodified v3.0.17 public API. No source instrumentation, real rules, live traffic, policy, or intervention is involved.

## Replay

Run from the repository root in an environment with Rust dependencies and the ModSecurity v3.0.17 development package installed. Check `versions-current.txt` for measured versions and digests. The native command is `g++ -std=c++17 verification/T1892/client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1892-native`; run `/tmp/t1892-native verification/T1892`. The Rust client is an example in package `modsec`; copy `client.rs` to `crates/modsec/examples/t1892_measure.rs`, then run `cargo run --locked -p modsec --example t1892_measure -- verification/T1892`. Compare results with `python3 verification/T1892/compare-current.py` after adjusting its documented input directory to `verification/T1892` (the originally measured directory was `/tmp/t1892`). The original commands and unmodified captured output are retained below.

## Observation and limits

The captured run compared 12 load outcomes and 20 fresh-transaction ordered observations. Counts 0/1/2 and 8, adjacent markers, explicit/omitted IDs, end-of-phase carry, malformed numeric syntax and fresh transaction isolation were covered. Both clients agreed on the retained labels and later TX readback. Native stages returned success; Rust phases continued. See `summary-current.txt`, raw outputs, and per-fixture files for details. The environment record verifies installed version and archive digest; it does not claim a reproducible rebuild of the native shared library. This is bounded author evidence, not independent verification or a broad compatibility claim. It does not cover chains, conditional actions, negative/overflow values, other phases, skipAfter, suites, or unrelated syntax.
