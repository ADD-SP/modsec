# Exact published checkpoint AFTER: 3a4f0fc

Participating Designer agent-5239 measured Rust PR #1073 head
`3a4f0fc9e66bf7837dad64aa5d5caf4658e92131` on 2026-12-17 UTC.
This is participating-author evidence, NOT independent verification.
Publication was confirmed with read_pr.head before measurement.

## Reproduce

From a clean checkout of exact Rust source endpoint `3a4f0fc9e66bf7837dad64aa5d5caf4658e92131`, with evidence directory at `verification/evidence/T-2215`:

```sh
cd /path/to/modsec-checkout
mkdir -p /tmp/t2215-client/src
cp verification/evidence/T-2215/rust.rs /tmp/t2215-client/src/main.rs
printf '[package]\nname="t2215-client"\nversion="0.1.0"\nedition="2024"\n[dependencies]\nmodsec={path="%s/crates/modsec"}\n' "$PWD" > /tmp/t2215-client/Cargo.toml
cargo generate-lockfile --manifest-path /tmp/t2215-client/Cargo.toml
RUSTFLAGS='-D warnings' cargo run --locked --manifest-path /tmp/t2215-client/Cargo.toml -- verification/evidence/T-2215
g++ -std=c++17 -O2 $(pkg-config --cflags modsecurity) \
  verification/evidence/T-2215/native.cpp \
  $(pkg-config --libs modsecurity) -o /tmp/t2215-native
/tmp/t2215-native verification/evidence/T-2215
(cd verification/evidence/T-2215 && sha256sum -c SHARED.sha256)
```

Prerequisites: Rust/cargo 1.100.1, g++ with C++17, pkg-config, locked Rust workspace dependencies, and installed unmodified ModSecurity 3.0.17 development headers/library (`pkg-config modsecurity` must resolve to 3.0.17). The Rust source is the committed public-API client `rust.rs`; the C++ source is `native.cpp`. Commands emit raw observations; they do not regenerate normalized JSON or assert the comparison. Hash verification checks shared rules, cases and inputs.

The stored AFTER run executed only the Rust client. No native rebuild/rerun was performed: `before/native.raw` is the original unmodified installed v3.0.17 measurement at actual task fork comparison endpoint `94ad2be147ed42222551de1524822379c449952c`. Thus the commands are a reproduction route to execute both clients on the same committed fixture, not a claim that native AFTER output was collected. Historical fixture unavailable; reconstruction only. See version/build records in `after-3a4f/versions.txt`; this is participating-author evidence, not independent verification.
## Actual observations

All 12 configurations load on both sides. Ten configurations / 30 transactions
match; two configurations / six transactions differ (BEFORE: 2/12 and 6/36).
This head's Rust raw observations are byte-identical to after-81d4/rust.raw.

- Reconstructed public msg gives label=apricot; subsequent phase2/3/logging
  records and phase returns match native. Public original fixture was unavailable;
  this reconstructs the published phenomenon, not its exact original input.
- Selected msg/logdata, altered member/flavor and quince label, wrong-key then
  reselect, same-rule write/read and fresh transactions match frozen native.
- Bound absent and present-empty both expand to empty text but different public
  predicate records discriminate absence from an existing empty value.
- Empty key via initcol:resource using the empty header yields empty-key=apricot;
  unbound read yields unbound= without the positive fruit record. These are
  distinct observable configurations, not evidence for unbound writes.
- Separate existing boundaries remain: empty operator operand omits native
  predicate rule 882013; empty setrsc key raises InvalidCollectionKey followed
  by PreviousExecutionFailed rather than native continuation. Neither is hidden
  by successful label readback or counted as a match.

See after-3a4f/{endpoint.txt,input-verification.txt,rust.raw,rust-build.log,
versions.txt,native.normalized.json,rust.normalized.json,comparison.json,
summary.txt}. Normalization/protocol and original raw native data are retained
in REPORT.md and before/. No equal-intervention shortcut is used.

## Limitations and physical continuity

The turn's filesystem reset removed prior scratch files. Source/inputs and
frozen native data were restored from artifact
87e20901-3707-4bd5-ae57-bc817b4829ad, byte-identically (all SHARED.sha256 entries
pass). Original BEFORE/native and Rust used shared physical files then; AFTER
uses restored identical bytes, NOT original inode continuity. No native rerun
was performed to disguise that limitation. Current shared physical files remain
in /tmp/t2215-restored; this archive preserves bytes, not inode identity.

Only finite local ordinary synthetic fruit pass/log inputs, public APIs, no
instrumentation, traffic or intervention calls. No general conformance or
audit/error-log parity claim. Primary checkout untouched. No product edits,
commits, test-suite, Clippy, formatting, coverage or Safety assessment performed.
Build and client execution are the only current check claims; allowed versions
and build configuration are recorded separately in after-3a4f/versions.txt.

## Later resolved-head follow-up

The paired measurement at `da15d08bfdfc9db313d6ecad5ef1ab7a68bea5b1` exposed an
unbound ordinary-message discrepancy: native expanded a stored `RESOURCE.label`
while Rust returned an empty message value; logdata matched. The implementation
now uses the same unbound `CollectionStore` lookup as logdata while preserving
explicit empty-key selection. Exact-head participating-author paired evidence
and complete source-only reproduction materials for `b5d1a5c38b146b2024897e1c7ad3aa2c889e6285`
are retained in `paired-b5d1/`. It reports the message/logdata difference fixed
in five bounded coexistence configurations (15/15 transaction observations);
the full comparison still records an out-of-scope direct-predicate difference.
See `paired-b5d1/AFTER-B5D1-REPORT.md` for endpoints, reproduction commands,
raw/normalized observations, retained limitations, and provenance. The new
comparison is participating-author evidence, not independent verification.
Historical reports remain historical where they describe older current heads.
