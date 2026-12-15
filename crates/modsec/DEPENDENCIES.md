# Dependency and PCRE2 audit

This component uses `pcre2` 0.2.11 (`pcre2-sys` 0.2.10), pinned by the workspace lockfile. The high-level crate is the only production dependency; Rust code in this workspace contains no direct FFI and no `unsafe` blocks. `pcre2-sys` supplies the native boundary. It uses `pkg-config` to locate PCRE2 where available and the `cc` crate for its bundled build path. A build therefore requires a compatible PCRE2 development installation or the native build prerequisites supported by that sys crate. This is synchronous; no async runtime is involved.

The `pcre2::bytes::Regex` wrapper compiles reusable byte-oriented patterns. The private matcher accepts byte slices, propagates compile/search errors (including engine limits), and returns optional capture byte ranges into the original subject; unmatched groups remain `None`. Callers must keep the subject alive while using those ranges. The wrapper owns compiled code and releases it through its Rust-managed lifetime/drop. Wrapper-owned compiled expressions are usable from shared rule sets; per-call match state is internal to the dependency. Do not add direct native handles or claim stronger thread guarantees than the wrapper API documents. If the wrapper reports an error, propagate it rather than treating it as no match.

Rulesets carry immutable PCRE limits. `SecPcreMatchLimit` defaults to 1000 and is applied when static expressions are compiled using PCRE2's `(*LIMIT_MATCH=...)` pattern option. Zero, malformed values, and limits above 10,000,000 are rejected; the latter cannot be enforced by this backend. `SecPcreMatchLimitRecursion` validates a positive integer but has no runtime effect: native v3.0.17 validates this setting but ignores it. This backend does not expose the PCRE2 match-context setter needed to apply either setting to dynamically compiled expressions or to increase limits. Do not interpret this as full ModSecurity limit compatibility. Captures, compilation errors and matching errors continue through the safe wrapper.

## Opt-in CRS compile self-test

Against the unchanged pinned checkout, run `MODSEC_CRS_ROOT=/opt/owasp-crs-4.31.0 cargo test -p modsec --test crs_regex_compile --locked -- --ignored --nocapture`. This test uses the generated SecRule syntax parser to identify `@rx` declarations and compiles static patterns only. It distinguishes successful and failed static compilations from skipped dynamic macro patterns; it does not match subjects, supply attack samples, or claim full CRS loading/compatibility. It only scans supported logical SecRule shapes in `.conf` files under `rules`; syntax outside that shape (including other file locations) is omitted. The observed run on the pinned CRS was 335 static successes, 0 errors, 0 dynamic skips. The test is opt-in; it is marked ignored in the ordinary suite; pass `-- --ignored` to run it and it fails clearly if the environment variable is absent.

## License obligations

The exact registry manifests for `pcre2` 0.2.11 and `pcre2-sys` 0.2.10 declare `Unlicense OR MIT` (verified from the unpacked crates.io registry sources in the locked Cargo registry cache). This is an SPDX OR expression: either license may be selected, subject to its terms; preserve upstream notices and applicable license texts. This does not audit all transitive packages; use the repository license policy for a full graph check.

## Reproducible source-age audit

The policy threshold is strictly more than 336 hours from publication, not update time, download time, or local cache timestamp. For every registry package/version in `Cargo.lock`, query the public crates.io version API, for example:

```sh
curl -fsSL https://crates.io/api/v1/crates/pcre2/0.2.11 | jq -r '.version.created_at'
```

Audit run 2026-12-14 UTC: exact-version crates.io API responses for every registry entry in this lockfile matched the lockfile checksums and showed publication more than 336 hours before the audit. The full locked registry inventory (`name version created_at checksum`) is:

