# XML request-argument projection (canonical summary)

This document is the canonical user-facing summary of the simple XML argument-key change in PR #382. It supersedes that PR's original body (“unresolved” interpretation / no production fix) and earlier conflicting interim descriptions. It does not erase historical observations: the permanent §5.5 record `verification/gaps/XML-ARGS-LEAF-001.md` preserves the chronology, corrected and superseded evidence, root-cause investigation, and resolution.

## Behavior

For ordinary well-formed XML text leaves, Rust projects `ARGS` keys using the complete element path prefixed by `xml.`. Thus `<root><fruit>apple</fruit></root>` is keyed as `xml.root.fruit`; root-level `<fruit>apple</fruit>` is keyed as `xml.fruit`. Repeated same-path leaves retain their values and order. Keyed regressions check the evidenced key and reject the obsolete nested key. This is a focused compatibility correction, not a claim of complete XML compatibility.

## Evidence and implementation

The permanent record is [`XML-ARGS-LEAF-001`](../verification/gaps/XML-ARGS-LEAF-001.md) (§5.5). Production path handling and paired tests are in `crates/modsec/src/xml.rs` and `crates/modsec/tests/request_fields.rs`; native ordinary public-API source/output are `verification/gaps/xml-args-matched-name-log.cpp` / `.out`, plus `xml-args-leaf-native-matrix.cpp` / `.out`. The native matched-name observation distinguishes nested `xml.root.fruit` from the previously assumed `xml.fruit`; the single-root counterpart is `xml.fruit`. Earlier contradictory observations remain identified as historical or superseded in the permanent record; pre-fix Rust expectations are not evidence for the corrected behavior.

Reproduce focused regressions with:

```sh
cargo test --locked -p modsec --test request_fields xml_
```

The recorded integrated-head checks also include `cargo test --workspace --locked`, a locked workspace build with warnings denied, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo +nightly fmt --all -- --check`, and `git diff --check`. These are the PR's recorded checks, not a general compatibility proof.

## Limits

When XML text leaves exceed `SecArgumentsLimit` after accounting for query
arguments, the processor retains the accepted leaf prefix and reports a
request-body processing error. A phase-two rule can still observe that prefix.
The paired over-limit observations and their limits are recorded in
`verification/gaps/XML-ARGS-LEAF-001.md`.

Evidence and behavior are limited to simple, well-formed, local XML element text and ordinary in-memory public-API probes. Advanced XML, namespaces, malformed XML, DTD/entities, external resources, and instrumentation are excluded. The result makes no claim about broader XML processor behavior.
