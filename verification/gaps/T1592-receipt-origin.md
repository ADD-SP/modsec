# T-1592 — Receipt-path Include diagnostic origin

## Classification and status

- Category: regression / diagnostic consistency
- Status: fixed in `d1e0b8376d210bb14f924d4afddb06a29a4b4d7d`; permanent regression in `crates/modsec/tests/memory_include.rs::receipt_and_ordinary_loaders_preserve_nested_physical_failure_origin`.
- Discovery: public PR #822 comment 7759713208, on integrated source revision `0af308fbc5d06960cb4cb95534727171dc0a8232`.
- Scope: Rust source-origin diagnostics for explicit in-memory-root Include loaders; no admission/attachment policy, syntax, implicit reads, or native behavior claim.

## Preserved counterexample and observations

Use identical local child bytes:

```text
# fruit child
SecRule REQUEST_METHOD "@fruit-no-such-operator" "id:43111,phase:1,pass"
```

The memory root is `# root\nInclude nested/container.conf\n`; the intermediate child is `# container\nInclude child.conf\n`. Thus the unsupported operator is physical line 2 of `nested/child.conf`, while flattening places it on logical line 3. Both loaders reject. Before the fix, ordinary loading returned `RuleAt(child-path, line 2)` but receipt loading returned a flattened `Rule` error at line 3. The permanent test compares actual `fs::read(child)` bytes with the test input and asserts both APIs return `SourceError::RuleAt`, the same child path, line 2, and `LoadErrorKind::Unsupported`.

The test exercises direct and nested child inclusion, default and explicitly supplied `EngineConfig`, and ordinary and receipt-enabled APIs. Existing tests in the same target retain controls for an invalid root rule, successful marker/receipt capture and configured custom operator execution, non-static fruit labels, and no partial receipt on a later failing Include. Reproduce with:

```sh
cargo test -p modsec --test memory_include --locked
```

## API boundary and limitations

On successful loads, receipts describe only source files actually read, not the explicit in-memory root. A failed load remains an error and exposes no partial ruleset or receipts. Accurate physical source origins are reported when available in the expanded-source origin map; this change does not promise fabricated spans for ambiguous/unmapped diagnostics, parser column parity, include-policy changes, or native ModSecurity diagnostic parity. No official-engine comparison or native claim is made for this Rust diagnostic regression.

See the user-facing boundary in `docs/source-read-receipts.md` and `docs/source-read-receipts.zh-CN.md`.
