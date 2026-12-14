# Dependency and PCRE2 audit

This component uses `pcre2` 0.2.11 (`pcre2-sys` 0.2.10), pinned by the workspace lockfile. The high-level crate is the only production dependency; Rust code in this workspace contains no direct FFI and no `unsafe` blocks. `pcre2-sys` supplies the native boundary. It uses `pkg-config` to locate PCRE2 where available and the `cc` crate for its bundled build path. A build therefore requires a compatible PCRE2 development installation or the native build prerequisites supported by that sys crate. This is synchronous; no async runtime is involved.

The `pcre2::bytes::Regex` wrapper compiles reusable byte-oriented patterns. The private matcher accepts byte slices, propagates compile/search errors (including engine limits), and returns optional capture byte ranges into the original subject; unmatched groups remain `None`. Callers must keep the subject alive while using those ranges. The wrapper owns compiled code and releases it through its Rust-managed lifetime/drop. Wrapper-owned compiled expressions are usable from shared rule sets; per-call match state is internal to the dependency. Do not add direct native handles or claim stronger thread guarantees than the wrapper API documents. If the wrapper reports an error, propagate it rather than treating it as no match.

The wrapper uses its documented defaults: this project currently exposes no per-pattern PCRE2 option/configuration API and does not translate ModSecurity-specific regex flags. Compilation and matching are fallible; malformed patterns, native compilation failures, and PCRE2 match/depth/resource limits can return errors. The byte API avoids UTF-8 conversion for subjects, but pattern declarations supplied by the current Rust API are UTF-8 `str`. Capture ranges borrow the subject only by convention (they are owned numeric ranges); callers must not apply them to a different or shorter subject. No assertion is made that every ModSecurity PCRE2 setting or limit matches v3.0.17.

## Opt-in CRS compile self-test

Against the unchanged pinned checkout, run `MODSEC_CRS_ROOT=/opt/owasp-crs-4.31.0 cargo test -p modsec --test crs_regex_compile --locked -- --ignored --nocapture`. This test uses the generated SecRule syntax parser to identify `@rx` declarations and compiles static patterns only. It distinguishes successful and failed static compilations from skipped dynamic macro patterns; it does not match subjects, supply attack samples, or claim full CRS loading/compatibility. It only scans supported logical SecRule shapes in `.conf` files under `rules`; syntax outside that shape (including other file locations) is omitted. The observed run on the pinned CRS was 335 static successes, 0 errors, 0 dynamic skips. The test is opt-in; it is marked ignored in the ordinary suite; pass `-- --ignored` to run it and it fails clearly if the environment variable is absent.

## License obligations

The wrapper and sys crate declare dual MIT OR Apache-2.0 licensing; transitive dependencies in the locked graph similarly publish permissive MIT/Apache-2.0 or ISC terms (verify the exact registry metadata for the lockfile in use). An OR expression means users may choose either offered license, subject to its notices and terms. Preserve upstream notices and include applicable license texts in distributions. This is an inventory, not legal advice. Before release, run the repository's approved `cargo-deny` policy and review every resolved package's declared license and source. No root cargo-deny configuration is introduced here because policy is being coordinated under issue #64.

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