| Package | Version | Published (UTC) | SHA-256 |
|---|---:|---|---|
| cc | 1.2.40 | 2025-10-03T09:41:16Z | e1d05d92f4b1fd76aad469d46cdd858ca761576082cd37df81416691e50199fb |
| find-msvc-tools | 0.1.5 | 2025-11-14T10:16:48Z | 3a3076410a55c90011c298b04d0cfa770b00fa04e1e3c97d3f6c9de105a03844 |
| jobserver | 0.1.32 | 2024-07-23T15:45:58Z | 48d1dbcbbeb6a7fec7e059840aa538bd62aaccf972c7346c4d9d2059312853d0 |
| libc | 0.2.191 | 2026-10-16T22:56:46Z | 65cd87c9a6d60536580b316ad985726104730a5151c99845f2490428ef91240a |
| log | 0.4.35 | 2026-10-30T21:36:19Z | 5d15f86d12da44cd8d4ec3c73984537eb7f4cadcb9776a575a0a8a05ca11005c |
| pcre2 | 0.2.11 | 2025-09-25T18:28:09Z | 9e970b0fcce0c7ee6ef662744ff711f21ccd6f11b7cf03cd187a80e89797fc67 |
| pcre2-sys | 0.2.10 | 2025-09-21T15:28:41Z | 18b9073c1a2549bd409bf4a32c94d903bb1a09bf845bc306ae148897fa0760a4 |
| pkg-config | 0.3.34 | 2026-08-14T08:27:51Z | f6b464fbc74e149a392436b17d523f769e057cb6877f6a5c4618bc6f11800548 |
| shlex | 1.3.0 | 2024-01-22T05:15:15Z | 0fda2ff0d084019ba4d7c6f371c95d8fd75ce3524c3cb8fb653a3023f6323e64 |

The prior `cc`, `find-msvc-tools`, and `getrandom` failures were addressed: `cc` is pinned to 1.2.40, `find-msvc-tools` to 0.1.5, and `jobserver` to 0.1.32, whose older dependency graph no longer includes `getrandom`. `cargo test --workspace --locked` passed (8 tests). Re-run this exact-version audit after any lockfile change.

## Defensive detection operators

`@detectSQLi` and `@detectXSS` use the byte-slice APIs in `libinjectionrs` 0.1.1 as production runtime dependency; the project passes the transformed subject and consumes only its boolean detection result. This is a separate pure-Rust port (repository `https://github.com/saarw/libinjectionrs`, crate metadata identifies source revision `a43ca33fc7d05c55e91d5ea6b11d9cea81757b0b`); registry checksum is `b35e2042f461acc92e23665eaecdee7a403e08d7aaa41935dd6cd66c84209be1`, published 2025-09-03T14:34:24Z. Its crate metadata declares BSD-3-Clause; the packaged crate does not include the license text, so downstream redistributors must preserve the BSD-3-Clause notice from the upstream source distribution. It has no unsafe code according to its manifest lint and does not use FFI. Its lockfile additions (including build/dev dependencies pulled into the workspace lock) are pinned to releases older than 336 hours; see Cargo.lock and the publication-time audit performed for this change.

Selection matrix (assessment is limited to local API, metadata and build inspection):

| Option | Compatibility and lifecycle | Qualification/build findings | Decision |
|---|---|---|---|
| `libinjectionrs` 0.1.1 pure Rust | Accepts arbitrary bytes; stateless top-level SQLi/XSS detection returns bool, matching this operator's output need. No native handles or caller-managed lifecycle. | BSD-3-Clause, crate checksum and embedded VCS revision recorded above. Its README reports differential tests but also describes the port as AI-translated and lightly reviewed; treat maturity and broad equivalence as unproven. | Selected as best current byte-safe, non-FFI option; independent code review and semantic comparison remain required. |
| `barbacane-libinjection` 0.1.4 pure Rust | Similar byte-oriented bool APIs. | BSD-3-Clause; crates.io says published 2026-12-13, less than the mandatory 336 hours at assessment time, so it is ineligible now (not an incompatibility finding). | Not selected; reassess after age qualification if useful. |
| `libinjection` 0.3.8 FFI binding | Provides upstream C backend bindings; matching semantics likely closer, but ABI/build lifecycle need extra wrapper review. | Build script performs `git clone` of a pinned upstream commit during build and runs autotools/make/bindgen. This violates the no-build-time-download product constraint. | Rejected as packaged; a separately pinned, supplied, reproducible source build remains a viable future FFI route. |
| Supplied ModSecurity archive's `others/libinjection` | Contains C byte+length APIs, but the archive is a ModSecurity distribution. | Exact independent upstream tree boundary and redistribution notice/checksum verification are pending; do not copy ModSecurity adapter or private binaries. | Not adopted absent verified independent source boundary. |

