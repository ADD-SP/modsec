# Dependency and PCRE2 audit

## Typed CXX header-index bridge admission (2026-12-17)

The header-index projection uses exact `cxx` 1.0.195 (runtime) and
`cxx-build` 1.0.195 (build time), with existing `cc` 1.2.40 unchanged. CXX is
needed to replace the handwritten pointer/length transport with generated,
typed borrowed slices and an owned result; this is synchronous and call-local.
It does not link libmodsecurity or retain borrowed pointers. The admitted lock
contains 25 new registry package versions, with no removed or upgraded
versions; the complete exact-version source, checksum, publication-time,
license and advisory snapshot is retained in the dependency-admission evidence
for T-2056 (artifact `0f058abf-3140-448e-8fa1-7240b865afeb`). That snapshot
includes target-only and inactive lock entries. All were reported older than
336 hours at the recorded cutoff; provenance/checksums matched crates.io and
Cargo.lock. The advisory scan is a dated metadata snapshot, not a safety proof.

Only `foldhash` 0.2.0 needs an additional license-policy exception: CXX's
mandatory `foldhash ^0.2` dependency uses the Zlib license. This is not a
native zlib library. The narrow package-and-version exception is in `deny.toml`;
the general allowlist was not broadened. Preserve its upstream notice, copied
verbatim in `THIRD-PARTY-NOTICES.txt`. Do not infer license compliance solely
from the policy file.

This component uses `pcre2` 0.2.11 (`pcre2-sys` 0.2.10), pinned by the workspace lockfile. `pcre2` is the high-level production dependency for regular-expression matching; its `pcre2-sys` dependency supplies the PCRE2 native boundary. The project-authored Rust wrapper for PCRE2 uses the safe `pcre2` API and contains no direct PCRE2 FFI. Separately, the defensive `@detectSQLi` and `@detectXSS` operators use a project-authored FFI boundary to independent upstream libinjection; see “Defensive detection operators” below. A PCRE2 build requires a compatible development installation or the native build prerequisites supported by `pcre2-sys`. This is synchronous; no async runtime is involved.

The `pcre2::bytes::Regex` wrapper compiles reusable byte-oriented patterns. The private matcher accepts byte slices, propagates compile/search errors (including engine limits), and returns optional capture byte ranges into the original subject; unmatched groups remain `None`. Callers must keep the subject alive while using those ranges. The wrapper owns compiled code and releases it through its Rust-managed lifetime/drop. Wrapper-owned compiled expressions are usable from shared rule sets; per-call match state is internal to the dependency. Do not add direct native handles or claim stronger thread guarantees than the wrapper API documents. If the wrapper reports an error, propagate it rather than treating it as no match.

Rulesets carry immutable PCRE limits. `SecPcreMatchLimit` defaults to 1000 and accepts native unsigned decimal configuration from zero through `u32::MAX`, including leading zeroes and ASCII-case-insensitive directive names. Zero selects the backend default (no injected pattern limit). Nonzero policy is retained for static and macro-expanded operator expressions using PCRE2's `(*LIMIT_MATCH=...)` pattern option. Budgeted compilation attempts JIT, as native v3.0.17 does; the safe dependency falls back to its interpreter when JIT is unavailable. Their limit accounting differs, even on short ordinary inputs. `RuleSet::pcre_match_limit()` exposes the requested configuration. **Remaining runtime limitation:** the pattern option cannot raise the backend's default match-context ceiling (10,000,000 in this image); full enforcement of larger requested values requires a match-context setter not exposed by this dependency. For values above `i32::MAX`, the injected option uses `i32::MAX` to avoid PCRE2's conservative decimal pattern parser near `u32::MAX`; the backend default ceiling still dominates. The exact requested value is retained, not represented as fully enforced. Expanded operands preserve the original expression's ruleset policy. `SecPcreMatchLimitRecursion` validates an unsigned integer but has no runtime effect; this change does not extend or independently confirm that directive's compatibility. Standalone `regex::Regex::new` retains its existing interpreter configuration. Captures, compilation errors, and matching errors continue through the safe wrapper. This is partial support, not full limit/error-path compatibility; see `verification/gaps/PCRE-LIMIT-001.md`.

## Opt-in CRS compile self-test

Against the unchanged pinned checkout, run `MODSEC_CRS_ROOT=/opt/owasp-crs-4.31.0 cargo test -p modsec --test opt_in_upstream_syntax --locked -- --ignored --nocapture`. This test uses the generated SecRule syntax parser to identify `@rx` declarations and compiles static patterns only. It distinguishes successful and failed static compilations from skipped dynamic macro patterns; it does not match subjects, supply attack samples, or claim full CRS loading/compatibility. It only scans supported logical SecRule shapes in `.conf` files under `rules`; syntax outside that shape (including other file locations) is omitted. The observed run on the pinned CRS was 335 static successes, 0 errors, 0 dynamic skips. The test is opt-in; it is marked ignored in the ordinary suite; pass `-- --ignored` to run it and it fails clearly if the environment variable is absent.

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

