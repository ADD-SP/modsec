# go-ftw 2.3.0 post-load semantics audit

This is source inspection, not execution of the Go loader. The container has no
`go` or `go-ftw` executable, so no claim of a per-fixture Go parse result is
made. The pinned source archive is `/opt/crs-reference/archives/go-ftw-2.3.0.tar.gz`,
whose SHA-256 is `e5f94d980cd6d75e1f9ba07b6bc81126f4725b92ee37ef94c80877fdd3bbdd98`;
the source files below are covered by `/opt/crs-reference/SHA256SUMS`.

## Confirmed post-load and accessor behavior

Inspection of `test/types.go` and `test/defaults.go` establishes these generic
transformations after YAML decoding:

* `postLoadTestFTWTest` derives a missing/zero top-level `rule_id` from the
  first decimal run in the filename, and assigns each test its one-based
  ordinal as `test_id` only when its decoded ID is zero. This is not a change
  to the source test's bytes or a reason to shift inventory ordinals.
* Each stage's input gets `autocomplete_headers=true` by default. Explicit
  `stop_magic` inverts that default; explicit `autocomplete_headers` wins,
  and both compatibility pointers are then populated with inverse values.
* When `headers` is non-nil and `ordered_headers` is nil, ordered headers are
  synthesized by sorting map keys. A present `ordered_headers`, including an
  empty list, suppresses this transformation.
* Legacy output `log_contains` / `no_log_contains` become regex assertions
  only if the corresponding modern regex and ID-list fields are absent.
* Accessors default nil method, URI, version, protocol, destination and port
  to `GET`, `/`, `HTTP/1.1`, `http`, `localhost`, and `80`; explicit zero port
  is retained. These are accessor values, not necessarily serialized YAML
  fields.

The source is `/opt/crs-reference/src/go-ftw-2.3.0/test/types.go` and
`test/defaults.go` (source checksums are respectively
`2ab301e4da818ce1e6f5b4eaf0fcbee9c633b9817a53d5e49a63ea69c80f1e7a` and
`8c98fb1fb9d7cf93a1ae796da4953540c52d463b9cb3594567d82c106838beb9`).

## Disputed identities disposition

`disputed_inventory_identities.json` contains 170 `(path, test ordinal,
original-file SHA-256, stage ordinal)` identities across 20 fixture files.
Prior byte-level verification found each disputed file's original bytes
unchanged; that excludes altered fixture bytes as a cause, but does not itself
prove field-level equivalence. The Go source semantics above are generic, but
this audit has not yet compared decoded fields of all 170 selected stages to
Go's schema loader. Accordingly every identity remains **held / unresolved**
under §5.5 (verification/adapter fault candidate); no quarantine is removed.
Per-case evidence must bind each row by all four identity components and show
the affected field-level before/after values before any generic parser fix is
admitted.

The evidence-only comparator is `compare_disputed_inventory.py`; it refuses
field extraction for a source whose bytes do not match the requested SHA-256.
In that case both nested inventory rows are explicitly
`held_source_hash_mismatch` and contain no field comparisons, even when their
embedded identities otherwise match. The regression
`test_source_hash_mismatch_holds_every_inventory_without_field_comparison`
exercises this condition. This guards evidence provenance only: all 170
identities remain held, with no admission change or claim that the historical
inventory matches the source.
