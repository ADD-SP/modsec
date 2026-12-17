# Source-only reproduction

Extract source bundle to any disposable directory ROOT (original ROOT=/tmp/t2274-pairs). Excluded: product checkout, binaries, Cargo target outputs. Obtain a local authorized source checkout and verify endpoint:

```sh
git clone --shared --no-checkout /path/to/local/source "$ROOT/base"
git -C "$ROOT/base" checkout --detach 3d5f6235fc27a3581554381b17b7be4092e966eb
test "$(git -C "$ROOT/base" rev-parse HEAD)" = 3d5f6235fc27a3581554381b17b7be4092e966eb
(cd "$ROOT" && sha256sum --check inputs.sha256)
bash "$ROOT/run.sh" before
python3 "$ROOT/compare.py" before
RUSTFLAGS='-D warnings' cargo build --locked --manifest-path "$ROOT/client/Cargo.toml"
```

`run.sh` compiles BOTH sources, then executes one native and Rust process per configuration. Rulesets reused across ordered transactions within each configuration. Local installed modsecurity pkg-config is required, v3.0.17. Inputs use connection 127.0.0.1:12345 -> 127.0.0.1:80; actual processURI(uri,method,"1.1"); Host fruit.invalid; optional X-Route/X-Label. Empty request/response bodies, no response headers, response status 200 HTTP/1.1. Both process connection then phases1-5. No intervention API. Sources retained under native.cpp, client/src/main.rs. Rust client path dependency ../base/crates/modsec.

AFTER on concrete checkpoint request: retain the SAME physical inputs; record their hashes/inodes, checkout only disposable base at exact production checkpoint, assert HEAD, build Rust from source and run `bash "$ROOT/run.sh" after-FULLSHA`. Script reuses measured native-before.tsv from unmodified installed v3.0.17 and runs only Rust transactions for AFTER; compile logs identify separate build activity. Do not regenerate inputs or substitute similar rule files. Compare script binds each raw message to case/tx/phase; normalized success and rejection mappings are described in report. Endpoint/source status must be recorded separately. Archived BEFORE files are not overwritten when using a distinct AFTER label.
