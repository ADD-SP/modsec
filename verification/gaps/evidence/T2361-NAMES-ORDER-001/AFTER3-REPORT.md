# T-2373 author AFTER3: 8b860c568c674a63ed326bb38b2f633df1509c80

Participating Engineering Designer evidence; **not independent verification**.

## Provenance and reproducibility

Actual BEFORE fork remains `5999439bb1d38ace61d25742069b60f206eac375`.
Measured Rust AFTER3 is exactly `8b860c568c674a63ed326bb38b2f633df1509c80`, verified as a local commit object, then extracted with `git archive 8b860c568c674a63ed326bb38b2f633df1509c80 | tar -x -C /tmp/t2373-after3-source` into a new empty directory. Only archived client.rs was copied to its examples/t2373_pair.rs. Product primary unchanged. This is disposable clean source, not an uncached build claim; inherited Cargo settings and warmed caches retained.

Prior combined artifact `8037a201-5f86-415c-9f52-a29ed3f0102a` (SHA256 e31b537b1b2c4ffe3935f62a932122a5e5b14a0391fbf66714ba841c92f4e445) was restored at /tmp/t2373-pair. Turn reprovisioning removed physical prior files again; no original inode continuity is claimed. All rules/URIs/client sources are verified byte-identical to the archive in after3-byte-verification.json. Native BEFORE observations are reused byte-for-byte, not new native execution; compare_after3.py asserts normalized native records unchanged. Historical BEFORE ran both consumers on shared physical rule/input files. This Rust-only run uses their exact restored bytes, with within-run unchanged physical identities recorded in after3-results/identity.json. Allowlisted current versions/library and lock hashes are in after3-environment.txt; library/lock hashes agree with AFTER2. No full environment dump.

Commands actually run:

- `cd /tmp/t2373-after3-source; cargo build --locked -p modsec --example t2373_pair` passed (after3-build.log).
- `python3 /tmp/t2373-pair/run_after.py /tmp/t2373-after3-source after3-results` passed; raw stdout/stderr and normalized ordered projections saved.
- `python3 /tmp/t2373-pair/analyze.py after3-results` passed count/hit witness assertions.
- `python3 /tmp/t2373-pair/compare_after3.py` passed baseline-native identity assertions and reports changes.

For reproduction extract this bundle at /tmp/t2373-pair, obtain a disposable Git checkout at the exact AFTER3 SHA, and run `bash /tmp/t2373-pair/reproduce_after3.sh /path/to/disposable-checkout`. This compiles Rust source and reuses saved native records. Original reproduce.sh and both client sources remain available for a fresh paired reproduction when required; no native executable archived. Historical public-byte/hash receipts and limitations remain in REPORT.md.

## Actual results versus assertions

103 transactions: **100 exact ordered streams agree, 3 differ**. Numeric selected counts and later hit totals agree **103/103**. All 12 BEFORE mismatches now agree; 3 previously agreeing streams regress. Original HaMpEr inputs all agree (12/12). Both AFTER2 mixed-case header mismatches are fixed. Public interleaving, reversed names, changed labels, changed payloads, literal controls, no-hit, fresh transactions and other unchanged rows agree in this bounded comparison; this is not general compatibility evidence.

The three mismatches all use extra.uris index5:

`/orchard?MeLoN=GUAVA&melon=PLUM&MeLoN=PEACH`

| Config | Native header rule236105 | Rust header rule236105 |
|---|---|---|
| lower.conf | `MeLoN\|ARGS_GET_NAMES:MeLoN` | `melon\|ARGS_GET_NAMES:melon` |
| upper.conf | `MeLoN\|ARGS_GET_NAMES:MeLoN` | `melon\|ARGS_GET_NAMES:melon` |
| restricted.conf | `MeLoN\|ARGS_GET_NAMES:MeLoN` | `melon\|ARGS_GET_NAMES:melon` |

Later rule236106 agrees in all three: `3|3|MeLoN|ARGS_GET_NAMES:MeLoN`. Count236103 is 3 with the respective selector metadata on both sides. These streams agreed at actual BEFORE and AFTER2; therefore this checkpoint introduces an observable header-context regression, notwithstanding corrected prior controls. No inference about private evaluation order is needed.

Scripts preserve differences rather than assert compatibility on unequal streams. Adapter method/URI observability assertions passed; count and later-hit equality passed. Full ordered compatibility assertion would fail 3/103. Normalization is unchanged: ordered transaction/phase/rule/message/logdata projection, no sorting or payload rewriting; raw public message representations retained. No interventions or HTTP status evidence collected.

## Scope

Local fixed ordinary synthetic fruit pass/log only; public tx.messages and m_rulesMessages/processURI(uri,method,version). No product edits/commits, product regression tests, workspace tests, Clippy, formatting, coverage, safety, independent verification or clean-cache claims. No instrumentation, traffic, corpus/scenario execution, security research, credentials or interventions. Sources, exact inputs, commands and historical raw records retained; no compiled binaries/source checkout in evidence archive. This report supersedes earlier AFTER conclusions for this endpoint only; prior provenance and records remain historical, not relabeled as new measurements. Findings sent directly to author; author owns product fixes and tests.
