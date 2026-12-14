# CRS regression metadata index

`crs-index` performs a read-only inventory of YAML files beneath the supplied root. It records exact-byte SHA-256 digests, relative file paths, schema rule/test/stage identifiers and source-order ordinals, selected field-presence flags, classifications, and parse/read errors. It does not output payload values, execute tests, interpret assertions, send traffic, or compare behavior.

## Build and run

```sh
cargo build --locked
cargo test --locked
cargo run --locked -- /opt/owasp-crs-4.31.0/tests/regression/tests > inventory.json
```

The default root is the official CRS v4.31.0 regression tests directory. JSON ordering is deterministic: files are path-sorted and case/stage arrays preserve source order. Every YAML document in a stream is inventoried; each test carries its document `rule_id` when present, a zero-based `document_ordinal`, and its within-document test ordinal, so multi-document streams remain unambiguous. Symlinks are skipped. This is metadata accounting only; inventory success is not compatibility evidence.

## Scope and limitations

YAML is parsed as a generic tree solely to enumerate `tests` and `stages` and report opaque IDs and presence bits. Reported flags describe schema structure, not semantics. Empty/comment-only and non-case YAML files remain represented. Malformed YAML and invalid UTF-8 retain the file digest and a typed classification/error. Filesystem traversal failures stop the command. Payloads and expected outcome values are never emitted.
