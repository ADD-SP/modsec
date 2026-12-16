# Ordered named-count observation follow-up

This is the source-only, author-side dossier for the shared comparison artifact `f83923d4-9473-4112-afab-a56b278e4582` (SHA-256 `91eccda2fc07abb16ef956c1d0621b9f949e1ec0328f8ac2e4e3146d3c186a0c`). It resolves artifact accessibility by checking in the permitted inputs, source, command harness, native/Rust stdout and stderr, and normalized comparison script. No executable or archive is included.

## Tested identity and environment

The original run's manifest identifies Rust source HEAD `82a6c661f7f8d85f62705817c4d39f620f4f2e70`; the follow-up was evidence-only and is not a post-change engine rerun. It used unmodified public ModSecurity 3.0.17 through `pkg-config`, `/usr/local/lib/libmodsecurity.so.3.0.17` (SHA-256 `e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0`), official source archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. Environment/version details are in `native/environment.txt`; dynamic loader overrides were present but their values were intentionally not collected. Rust build output is retained in `rust/build-current.{out,err}`. The artifact records an offline locked `-D warnings` build. Native toolchain and allowlisted optional build features are in the environment file. The shared artifact did not contain the Rust example source or complete checkout, so the recorded Rust build cannot be independently reconstructed from this checked-in dossier alone; this is an explicit evidence limitation.

## Inputs and reproduction commands

`source/` contains the exact synthetic GET/POST TSV fixtures, six rule configurations per method, and native/API harness used. All data are benign fruit labels, on localhost, with no network requests. The native command was `cd source && ./run.sh`. The recorded Rust procedure archived the tested checkout to an isolated directory and copied its public example source as `crates/modsec/examples/guava_public.rs`. The locked offline build command was:

```sh
CARGO_TARGET_DIR=/tmp/t1746/target-current RUSTFLAGS='-D warnings' cargo build --offline --locked -p modsec --example guava_public --manifest-path /tmp/t1746/current/Cargo.toml
```

The resulting example was run for each `method={get,post}` and `variant={minimal,on,off,unchanged,partial,miss}`, with the matching `.conf` and `.tsv`; exact invocation syntax and outputs are preserved in `source/run.sh`, `native/`, and `rust/`. `compare.py` parses records in order and checks 9 cumulative snapshots for every one of the 12 configurations. It asserts equality of ordered message tuples and TX maps: 108 snapshots and 216 assertions, all passed. Raw output is retained separately from normalized comparisons.

## Finding and limits

This evidence supports agreement of the ordered message and TX-map snapshots for these tested examples, including ordinary GET/POST named-count cases, multiMatch on/off, unchanged, partial, and miss. It does not compare native host return values (native `1` versus Rust `Continue`), nor assert any other behavior. It does not itself establish behavior at the current PR head or prove compatibility beyond these inputs. The engine fix and its existing regression tests are separately covered by the PR's implementation/test results. No `unsafe` or §6.4 object was exercised or changed by this evidence dossier.
