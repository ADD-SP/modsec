# T-1567 Rust post-change measurement

Author run: agent-3752, 2026-12-16 UTC. Source revision under measurement: `6bf004e8c26bf455d3ea040ae6fa64165871f657`; the probe was copied unchanged from the paired source bundle into `crates/modsec/examples/t1567_probe.rs` before the harness build. Product FFI code and test logic were unchanged afterward. Native observations are the same inherited raw v3.0.17 files used for pre-change measurement; native was not rebuilt or rerun here.

## Commands and environment

```sh
RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example t1567_probe
sh verification/gaps/T1567-native/reproduce-post-rust.sh
```

The script records each current Rust consumer invocation in `post-rust-*.raw` and stderr separately, using unchanged `request-none.conf`, `request-lowercase.conf`, `response-none.conf`, `response-lowercase.conf`, `original-cases.tsv`, `original-minimal.tsv`, and the exact original fixtures/configs. It uses the target project's Rust public API. The comparison is `python3 compare.py` run in a temporary directory after mapping only those post-run outputs to the paired comparator's input names; exact output is in `post-paired-summary.stdout`, `post-paired-summary.tsv`, and `post-paired-normalized.json`.

Rust: rustc/cargo 1.100.1, x86_64 Linux, stable debug build, `-D warnings`, locked Cargo dependencies, PCRE2 10.46. Native side: unmodified public ModSecurity v3.0.17 (`/usr/local`, archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`), Debian 13 amd64 GCC 14.2.0-19/libstdc++ (`__GLIBCXX__` 20250315), C++17. Environment and source inventories are in `environment.txt`, `rust-environment.txt`, `source-check.txt`, `native-pkgconfig.txt`, and `native-config-summary.txt`.

## Results

The four original configs, each with the same ten ordered transactions, now have 40/40 equal phase sequences and 40/40 complete ordered message/data matches; pre-change had 40/40 phase sequences and 36/40 message/data matches. The single minimal response reproduction now matches its phase sequence and full message/data log (1/1); before change the phase sequence matched but the message/data did not (0/1). The observed interleaved ordinary request/response action order, copied TX label, retained direct label, and log now match the inherited native raw observations in both none/lowercase configurations. The same fixed physical source inputs were used.

The expanded family is not an ordering result on Rust: all 56 rulesets load, but 48 nonempty transactions fail on existing `InvalidMacro("MATCHED_VARS_NAMES")`, and eight empty/fresh rows fail on existing `MissingVariable("MATCHED_VAR_NAME")`. Native completed all 56. These errors were preserved, not suppressed or replaced with successful outcomes. They block expanded-family claims and remain outside this fix.

This is author self-measurement, not independent verification or evidence of universal compatibility. No keyed, NAMES, chain, alternate platform, arbitrary-size, non-ASCII, security, or performance conclusion is made.
