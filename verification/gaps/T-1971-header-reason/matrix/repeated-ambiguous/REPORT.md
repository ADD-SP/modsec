# T-1971 exact repeated-field counterexample, post-fix

This is a finite, offline paired public-client observation for the precise two-matching-field source appendix in public PR #977 comment [#7783105394](https://github.com/ADD-SP/modsec/pull/977#issuecomment-7783105394), supplied from measurement #7782974235. That appendix states the original run was on `6473463031f9d61847c1b9d950a56417347c1850`; at phase 1, IDs 199701/199702 retained native `StrEq`, literal `saffron`, and variable `REQUEST_HEADERS:X-Tone`, with `m_reference=v48,7v32,7`, while both Rust explanations were `None`. The complete source, same physical config and row, command, and original ordered raw observations are in that public comment. It explicitly labels its extract as not a rerun.

## Current source-built pair

The product source endpoint is recorded in `endpoint.txt`, with production-source file hashes in `PRODUCT.sha256`. Both clients read the same physical `shared.conf` and ordered `input.tsv`; the first row is byte-for-byte the cited appendix's duplicate-repeat stimulus. The additional rows reverse the two spellings, use two identical spellings, match only one of a repeated key, miss both values, omit the field, and start a fresh positive transaction. Native is the installed, unmodified ModSecurity 3.0.17 (`pkg-config` and `whoAmI()`); Rust is compiled from this checkout's public crate, not an archived executable. No network, instrumentation, intervention, policy, credentials, security test or vulnerability testing is involved. All rules are benign ordinary fruit-label pass/log examples.

Versions: native `3.0.17` (`native-version.txt`; stdout identifies `ModSecurity v3.0.17 (Linux)`), rustc/cargo in their version files, and C++ `Debian 14.2.0-19` as reported by the toolchain used. Installed library SHA-256 recorded by the prior paired matrix is `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`; official source archive SHA-256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

Reproduction, from this directory, with production file hashes verified against the recorded source endpoint:

```sh
pkg-config --modversion modsecurity
c++ -std=c++17 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1971-repeated-ambiguous-native
RUSTFLAGS='-D warnings' cargo build --locked --offline --manifest-path Cargo.toml
/tmp/t1971-repeated-ambiguous-native "$PWD/shared.conf" "$PWD/input.tsv"
target/debug/matrix1971 "$PWD/shared.conf" "$PWD/input.tsv"
```

`reproduce.sh` verifies the product source files and bundle hashes, then compiles and runs both clients with captured output (default output directory `/tmp/t1971-repeated-ambiguous-target/run`). Its separate locked consumer lock resolves 38 registry packages, each an exact name/version/source/checksum entry in the product `Cargo.lock`; no dependency was added or changed. The observed run succeeded: native load result `4`, Rust load accepted; native runtime version 3.0.17. For each matching row, both clients retain phase-1 IDs 199701/199702 in order and phase-5 ID 199705; the Rust reason is available on each corresponding record. For no-match and absent rows, only the PATCH control 199700 remains. A new transaction starts at zero records each time. IDs, phases, configured message/logdata, transaction association and candidate facts are kept per record. Raw ordered snapshots and both stderr streams are retained in `native.out/.err` and `rust.out/.err`.

In native `m_match`, each duplicate-positive record reports StrEq/saffron/`REQUEST_HEADERS:X-Tone`; its measured public reference for the first row is `v48,7v32,7`. Rust's `RequestHeaderEqualsMultiple` carries two candidates in input order: `REQUEST_HEADERS:X-Tone` then `REQUEST_HEADERS:x-tone`, each with matched bytes `saffron`, plus expected bytes `saffron`. In the reversed row, that observed order reverses too; identical field spellings are both retained. This holds for IDs 199701, 199702 and 199705; it neither fabricates offsets nor identifies either candidate as a physical occurrence. The public source appendix's measured native reference is the same `v48,7v32,7` for its exact row; other row references are preserved raw in the observation file, not mapped to Rust spans.

The permanent shared-binary regression `request_header_reason_never_assigns_an_ambiguous_repeated_occurrence` exercises reversed input order and identical versus case-varied field names, checks ordered candidate names and byte content, message/logdata and phase association, fresh transactions, unique match among duplicates, and miss controls. Existing suite regression includes no matching rule/no reason cases. It does not expand reason support to transformations, dynamic operands, chains, other variables or general diagnostic parity. No product unsafe/FFI reachability changes; the new enum and candidate type are ordinary owned `Vec<u8>` Rust data. The source delta adds no `unsafe` object, FFI declaration/call or new unsafe reachability; ordinary reason construction only reads evaluator-produced bytes.

Checks for this endpoint are logged in the PR: targeted shared `rule_messages` tests, Clippy, nightly formatting and the locked source build/paired comparison. These measurements establish only the cited bounded observation, not general engine compatibility.
