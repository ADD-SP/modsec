# T-2125 paired author evidence at 4cc8d257

Participating Designer author evidence, NOT independent review or acceptance.
Supersedes earlier AFTER reports only for the measured revision. Product workspace untouched; no implementation commits.

## Source and input continuity

BEFORE actual task workspace.base and asserted disposable checkout HEAD: `566fdab901746cb2ff8de91ad4d753f0191ac9a6`.
AFTER requested production checkpoint and asserted disposable checkout HEAD: `4cc8d257fc47f93827fa5d201b800894eefa958e`.
Both were clean source clones before adding the source-only public API client example.

The previous turn's /tmp was absent. Restored source-only artifact d654a83b-143b-452d-b487-79e451a69c27, SHA256 eed05e1d49dea0f2376cf6858a57d07d9ee7f72fa3abc24cbc26c0e8d157911b, to its original absolute paths. Original 23 rule files and inputs.tsv verified against retained SHA256 manifest before and after execution. Original cross-turn inode continuity is unavailable and NOT claimed. Added one ordinary physical control directive-upper.conf (SECAUDITLOGFORMAT Native), with separate manifest. All 24 configurations were freshly run against BOTH exact revisions and unmodified installed v3.0.17. Each pair reads the SAME physical configuration and inputs.tsv, never copied/adapted alternatives. Prior records retained unchanged.

Public #1032 comment #7793323449 origin and full public text remain in REPORT.md/public-1032-7793323449.txt. Original private fixture unavailable: explicitly reconstructed public facts, not claimed original bytes.

## Observations versus assertions

Each stage: 48/48 client processes exit zero, including rejected loads; acceptance comes from public API observations, not process status. Fresh C++ source build with pkg-config modsecurity and Rust source build --locked both PASS. Scoped observational assertions PASS separately (assertions.txt); no universal compatibility claim.

New uppercase directive control: reference accepts and actually emits TWO Native A/Z records at both stages. Rust BEFORE rejects; Rust AFTER accepts, returns two serializations equal to reference physical records under declared boundary/timestamp normalization, with equal ordered phase message IDs. Lowercase directive, Native/native/NATIVE/nAtIvE arguments, duplicate Native and omitted configuration also agree AFTER. Positive apricot retains phase-1 message 95861 then appends phase-5 95862; negative mulberry has no messages. Each transaction has exactly one logging phase invocation. All public phase returns and complete raw messages retained. Message comparison selects ordered IDs, not all metadata.

Audit Off yields zero records but preserves positive messages; RelevantOnly yields one positive record; rule engine Off yields neither records nor messages. Explicit Native and omitted controls agree AFTER. Missing/unknown/extra/quoted/unclosed/native-unknown reject on both. JSON/json/native-json reference accepts and physically emits JSON while Rust rejects; json-native reference selects Native but Rust rejects unsupported JSON. These FOUR known admission exclusions remain OPEN, not hidden by passing assertions.

Reference uses configured disposable sink; Rust explicitly returns serialize_audit_serial bytes written by client. No automatic Rust I/O parity claimed. Only boundary tokens and timestamp/offset are normalized; identities, connection values, record order and contents retained. Raw/normalized observations, returns and source clients included. No traffic, intervention calls, instrumentation, product edits, suite/corpus/security research or credentials.

## Reproduction

Restore bundle at /tmp/t2125-evidence. Create disposable source clones at the two exact revisions. Then:

```
cd /tmp/t2125-evidence
sha256sum -c fixture-manifest.sha256
sha256sum -c fixture-manifest-extra.sha256
bash run.sh before-4cc8 /tmp/t2125-before-extra 566fdab901746cb2ff8de91ad4d753f0191ac9a6
python3 assertions.py before-4cc8
bash run.sh after-4cc8 /tmp/t2125-after-current 4cc8d257fc47f93827fa5d201b800894eefa958e
python3 assertions.py after-4cc8
```

run.sh asserts actual HEAD, compiles both clients and executes shared physical files. Current allowlisted versions, lock/archive hashes, flags and link target in environment-4cc8.txt. Runtime whoAmI confirms installed v3.0.17. No full environment collected. Reference bit-level provenance beyond archive/version/link checks not independently established.

Build checks PASS; execution checks PASS; scoped observational assertions PASS. Product regression tests, Clippy, formatting, coverage, dependency admission and safety verification NOT run (outside assignment). Scope is finite ordinary Serial Native A/Z only, no claims for other sections/formats, repeated logging, concurrency or general compatibility. Source-only bundle excludes compiled binaries and source checkouts.
