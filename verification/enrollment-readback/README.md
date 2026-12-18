# Rust enrollment readback KAT

This verification-only client loads two built-in synthetic texts through `modsec::Engine`: an empty input and a small fruit configuration. It emits aggregate top-level enrollment counts by phase, chain-group count, missing-ID count, and effective settings. Phase counts are independent of source-read receipts. The result contains no rule IDs or rule text. It does not read files, accept caller-supplied configuration, load profiles, or process traffic.

Run from the repository root:

```sh
cargo test -p enrollment-readback --locked
cargo run -p enrollment-readback --locked
```

The library interface (`summarize`) accepts a trusted in-memory text, loads it using the public API, and returns the same immutable `RuleSet` with its aggregate summary. Keep any future profile-specific caller separate and explicitly trusted; this KAT binary always runs only its two fixed inputs.

## Known-answer expectations

The empty input retains zero groups, chains, and missing IDs; its effective argument limit is 1000, separator is `&`, and response-body access is off. The fruit input retains one phase-1 and two phase-2 groups, one chain, and zero missing IDs. Its effective settings are engine On, argument limit 77, separator `;`, request-body access Off, and response-body access On.

The fruit KAT reports retained member totals and chain extent buckets from public compiled enrollment metadata: four members total, one two-member chain, and two standalone groups. Empty input yields zero for each. The separate native synthetic KAT covers actual chain extents 2 and 3, two standalone groups, and empty input. These fixed synthetic KATs test aggregate producers independently; they do not integrate or exercise the opt-in trusted-profile load path, compare trusted-profile results, or establish end-to-end equivalence.

## Fixed CRS load-only mode

`cargo run -p enrollment-readback --locked -- fixed-crs-load-only` verifies the checked-in `verification/crs_offline/fixed-startup-profile.conf` identity (2165 bytes, SHA-256 `0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`) before invoking the public `Engine::load_file_with_receipt` API on that one fixed path. The trusted root retains the setup and 27 ordered Includes from `/opt/owasp-crs-4.31.0`, followed by the five fixed startup settings with response-body access last. Exactly 29 successful source-read receipts are required, and the receipt for the root must contain the bytes whose identity was checked. No caller-selected path or stage execution is supported.

Output contains aggregates only: successful receipt count, retained group count, populated `(phase, declared numeric ID)` bucket count, missing-ID count, chain-starter count, and five effective settings read from the returned `RuleSet`. The ID-multiset digest is SHA-256 over the UTF-8 concatenation of sorted `phase:id:multiplicity` lines, each LF-terminated; no individual ID is emitted. Missing source, identity mismatch, receipt mismatch, load failure, or digest failure is unavailable and exits nonzero. A failed/unavailable observation must not be treated as equal. This is load-only evidence, not full-profile behavior compatibility.

The current fixed-profile comparison was rerun through the approved load-only clients. Exact emitted aggregates are retained in `actual_same_load.py` output under each producer's `raw_aggregates`; Rust emitted `load=success receipts=29 id_buckets=637 groups=637 groups_by_phase=[0, 182, 294, 43, 105, 13, 0] invalid_phase=0 id_multiset_sha256=037e76feca9702e36f1c9085ebf21ddb539c3317f7432cb24f241bbb01f270f6`; native emitted `profile_loaded=854 marker_placements=217 unique_nonmarkers=637 groups_by_phase=0,182,294,43,105,13,0 invalid_phase=0 ids_sha256=037e76feca9702e36f1c9085ebf21ddb539c3317f7432cb24f241bbb01f270f6`. Other common fields were 57 chains, zero missing IDs, and the same five effective settings. Histograms count valid phases only; `invalid_phase` counts excluded phases, so `sum(bins)+invalid_phase=groups`. The current native source maps effective phases 2–6 to bins `effective-1`, and canonical digest keys use the same `effective-1` phase (`verification/native-enrollment-accounting/probe.cpp`); Rust uses its 0–6 rule-phase bins. Native read receipts remain unavailable.

Historical evidence in earlier revisions (`0,0,182,294,43,105,13` and native digest `85aa0bed…acadf9`) is preserved as a distinct observation from the earlier native probe implementation, not attributed to this current invocation. The pre-standardization probe indexed its eight-bin histogram and digest by the native lifecycle phase directly; commit `eb6b1ef8` changed this to the common rule-phase projection. Thus the older count layout and digest are not contradictory observations of the current source/run. Synthetic canonicalization KATs remain independent; this load-only comparison makes no full-profile behavior claim.


The versioned `retained_members_v1`, `extent_histogram_v1`, and `standalone_groups_v1` fields report actual retained member extents from the returned load. Strict report parsing requires all three; it checks group and member totals and standalone bounds. Cross-producer comparison includes each field. These aggregate fields reveal no rule IDs or content and are not inferred from the fixed declaration.

## Opt-in ordered Rust source receipts

`cargo run -p enrollment-readback --locked -- fixed-crs-source-receipts-only`
adds a separate, canonical `rust-fixed-source-receipts-v1` record. Use only after
independently establishing eligibility of the unchanged trusted load path,
including any secondary resource accesses. It accepts no extra arguments or
caller-selected paths. It verifies the pristine 2165-byte root and all 28 fixed
canonical Include source paths/hashes before loading, then consumes the ordered
`SourceRead` snapshots from **the same call** used by `load_fixed_crs`. It checks
count, requested/resolved path, direct-root ancestry and each actual snapshot's
SHA-256 against the pinned declaration, followed by another identity check.
These checks assume trusted local files do not change during the call; they do
not make the filesystem snapshot atomic or authenticate upstream origin.

Output has `count=29`, `ordered=0:<sha256>,1:<sha256>,...,28:<sha256>` and
`ordered_sha256=<sha256>`. Index 0 identifies the root; indices 1–28 identify
the Includes in the existing fixed declaration. The sequence hash covers ASCII
`index:sha256` records, each followed by LF, in actual receipt order. No paths,
source contents, individual rule IDs, environment settings or stored data are
printed. Failure is anonymous and nonzero; partial receipts are never printed.
The validator `fixed_receipts::validate_fixed_crs_source_receipts` checks the
exact canonical framing, complete pinned hash order/count/indices and sequence
hash. A validated supplied string alone is **not** proof that loading occurred.
Synthetic declaration-generated records are KATs, not actual observations.

This opt-in report does not change the old startup output, Python schemas,
launcher, native client or strict comparison. Native ordered receipts remain
**unavailable**. Source receipts cover successful configuration-source reads,
not secondary phrase/IP resource reads, all filesystem operations, transactions,
effective-rule order or execution equivalence. No native rerun is needed.
