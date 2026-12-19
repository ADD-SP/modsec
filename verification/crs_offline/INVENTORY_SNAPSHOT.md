# Immutable inventory batch boundary

`InventorySnapshot` validates the pinned manifest and regenerates the complete
fixture inventory once per bounded batch. Separate process shards construct their
own version; in-process shards share the same object. There is no global cache or
CLI switch that asserts prior validation.

The validated JSON trees are detached recursively into read-only mapping proxies,
tuples and immutable scalars. No mutable backing dictionary/list escapes. Fields
cannot be reassigned or deleted. Non-JSON parser values are rejected rather than
retained as mutable aliases; retained parser-result references cannot alter the
snapshot. A path index and a frozen exact-identity quarantine
set are built once. Every selection checks the selected file's bytes, test identity,
ordered stage identities and original parser inputs. Only the selected test is
materialized into mutable execution dictionaries; edits to that copy cannot change
the snapshot. The complete inventory is neither serialized, hashed nor copied per
selection. Batch execution archives the inventory once at the batch output root;
standalone execution still archives its own inventory.

Manifest/quarantine device, inode, size, nanosecond mtime and ctime guards invalidate
reuse on local input changes. A missing input also fails closed. These guards are
constant-size filesystem checks, not cryptographic protection against an actor
forging filesystem metadata (or Python reflection). Selected source bytes are
always hashed, even if their metadata is unchanged. Unselected disk changes cannot
change frozen records; they are rejected when selected or by complete validation at
the next batch. Filesystem metadata/version semantics are a local-environment
assumption, not an immutable-filesystem claim. Profile and host receipt validation
is separate and remains byte-bound on every execution; changing a profile does not
reuse any cached execution/configuration verdict.

## Bounded known-answer evidence

- `test_repeated_selection_does_not_rewalk_or_rehash_inventory`: 12 real synthetic
  fixture files, two interleaved in-process shards, 12 real selections; exactly one
  full inventory generation. After construction there are zero additional freeze,
  JSON serialization or JSON parse calls; exactly 12 SHA-256 calls and 12 file
  reads, all for selected YAML files. Reintroducing the old full-tree digest or
  manifest/quarantine reread makes these assertions fail.
- `test_real_snapshot_and_pair_selection_are_shared_by_bounded_batch`: three real
  selections and held stage-pair reports, six ordered stages, one real generation
  and one inventory archive. Invalid synthetic ports intentionally prevent engine
  dispatch; missing observations and dependent-stage holds remain explicit. This
  is not a CRS compatibility measurement or a full held corpus batch.
- Mutation, stale manifest/root/explicit digest/quarantine/source, expectation,
  identity, reordered tests/stages, duplicate entries and exact quarantine controls
  remain discriminating. A quarantined stage is retained in the immutable inventory
  and blocks its test; another test in the same file remains selectable.

The operator's manifest `168971ec-bdda-4179-b805-0cca1332c1c4` accounting target is
5,136 test keys -> 5,142 ordered stages = 5,141 selected + one quarantined stage.
These supplied corpus totals are not remeasured by this bounded change. No inventory
or selection manifest is rewritten here: quarantine and dependent-stage policy are
unchanged. Inputs, expectations, actuals and missing observations remain separate;
no held stage becomes an observed stage through caching.