`@detectSQLi` and `@detectXSS` use a project-authored Rust/C ABI wrapper around independently vendored upstream libinjection v4.0.3. Full source identity, exact file boundary, checksums, license and known-advisory metadata are recorded in `vendor/libinjection/ORIGIN.md`. This source is independent of ModSecurity; no libmodsecurity API, source or binary is linked. `build.rs` compiles the pinned C sources and `detector_abi.c` into the crate with `cc`; it does not download sources at build time. The Rust caller supplies a pointer and byte length; empty input is represented by a live one-byte local region with logical length zero. SQLi output uses an explicit capacity parameter: the bridge rejects capacities below 8 before writing, calls upstream into a local 8-byte array, bounds the NUL scan to that array, and copies only the terminated result. This extent follows the pinned state member `fingerprint[8]`; the folding implementation limits tokens to `LIBINJECTION_SQLI_MAX_TOKENS` (5), then writes NUL at the token count. The exported upstream helper itself takes an un-sized `char[]` and uses `strcpy`, so the project bridge supplies exactly the full destination extent implied by the pinned state rather than relying on caller-provided slack. Rust maps non-boolean results to a transaction error, not a no-match. The pinned public header documents length-delimited inputs and a fingerprint as “8+ characters”; it does not itself establish concurrency/reentrancy or pointer non-retention. Native local state and synchronous return are implementation observations only. Consequently §6.4 non-retention and thread-safety evidence remains incomplete; do not describe this FFI as cleared or merge-eligible on that basis.

Selection matrix (assessment is limited to local API, metadata and build inspection):

| Option | Compatibility and lifecycle | Qualification/build findings | Decision |
|---|---|---|---|
| Independent libinjection v4.0.3 source | C length-delimited APIs; pinned simple functions use local state in inspected implementation. No public-header promise against pointer retention or concurrency/reentrancy guarantee has been established. ABI uses `char*`, `size_t`, `enum injection_result_t`, mapped through the project C bridge to pointers, `usize` and fixed C integer results. | Upstream tag/commit/tree and distributed-file hashes verified; BSD-3-Clause COPYING included. GHSA-r97g-xfh2-h3jj lists <=4.0.2 affected and 4.0.3 patched. Builds locally with the C compiler and `cc`; product build does not download or install. | Selected source; independent FFI reviews and per-object §6.4 evidence remain mandatory. |
| `libinjection` 0.3.8 FFI binding | Similar upstream interface, but generated wrapper lifecycle. | Build script runs `git clone` of a pinned commit and autotools/make/bindgen during build, violating the no-build-time-download constraint. | Rejected as packaged, not API-incompatible. |
| `libinjectionrs` 0.1.1 pure Rust | Byte-slice bool API; no crate-level unsafe/ABI. | BSD-3-Clause metadata, but package lacks license text. README describes an AI-translated, lightly reviewed port. `cargo audit` found three serde_json build-dependency advisories (RUSTSEC-2026-0650, -0649, -0659); this candidate was removed from the product lockfile. | Not selected; maturity/equivalence and advisories make patched upstream source stronger. |
| `barbacane-libinjection` 0.1.4 pure Rust | Similar byte-oriented bool API. | BSD-3-Clause; published 2026-12-13, under 336 hours at assessment time, so not qualified. | Not selected; no incompatibility conclusion. |
| Appendix A archive's libinjection v4.0.0 subtree | Verified upstream commit/tree source, including archive bytes. | BSD-3-Clause; GHSA-r97g-xfh2-h3jj lists versions through 4.0.2 affected. | Not selected; patched v4.0.3 is preferred. This is not a source-feasibility blocker. |

This integration does not claim complete CRS equivalence. The upstream `injection_result_t` exposes false, true and error; the wrapper preserves backend error as a transaction error. Fruit-label controls, empty/binary subjects and rule negation exercise the adapter without adversarial detector samples. No live traffic was used. The advisory lookup is limited to the recorded GHSA and does not prove no other advisories exist.

## Detector operator load frontier

On the configured intact CRS v4.31.0 tree, `@detectXSS` in `REQUEST-941-APPLICATION-ATTACK-XSS.conf:83` and `@detectSQLi` in `REQUEST-942-APPLICATION-ATTACK-SQLI.conf:46` now load through the public engine with the complete setup and lexical rule inclusion. The same load-only diagnostic proceeds to `REQUEST-949-BLOCKING-EVALUATION.conf:222`, where the current first error is a malformed action list. This is not full CRS loading, and no CRS transaction was run. The test asserts the observed next frontier so future load changes are explicit.

### SecTmpDir, SecDataDir and SecStatusEngine (v3.0.17)

