# T2313 ByMsg target operand quote comparison

**Evidence class:** participating Designer / author paired evidence, not an independent verification or compatibility claim.

## Public provenance

PR #1091 comment #7802410229 was retrieved through `read_discussion` through `next_offset: null`; all eight full discussion item bodies are preserved in `t2313-pairs/public-discussion.json`. The complete selected comment body SHA-256 is `8ee7b8f8fbaedaacdd6b7e77096228fd52d61d0e374b0cd68d8b7b1712f40b00`. The byte-exact public directive line is `SECRULEUPDATETARGETBYMSG 'LoQuAt' 'ARGS_GET:crate'`. The comment specifies the counterexample and relevant behavior, not the historical full fixture bytes; files around this line are an openly disclosed reconstruction.

## Exact endpoints and observations

- BEFORE: `c41bda30222d195c86e58476e6587fd3bf2c23b8`, the assigned `workspace.base`.
- AFTER: `6b98b425611c7157fee7faec72211af64803d7e4`, production parser checkpoint; its direct parent is the assigned base. The later `31fcc81185e8dc9145c6e2ba6e2d2d46e124f8d5` changes only a test assertion, with no production source delta.
- Both endpoints were built from source. Native reference was the installed, unmodified public ModSecurity v3.0.17 runtime, not an archived executable; Rust clients were built against the corresponding endpoint source. Exact versions and build records are preserved with the raw package.
- Native accepted 6 of 11 configurations at both endpoints. Rust accepted 9 before and 7 after. The exact public single-quoted-target input and the altered single-quoted-target control changed from Rust-accepted to Rust-rejected; native rejected both. Other residual admission differences include the old space-containing single-quoted message selector described below.
- Six commonly accepted configurations produced 60 ordered phase snapshots per endpoint; all recorded IDs, messages, logdata, ordered tags and multiplicities agreed, with zero recorded differences. Each uses one shared ruleset and five ordered fresh transactions (added-target hit, miss, original hit, both hit, then fresh miss). Separate hit/miss and later-phase witness checks were made. API-specific native/Rust return values remain raw and are not equated.
- BEFORE recorded 317 assertions and AFTER 279; assertions include known differences and their passing count is not a compatibility pass. The public line's native rejection is a load result; no native transaction was attempted for a rejected configuration.

## Physical fixture provenance and reproducibility

The complete files, hashes/sizes, original BEFORE observations, replay BEFORE observations, AFTER observations, raw stderr/stdout, normalized data, assertions, commands, versions, clients, scripts, and full public comment are retained under `t2313-pairs/`. Both clients use the same physical configuration/input paths for a paired run. The environment reset removed the initial `/tmp` files; the Designer restored the byte-exact source-only BEFORE package and reran BOTH BEFORE and AFTER with those same restored physical files. They disclose that historical inode continuity was unavailable. Input hashes/sizes match original records and restored inodes remained stable across the new pair. The original BEFORE observations were reproduced exactly. This is not a historical inode-identity claim.

Reproduction commands and precise allowlisted environment/source provenance are in `t2313-pairs/REPORT.md` and `t2313-pairs/reproduce.sh`. The Designer's combined source-only package receipt is artifact `a5d83825-d19d-4734-97b9-1eb4ef072d1b`, SHA-256 `7db5c64a5c3203d42a64c7c2c2cf47fe7adf74916d158165890e9b81e1bc7032`; this evidence is author-participant work and is not independent.

I reran `python3 analyze.py before` and `python3 analyze.py after` on the packaged raw observations after relocation; they report the counts above. I also invoked `python3 compare.py` from the relocated repository copy. It stopped at its path/device/inode assertion, because relocation necessarily changes those physical-file attributes. This is not a new paired measurement and is not treated as a behavioral failure; the original Designer-run comparison and its recorded output are in the evidence package. No inode continuity is claimed across archive extraction.

The captured raw TSV stdout files intentionally retain trailing tab delimiters for empty message fields. Consequently, repository-wide `git diff --check` flags those raw-evidence lines as trailing whitespace; the scoped source/docs/report diff passes `git diff --check`. Do not strip these delimiters: the files are retained as raw ordered observations.

## Author project checks

The task branch was merged with the refreshed integrated baseline and printed endpoint `96c6990f0912f87132e6cb4871b0d70b8b183b98`. At that endpoint: `cargo test --workspace --locked` passed; `RUSTFLAGS='-D warnings' cargo build --workspace --locked` passed; `cargo clippy --workspace --all-targets --locked -- -D warnings` passed; `cargo +nightly fmt --all -- --check` passed. These are implementation checks, not independent review. At pre-integration production checkpoint `6b98b425611c7157fee7faec72211af64803d7e4`, the scoped target-update binary passed 52 tests and phase1 passed 102 tests including the existing three-independent-transaction regression; full endpoint-specific commands/results are documented in the gap record. No FFI/unsafe or dependency change was introduced.

After adding the Include provenance regression, exact final checkpoint `b753e5f51e290390868658ca8044b73d1f869c0a` passed `cargo test --locked -p modsec --test target_update` (52/52), `cargo test --locked -p modsec --test load_error_ranges` (11/11), `cargo clippy --locked -p modsec --test load_error_ranges -- -D warnings`, and `cargo +nightly fmt --all -- --check`. The new test-only change is covered by its targeted binary; workspace test/build/Clippy at `96c6990f0912f87132e6cb4871b0d70b8b183b98` occurred before that test-only change, so the full workspace result is not attributed to the later checkpoint.

## Separate residual and limits

`SecRuleUpdateTargetByMsg 'fruit label' "ARGS_GET:basket"` is another native-rejected/Rust-accepted form: native stops at the label token. This is a space-containing single-quoted message selector, not a single-quoted target. It is explicitly outside this focused change. The single-token single-quoted selector followed by a bare target remains supported by both and is separately checked. No broad syntax or behavior claim follows.

Only finite synthetic ordinary fruit-label pass/log fixtures were used. No policies, security tests, live traffic, credentials, intervention calls, or instrumentation were involved. This report does not cover Include, arbitrary target families, audit/error-log sinks, concurrency, target identity/evaluation, or phase-ordering semantics.
