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

`cargo run -p enrollment-readback --locked -- fixed-crs-load-only` verifies the checked-in root's exact 2165-byte identity before calling `Engine::load_file` on that one fixed path. The root names the reviewed offline setup and 27 ordered rule files; the loader does not accept paths or execute stages. Output contains aggregates only (groups, number of populated `(phase, declared-ID)` buckets, missing-ID and chain-starter counts, and five effective settings). ID multiplicities are retained internally and never printed. Identity/load failure is unavailable, not equal. This does not establish native read receipts or full-profile behavioral compatibility.