The v3.0.17 parser recognizes all three directives but their parser actions are intentionally empty: temporary-directory storage is unsupported, data-directory storage has no effect, and status-engine telemetry is unsupported. The public native `RulesSet::load` comparison used only synthetic `/tmp/kon-inert` labels, with `SecAuditEngine Off`; no directory was accessed or created and no transaction, telemetry, network, or configured destination was used. On the installed `pkg-config modsecurity` 3.0.17 library, `SecTmpDir /tmp/kon-inert`, a quoted operand containing spaces, even an additional token, `SecDataDir` equivalents, and `SecStatusEngine On`, `Off`, or `Detailed` all load successfully. Repeats also load. Missing operands and an unknown directive reject. Rust mirrors this intentional no-effect compatibility: these recognized options require nonempty trailing text, do not consume external resources or affect runtime, and unknown directives remain errors. It does not claim validation of a filesystem path or a boolean-only status value. Native v3.0.17 public loading also rejects unterminated quoted operands and quoted operands immediately followed by junk; Rust applies generated operand-token grammar validation for those malformed forms while retaining the permissive recognized-option semantics.

## Recommended configuration load-only check

The intact pinned `crates/modsec/tests/data/modsecurity.conf-recommended` fixture lexes and parses all 31 active statements (`cargo test -p modsec --test opt_in_upstream_syntax --locked -- --ignored --nocapture`). A separate load-only probe using `Engine.load(include_str!(...))` returns `LoadError` at line 247, `SecAuditLogParts ABIJDEFHZ` (`invalid or unsupported directive syntax`), after the previously-blocking storage/status options. This records a known load-scope limitation, not a successful full recommended-config load. No transactions were run.

## REQUEST-920 load frontier and FILES_COMBINED_SIZE

After adding numeric `FILES_COMBINED_SIZE` resolution from parsed multipart file payload byte lengths, the intact public-loader diagnostic `public_loader_smoke_for_intact_setup_and_lexically_included_rules` passes: intact setup + `REQUEST-920-PROTOCOL-ENFORCEMENT.conf` loads. The broader intact setup plus lexical `rules/*.conf` load now first rejects `rules/REQUEST-941-APPLICATION-ATTACK-XSS.conf` line 83 (`unsupported operator`). The standalone REQUEST-920 file still has its separate earlier unsupported setup/action diagnostic; this result is specifically the combined setup + REQUEST-920 load. The check is load-only; no CRS transactions were run. For a bounded benign control, unchanged public ModSecurity v3.0.17 passed `cd /opt/modsecurity-3.0.17/test && ./.libs/regression_tests test-cases/regression/variable-FILES_COMBINED_SIZE.json`, whose fixture's expected `FILES_COMBINED_SIZE` is 70. A public Rust API test uses those ordinary two file payloads and matches a numeric `@eq 70` rule; it also checks zero size for a text-only multipart form, malformed-body errors and transaction isolation. This is a targeted comparison of the value only, not a claim of broad multipart parity. No external traffic or security samples are involved.

### Omitted-action chain continuation boundary (v3.0.17)

A raw public `RulesSet::load` probe compiled against the installed `pkg-config modsecurity` v3.0.17 (`g++ probe.cpp $(pkg-config --cflags --libs modsecurity)`) used this benign ordinary fixture:

```apache
SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:91,phase:1,pass,chain"
SecRule REQUEST_METHOD "@streq POST"
SecRule REQUEST_METHOD "@streq POST" "id:92,phase:1,pass"
```

Native result: `-1`; parser diagnostic at line 4: `Expecting an action, got: SecRule REQUEST_METHOD ...`. Replacing the middle omitted action field with an explicitly quoted empty list (`""`) returns `2` (accepted). The same omitted terminal continuation with no later SecRule is accepted and has its normal inherited chain effect (see `actionless_final_continuation_terminates_explicit_chain`). Further public native load-only measurement distinguishes boundaries: a later SecRule on the immediately next physical line rejects, as does an intervening comment; one genuinely blank physical line after the actionless continuation accepts a later rule. A blank line followed by a comment also accepts. A trailing space on the continuation line is not a blank line and does not change the rejection. The intact `REQUEST-949-BLOCKING-EVALUATION.conf` has exactly this blank-line separator after its actionless child and loads natively (42; empty diagnostic) and through Rust `Engine.load_file` after this fix. Thus the grammar distinguishes omitted actions plus *immediate* following-rule boundary from an intervening blank line; explicit empty actions remain distinct. EOF acceptance and inherited chain effect remain covered. Scope is physical blank-line provenance from source framing into the compiler boundary check, with generated SecRule parsing retained; no file/rule-specific behavior. Evidence is load-only and uses synthetic fruit-labelled grammar controls plus the intact supplied config. No transactions were run through CRS.

These opt-in checks share the `opt_in_upstream_syntax` test binary while remaining individually selectable, for example `cargo test -p modsec --test opt_in_upstream_syntax crs_startup_syntax::public_loader_smoke_for_intact_request_949`. The default run executes only non-ignored tests. To select an ignored check explicitly, use `cargo test -p modsec --test opt_in_upstream_syntax -- --ignored <filter>`; do not enable ignored tests for the whole binary unintentionally.
