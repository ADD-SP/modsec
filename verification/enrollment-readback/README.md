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

## Fixed CRS load-only mode

`cargo run -p enrollment-readback --locked -- fixed-crs-load-only` verifies the checked-in `verification/crs_offline/fixed-startup-profile.conf` identity (2165 bytes, SHA-256 `0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165`) before invoking the public `Engine::load_file_with_receipt` API on that one fixed path. The trusted root retains the setup and 27 ordered Includes from `/opt/owasp-crs-4.31.0`, followed by the five fixed startup settings with response-body access last. Exactly 29 successful source-read receipts are required, and the receipt for the root must contain the bytes whose identity was checked. No caller-selected path or stage execution is supported.

Output contains aggregates only: successful receipt count, retained group count, populated `(phase, declared numeric ID)` bucket count, missing-ID count, chain-starter count, and five effective settings read from the returned `RuleSet`. The ID-multiset digest is SHA-256 over the UTF-8 concatenation of sorted `phase:id:multiplicity` lines, each LF-terminated; no individual ID is emitted. Missing source, identity mismatch, receipt mismatch, load failure, or digest failure is unavailable and exits nonzero. A failed/unavailable observation must not be treated as equal. This is load-only evidence, not full-profile behavior compatibility.

The phase histogram includes every retained enrollment in numeric phase bins 0–6; `invalid_phase` is separate and histogram plus invalid count must equal groups. Native and Rust phase numbering must not be assumed interchangeable: compare the effective numeric phase used in each enrollment record. Current fixed-profile observations agree on 637 groups, 57 chains, zero missing IDs, all five effective settings, and complete native phase bins `0,0,182,294,43,105,13`; their digests differ (`037e76fe…f270f6` Rust, `85aa0bed…acadf9` native). Preserve this measured difference; identical serialization of synthetic records is tested separately. No inference about native source-read receipts is made.

Verification fault / §5.5: aggregate digest/phase representation incompatibility is recorded as a verification fault, not an engine compatibility finding. Rerun scope is limited to the synthetic canonicalization KAT and fixed-profile load-only aggregates after comparator/phase fixes; do not execute transactions or infer behavior from this result.
