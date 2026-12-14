# Dependency and PCRE2 audit

This component uses `pcre2` 0.2.11 (`pcre2-sys` 0.2.10), pinned by the workspace lockfile. The high-level crate is the only production dependency; Rust code in this workspace contains no direct FFI and no `unsafe` blocks. `pcre2-sys` supplies the native boundary. It uses `pkg-config` to locate PCRE2 where available and the `cc` crate for its bundled build path. A build therefore requires a compatible PCRE2 development installation or the native build prerequisites supported by that sys crate. This is synchronous; no async runtime is involved.

The `pcre2::bytes::Regex` wrapper compiles reusable byte-oriented patterns. The private matcher accepts byte slices, propagates compile/search errors (including engine limits), and returns optional capture byte ranges into the original subject; unmatched groups remain `None`. Callers must keep the subject alive while using those ranges. The wrapper owns compiled code and releases it through its Rust-managed lifetime/drop. Wrapper-owned compiled expressions are usable from shared rule sets; per-call match state is internal to the dependency. Do not add direct native handles or claim stronger thread guarantees than the wrapper API documents. If the wrapper reports an error, propagate it rather than treating it as no match.

## License obligations

The wrapper and sys crate declare dual MIT OR Apache-2.0 licensing; transitive dependencies in the locked graph similarly publish permissive MIT/Apache-2.0 or ISC terms (verify the exact registry metadata for the lockfile in use). An OR expression means users may choose either offered license, subject to its notices and terms. Preserve upstream notices and include applicable license texts in distributions. This is an inventory, not legal advice. Before release, run the repository's approved `cargo-deny` policy and review every resolved package's declared license and source. No root cargo-deny configuration is introduced here because policy is being coordinated under issue #64.

## Reproducible source-age audit

The policy threshold is strictly more than 336 hours from publication, not update time, download time, or local cache timestamp. For every registry package/version in `Cargo.lock`, query the public crates.io version API, for example:

```sh
curl -fsSL https://crates.io/api/v1/crates/pcre2/0.2.11 | jq -r '.version.created_at'
```

Compare each returned `version.created_at` with the audit time in UTC, retaining the raw responses and calculation. The current checkpoint's earlier audit found locked versions younger than 336 hours (`cc`, `find-msvc-tools`, `getrandom`, `libc`, `log`, and `r-efi`, among others); therefore this lockfile is not cleared for the required age policy. The API requests from this turn were denied with HTTP 403, so no reproducible timestamps could be newly captured and no version substitution can honestly be certified. Do not use local registry cache dates as a substitute. Re-run the above audit when registry access is available and select compatible old-enough versions before treating the dependency gate as passed.
