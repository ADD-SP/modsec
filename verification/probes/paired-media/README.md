# T-1319 paired response media/timing evidence

Local synthetic inputs only; no traffic, security payloads, malformed inputs, or request-side tests. Native source is the designer's client, Rust source is `crates/modsec/examples/response_media_timing.rs`. The exact same physical `shared.conf` and `inputs.tsv` were used by both API clients. The config includes Access On, allowed `text/plain`, 5-byte Reject and phase markers; it intentionally does not clear MIME types. The ordered fixture rows are at-limit selected media, one over selected media, one over another ordinary media. Both configured-list and empty-list variants were measured. `shared.conf` has the `SecResponseBodyMimeType text/plain` directive; `shared-empty-mime.conf` differs only by omitting that directive (an empty configured list). Each client loads each physical config once and runs the same three fresh transactions.

## Reproduction

From repository root, stable Rust 1.100.1:

```sh
RUSTFLAGS='-D warnings' cargo build --locked -p modsec --example response_media_timing
./target/debug/examples/response_media_timing verification/probes/paired-media/shared.conf >verification/probes/paired-media/rust.stdout 2>verification/probes/paired-media/rust.stderr
```

Rust client reads the shared config and uses the three fixture tuples in file order. Native source was compiled and run by the participating designer against installed public ModSecurity v3.0.17; use their archived native stdout/stderr and build logs, not the prebuilt binary. Designer's original reproduce script is retained as text for command context and is not required for Rust replay.

## Results / boundaries

`native.stdout`/`native-empty-mime.stdout` are the reference observations; `rust.stdout`/`rust-empty-mime.stdout` are author self-tests. Native append API handles size rejection at append and reports an empty API-retained body while caller source remains unchanged. Rust attach API is a distinct pure attachment; explicit phase 4 reports `ResponseBodyRejected` but `Transaction::response_body()` continues to expose the borrowed original bytes. Both reject selected oversized body in phase 4 semantics and both withhold its body-dependent P4/P5 rule markers after rejection; native reports a disruptive append-time 403 intervention; Rust reports phase-4 status 403. Native phase 4 still runs unconditional marker after append rejection, while Rust phase 4 returns rejection before executing any P4 marker. Unselected oversized media: native append has no intervention and no body retained; Rust attach succeeds and phase 4 still reports rejection. This is the measured competing lifecycle/API result, not evidence to change Rust contract. Existing regression `crates/modsec/tests/response_body_limit.rs` asserting rejection independent of MIME filter remains unchanged. Prior MIME-selection docs also remain unchanged; don't infer body-size configuration is MIME-gated.

With the empty-list config, native append rejects both over-limit media types with intervention 403 and retains an empty API body; at-limit body phases inspect normally. Rust attachment remains successful and borrowed bytes remain visible; phase 4 rejects either over-limit body regardless of media. Thus empty vs configured list changes native append intervention for application/json (configured: no intervention; empty: 403), but does not change Rust’s phase-4 rejection or attachment result. This does not establish equivalent append/phase APIs. There is no request-side coverage. Native results are designer-produced, not independent confirmation. Rust results are author self-test. Exact captured output and environment are adjacent for both configs. `native.stdout` also records reference version; `/opt/modsecurity-v3.0.17.tar.gz` SHA-256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`. The native API's append lifecycle and Rust public attach/phase lifecycle are not identical calls.
