# T2119 paired author evidence — exact candidate AFTER

Participating Designer evidence, **not independent review or verification**. No product edits/commits. No instrumentation, intervention API, sockets, traffic or security testing.

## Actual endpoints and input identity
BEFORE: task workspace.base `2fc5c691b0d437336dee5658642154927083d941`. AFTER: requested production checkpoint `7f01438a69d4d4d6a99fa706cd313337a19e2ebf`. AFTER used a fresh disposable local `git clone --no-hardlinks --no-checkout /workspace /tmp/t2119-after` and detached checkout of that exact SHA. run.sh asserts actual HEAD and clean status; source-status-after.txt remains empty. No uncached build claim.

The prior turn's physical /tmp files did NOT survive the workspace reset. BEFORE artifact da277379-25db-458a-8090-f6afecdbcb66 was restored byte-identically (archive SHA256 87bd2aac67fc895bbd8a5c01c5f033cf1bf94d67212024f6f184ec868746e8d5). Both current clients read the identical restored physical cases/*.conf and inputs.txt, unchanged from BEFORE by hashes; fixture-integrity-after.txt confirms all 16. This is byte-identical input preservation, not an assertion of continuous filesystem inode preservation across turns.

## Results: observable behavior vs assertions
All 15 native configurations load and finish all phases. Candidate Rust loads all 15. Across the 13 agreeing cases, ordered retained public rule-message rows agree exactly at all snapshots. Colon/dot RESOURCE RHS now produce phase-3 `juice=11` and the actual exact-string consumer matches. Mixed RHS is `ripe-11-11-11-end`; bytes remain `ripe_guava/é:seed`; same-phase and later-changed readbacks succeed. Literal/TX/+2 controls remain equal. Absent selected member, both colon and dot, expands empty and now agrees.

Two **remaining observable mismatches**, not pass claims:
- key_case: transaction 6 HEAD binds `Guava-bin` after earlier `guava-bin`. Native already reads pulp=23;juice=23 in phase 1, retains that in phase 3. Rust sees empty values, no errors. This predates the RHS action in that transaction and points to key case reuse/binding behavior; it is not evidence of an RHS-only failure.
- unbound: native completes and logs empty values; Rust phase 2 returns InvalidSetVar for `setvar:resource.juice=%{RESOURCE:pulp}`, later phases PreviousExecutionFailed. Distinct from now-matching absent members of a bound collection. Scope remains unresolved.

**Correction to BEFORE prose:** README.md incorrectly described the Guava-bin case variant as independent/empty natively. Actual retained raw BEFORE and AFTER native observations show case-insensitive key reuse (23). Raw files were not altered; AFTER.md supersedes that erroneous prose, and verify-after.py explicitly asserts observed inequality rather than disguising it. Different lime-bin remains isolated.

`summary.txt`/comparison.json contain booleans for actual behavior; `after-assertions.json` separately records assertions. All 15 recorded-outcome assertions pass: 13 equality assertions, two expected inequality assertions. This does NOT mean all 15 are compatible. Independent native recompilation/repetition gives identical normalized rows and phase statuses for all 15 configurations.

## Exact public original limitation
Full #1012 discussion was read again through next_offset=null (14 entries); original full #7793168163 body is retained. It does not contain the original full rule files. Download of cited artifact 224efd9e-4bcb-453d-9163-7382243bae65 again returns `artifact unavailable`. These 15 variants are NOT an exact original-source replay. That concrete requested scope remains blocked; no substituted rule source or rewritten public control is represented as original. Driver and engineer notified.

## Reproduction / separate checks
From this directory, with a repository containing both SHAs, `bash reproduce-after.sh /path/to/repository` (requires unused /tmp/t2119-before and /tmp/t2119-after paths). It creates disposable clones, source-compiles both clients and reads the one shared set of physical inputs. No generation scripts are needed or invoked. Current actual AFTER command:

```
bash run.sh after /tmp/t2119-after 7f01438a69d4d4d6a99fa706cd313337a19e2ebf
```

Rust: `RUSTFLAGS='-D warnings' cargo build --locked --offline` passed, dev configuration, source client plus exact candidate dependency. C++: `g++ -std=c++17 -O2 native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2119-native` passed. Native runtime reports ModSecurity v3.0.17 (Linux); installed library unmodified. Native repeat command and normalization are in reproduce-after.sh/verify-after.py. `python3 summarize.py` and `python3 verify-after.py` passed; complete build/raw/normalized output retained. This scratch-client build is NOT a claim of mission production clean build or regression acceptance.

Tests/Clippy/formatting: not run under this evidence-only assignment. No workspace/official/CRS/corpus/random/coverage/Safety work. settings-after.txt is restricted to exact SHA/clean status, compiler/Cargo/pkg-config versions and flags, OS architecture, supplied native release checksum. No full environment collected. No dependency/production-source changes.

Normalization still selects exact `record ` rows preserving order, duplicates, transaction/phase IDs and values; phase status lines retained separately. Built-in native log wording/IDs are not equated; raw retained. Observable comparison scope excludes full audit/error-log parity, expiry, deletion, malformed operand/binding, overflow, restart persistence and broader conformance. Source-only archive excludes compiled binaries and target/cache directories.