This integration does not claim complete libinjection or CRS equivalence. Runtime detector outcomes have no error channel; invalid and empty byte slices are passed through to the backend, not silently converted to UTF-8. The normal fruit-label controls exercise the bool path and rule negation only. No adversarial detector strings or live traffic were used. No known-advisory result is claimed by this limited dependency selection review.

## Detector operator load frontier

On the configured intact CRS v4.31.0 tree, `@detectXSS` in `REQUEST-941-APPLICATION-ATTACK-XSS.conf:83` and `@detectSQLi` in `REQUEST-942-APPLICATION-ATTACK-SQLI.conf:46` now load through the public engine with the complete setup and lexical rule inclusion. The same load-only diagnostic proceeds to `REQUEST-949-BLOCKING-EVALUATION.conf:222`, where the current first error is a malformed action list. This is not full CRS loading, and no CRS transaction was run. The test asserts the observed next frontier so future load changes are explicit.

### SecTmpDir, SecDataDir and SecStatusEngine (v3.0.17)

The v3.0.17 parser recognizes all three directives but their parser actions are intentionally empty: temporary-directory storage is unsupported, data-directory storage has no effect, and status-engine telemetry is unsupported. The public native `RulesSet::load` comparison used only synthetic `/tmp/kon-inert` labels, with `SecAuditEngine Off`; no directory was accessed or created and no transaction, telemetry, network, or configured destination was used. On the installed `pkg-config modsecurity` 3.0.17 library, `SecTmpDir /tmp/kon-inert`, a quoted operand containing spaces, even an additional token, `SecDataDir` equivalents, and `SecStatusEngine On`, `Off`, or `Detailed` all load successfully. Repeats also load. Missing operands and an unknown directive reject. Rust mirrors this intentional no-effect compatibility: these recognized options require nonempty trailing text, do not consume external resources or affect runtime, and unknown directives remain errors. It does not claim validation of a filesystem path or a boolean-only status value. Native v3.0.17 public loading also rejects unterminated quoted operands and quoted operands immediately followed by junk; Rust applies generated operand-token grammar validation for those malformed forms while retaining the permissive recognized-option semantics.

## Recommended configuration load-only check

The intact pinned `crates/modsec/tests/data/modsecurity.conf-recommended` fixture lexes and parses all 31 active statements (`cargo test -p modsec --test recommended_config_syntax --locked -- --ignored --nocapture`). A separate load-only probe using `Engine.load(include_str!(...))` returns `LoadError` at line 247, `SecAuditLogParts ABIJDEFHZ` (`invalid or unsupported directive syntax`), after the previously-blocking storage/status options. This records a known load-scope limitation, not a successful full recommended-config load. No transactions were run.

## REQUEST-920 load frontier and FILES_COMBINED_SIZE

After adding numeric `FILES_COMBINED_SIZE` resolution from parsed multipart file payload byte lengths, the intact public-loader diagnostic `public_loader_smoke_for_intact_setup_and_lexically_included_rules` passes: intact setup + `REQUEST-920-PROTOCOL-ENFORCEMENT.conf` loads. The broader intact setup plus lexical `rules/*.conf` load now first rejects `rules/REQUEST-941-APPLICATION-ATTACK-XSS.conf` line 83 (`unsupported operator`). The standalone REQUEST-920 file still has its separate earlier unsupported setup/action diagnostic; this result is specifically the combined setup + REQUEST-920 load. The check is load-only; no CRS transactions were run. For a bounded benign control, unchanged public ModSecurity v3.0.17 passed `cd /opt/modsecurity-3.0.17/test && ./.libs/regression_tests test-cases/regression/variable-FILES_COMBINED_SIZE.json`, whose fixture's expected `FILES_COMBINED_SIZE` is 70. A public Rust API test uses those ordinary two file payloads and matches a numeric `@eq 70` rule; it also checks zero size for a text-only multipart form, malformed-body errors and transaction isolation. This is a targeted comparison of the value only, not a claim of broad multipart parity. No external traffic or security samples are involved.
