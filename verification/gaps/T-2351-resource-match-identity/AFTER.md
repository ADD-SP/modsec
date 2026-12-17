# Combined BEFORE / AFTER author evidence

Measured by participating Designer agent-5567; not independent verification, review, or acceptance.

BEFORE endpoint: a85210313d11e716aa7dacc4864204c645cd2d40 (actual task fork).
AFTER endpoint: 0b4cd0ac62851e047ceb791ee78d1196b7de0495 (author-requested production checkpoint).
Native reference: installed unmodified ModSecurity v3.0.17, original retained native.raw. BEFORE and native measurements were NOT repeated for this report. Sources, inputs, original observations and normalization are retained without semantic edits.

## Results

AFTER build: `cargo build --locked -p modsec --example resource_identity_pair --manifest-path /tmp/t2351-after-src/Cargo.toml`, exit 0, inherited Cargo configuration. Initially clean shared disposable clone of exact endpoint; only retained public consumer copied into examples. No production edits. Build log and endpoint attached. No uncached-build claim.
AFTER execution: exit 0. Six loads accepted, 24 transactions, 48 phase calls complete. `python3 observe.py` exits 0. All 134 ordered public message records equal retained native messages, including labels, rule IDs, expanded logdata and order. BEFORE: same 134 ordered keys, 64 differing records. AFTER: zero differing records. Assertions are distinct from actual compatibility comparison; both pass on AFTER. No product tests, Clippy, fmt or Safety checks claimed.

Examples of actual native / AFTER logdata (BEFORE omitted resource binding prefix):
- named first rule 87506: RESOURCE:apple::::seed|lychee
- altered first rule 87506: RESOURCE:pear::::seed|lychee
- switch changed rule 87506: RESOURCE:pear::::seed|lychee
- absent and empty rule 87506: RESOURCE:::::seed|lychee
Second member pulp/guava, same-rule copied TX values and later readbacks agree as well. Missing-member and nonmatching predicates emit no messages; fresh transactions without binding retain the previously observed behavior. See full ordered raw and normalized files, not only these examples.

## Continuity and limitations

The ephemeral workspace did not retain /tmp across resumes. Physical files were restored again from BEFORE artifact 2c5ab8d5-acc0-4919-9665-28e7825e52a1 (archive SHA256 b30cb4687f08e13e2c3f1c1876717f169dfefde55f5e2a37482111e89b8b21ed). Historical inode continuity is absent and is NOT claimed. Final input hashes pass before and after AFTER execution; physical files/inodes remained identical during this execution. Both source consumers point to these same retained paths, not separately regenerated rules. Original BEFORE paired physical-file checks remain in archive. This is exact byte continuity, not historical physical continuity.

No broader equivalence claim: retained README scope, attempts, public-example limitations and normalization apply unchanged. Empty setrsc unsupported attempt is not part of final six-config passing comparison and was not remeasured. No instrumentation, intervention calls, traffic, corpus, attack research or production changes.

## Reproduction

Follow README.md source-only commands to rebuild both public consumers. For AFTER clone source at the exact AFTER endpoint, copy client.rs as instructed, build with inherited Cargo configuration and locked dependencies, then:

```
(cd "$PAIR" && sha256sum -c inputs.sha256)
"$SRC/target/debug/examples/resource_identity_pair" "$PAIR" > "$PAIR/after.raw" 2> "$PAIR/after.stderr"
python3 "$PAIR/observe.py"
```

Do not overwrite original native.raw/before.raw when verifying historical evidence. Use a separate output copy for full remeasurement. after.versions.txt contains only allowlisted compiler/package/platform values; no environment dump. Source-only combined archive contains clients, rules, input TSV, observations, reports and build logs, no executables or checkout.
