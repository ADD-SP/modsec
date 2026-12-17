# T2237 combined participating-author evidence

This is author evidence, NOT independent review, safety evidence or acceptance.
See BEFORE.md for actual native and baseline procedures and public provenance.

## Exact source and continuity

BEFORE actual task fork: `7d86a62ff85ae688d389ff7f2fa8720cda1e6959`.
AFTER: `e977a67e6509c394b0f371a4921a233e20d22f66` (parent is that fork),
product tree `ece436b9c037d3ce8ba95166a6c85b29d5e71883`.
AFTER source was cloned locally into a disposable clean detached checkout from
/workspace and checked for exact HEAD and no initial tracked/untracked changes.
Only client.rs was added as a disposable example. Product files untouched.
Provenance and allowlisted versions: provenance-after.txt; build: raw/build-after.log.

IMPORTANT limitation: despite preserving /tmp paths at the previous turn end,
the resumed environment had removed /tmp/t2237-pairs entirely. BEFORE archive
36427494-37f6-4650-9c0b-2a58445b2b8d (SHA256
1bb704fd2de28fae4e9993f0249ef9b3ed05696d7816408bbf3643a9d60bfee2)
was extracted to restore exact bytes. Every fixture and input passed inputs.sha256.
This is byte-identical preservation, NOT physical inode continuity across turns.
AFTER uses these restored physical files without regeneration or per-engine copies.
Historical native/BEFORE observations are reused unchanged, NOT repeated.
Original and restored inode records are explicitly separate. No hidden equivalence
claim is made for the replaced filesystem. Source patch artifact supplied by author
was unavailable, but exact Git object was available, so no patch reconstruction used.

## Results

23 fixed configurations, eight ordinary synthetic fruit transactions each.
Native historical accepts16, Rust BEFORE6, Rust AFTER12. Seven invalid variants
remain rejected by both. Six additional configurations now load and agree:
exact_public, tabs, altered_dot, altered_digit, case_key, unmatched_key.
All twelve commonly accepted configurations agree on ordered rule messages,
IDs, expanded metadata and later TX witnesses: **192/192 phase snapshots**
(96 transactions). BEFORE had 96/96 across six common configurations.
The exact disclosed line is now accepted and effective, not merely parsed:
added-only observes ARGS_GET:added=PEAR and later hits1/savedARGS_GET:added;
original-only preserves original, both yields later hits2, and miss/absent/FIG/fresh
miss yields hits0/savedempty. Unmatched/case keys and no-update discriminate
unchanged target behavior. Method/URI controls remain active where expected.

Remaining four native accepts/Rust rejects, separately retained:
- bare_target: unquoted target token (distinct from the requested quoted-target line).
- lower_directive and upper_directive: directive spelling case.
- tag_control: bare tag key. Quoted tag and ID controls still agree.
No claim of closure for these residuals or T2224 / #1070 is made.

Assertion results are distinct from compatibility: explicit expected-message
assertions pass all16 historical native configurations (256 snapshots) and all12
AFTER Rust configurations (192 snapshots), total448. BEFORE assertion records
are preserved. Failed loads are NOT counted as transaction passes. Native numeric
returns and Rust typed results remain raw and are not treated as equivalent API
representations. Message normalization retains order and values (see BEFORE.md).

## Commands and check accounting

Executed AFTER:
```
cd /tmp/t2237-pairs
sha256sum -c inputs.sha256
ONLY_RUST=1 bash reproduce.sh /workspace e977a67e6509c394b0f371a4921a233e20d22f66 after
python3 assertions.py after
```
The script builds with `RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t2237-target
cargo build --locked -p modsec --example t2237_pair` from fresh detached source.
Build: PASS (22.87s, unoptimized dev). Runtime comparison: PASS within the twelve
common accepted configurations, four loading residuals as above. Assertions: PASS.
No cargo tests, Clippy, fmt, safety checks or workspace suites were run by this
participant; no product commits or edits. Build and observation are not relabeled
as those other checks. Versions match the recorded BEFORE Rust compiler/Cargo.

For full independent reproduction, obtain exact commits in a local repository,
extract this source-only archive, run reproduce.sh for before without ONLY_RUST
(to build the C++ client using installed unmodified pkg-config modsecurity), then
run AFTER with ONLY_RUST=1 and run assertions.py for each label. Both consumers
read the single shared fixtures directory and inputs.tsv directly. Only source,
commands, fixed inputs, screened observations, hashes and allowlisted provenance
are archived, no binaries, caches, environment dump or product checkout. All
limitations of BEFORE.md apply. No instrumentation, network traffic, security
research or intervention calls were performed.
