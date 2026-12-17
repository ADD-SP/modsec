# T-2373 author AFTER4 — 7ae881880c626921e614b2b8b66199eec4a6c5e7

Participating Engineering Designer measurements, **not independent verification**.

## Endpoints and preservation

Actual task workspace.base BEFORE is `5999439bb1d38ace61d25742069b60f206eac375`. Rust AFTER4 is exactly `7ae881880c626921e614b2b8b66199eec4a6c5e7`, verified by `git rev-parse HEAD` in the assigned primary. `git archive 7ae881880c626921e614b2b8b66199eec4a6c5e7 | tar -x -C /tmp/t2373-after4-source` extracted that immutable commit into a new empty disposable directory. Only preserved public client.rs was copied to examples/t2373_pair.rs there. No product changes were made.

This turn's environment had again lost the previous /tmp physical files. Restored verified source-only historical archive `04925602-3749-483a-88bb-51447318a903`, SHA256 `71035ded4b59e2adb5599dd7254538d467310fde3eaba527de24214d6be93f62`, into /tmp/t2373-pair. No cross-turn inode continuity is claimed. after4-byte-verification.json asserts byte identity for every rules/input file and both client sources against that archive. Within this measurement the same files remain unchanged, including dev/inode/hash receipts in after4-results/identity.json. Historical native BEFORE raw records are reused byte-for-byte, NOT new native runs; compare_after4.py asserts normalized native identity across all endpoints. BEFORE originally used identical shared physical inputs for both consumers. Earlier report/public block receipts retain exact public byte provenance and limitations.

## Commands and configuration

Inherited Cargo settings, warmed caches, locked dependencies; clean disposable source, not an uncached build claim. Allowlisted versions, pkg-config flags, library and lock hashes in after4-environment.txt. Installed native remains v3.0.17 with the same library hash as historical AFTER3. No full environment dump.

Actually run:

1. `cd /tmp/t2373-after4-source; cargo build --locked -p modsec --example t2373_pair` — passed (after4-build.log).
2. `python3 /tmp/t2373-pair/run_after.py /tmp/t2373-after4-source after4-results` — passed; raw stdout/stderr, ordered normalization, file identities and adapter method/URI assertions retained.
3. `python3 /tmp/t2373-pair/analyze.py after4-results` — passed count/later-witness assertions: counts 103/103 and later hit totals 103/103 equal.
4. `python3 /tmp/t2373-pair/compare_after4.py` — passed native-identity assertions; 12 BEFORE mismatches fixed, 3 previously agreeing streams regressed, zero prior AFTER3 mismatches fixed.

For reproduction extract bundle to /tmp/t2373-pair and run `bash /tmp/t2373-pair/reproduce_after4.sh /path/to/disposable-exact-checkout`. Builds source and reruns Rust against preserved inputs and historical native records. reproduce.sh separately supports fresh paired source-built reproduction; native executable is not archived.

## Actual ordered results (not assertion success)

**100/103 exact ordered transaction message streams agree; 3 differ.** All AFTER4 normalized streams are byte-identical to AFTER3 normalized streams for `8b860c568c674a63ed326bb38b2f633df1509c80`. Original HaMpEr controls agree 12/12; public interleaving/reversed/changed labels/payloads and the other previously agreeing controls remain equal. This is a bounded measurement, not proof of general compatibility.

All three differences use extra.uris index5:

`/orchard?MeLoN=GUAVA&melon=PLUM&MeLoN=PEACH`

| Rule/config | Native observable | Rust AFTER4 observable |
|---|---|---|
| Header236105 lower.conf | `MeLoN\|ARGS_GET_NAMES:MeLoN` | `melon\|ARGS_GET_NAMES:melon` |
| Header236105 upper.conf | `MeLoN\|ARGS_GET_NAMES:MeLoN` | `melon\|ARGS_GET_NAMES:melon` |
| Header236105 restricted.conf | `MeLoN\|ARGS_GET_NAMES:MeLoN` | `melon\|ARGS_GET_NAMES:melon` |
| Later236106 (all three) | `3\|3\|MeLoN\|ARGS_GET_NAMES:MeLoN` | `3\|3\|MeLoN\|ARGS_GET_NAMES:MeLoN` |

Count236103 agrees at 3 with each config's selector metadata. See after4-results/{lower,upper,restricted}-extra.differences.json and the raw .stdout files for complete ordered records. Later equality does not erase the earlier host-visible header-context difference. The mixed-repeat streams agreed at actual BEFORE; therefore this remains a regression against native and BEFORE despite fixing twelve other streams. An assertion of full ordered compatibility would fail 3/103; adapter/count assertions passed and are not that assertion.

Normalization remains ordered transaction/phase/rule/message/logdata; no sorting or payload rewriting. Raw native original log() and Rust Debug retained. Native 1 and Rust Continue phase returns are not intervention/HTTP status evidence. Public APIs only: native m_rulesMessages and processURI(uri,method,version), Rust tx.messages().

## Limits

Fixed benign synthetic ordinary fruit pass/log local transactions only. No traffic, corpus/scenario execution, security/vulnerability research, instrumentation, credentials or intervention calls. No product edits/commits, engine regression suite, workspace test, Clippy, formatting, coverage, safety or independent-verification claims; author owns production/tests. Prior endpoint reports and raw records remain historical and are not relabeled. Source-only evidence contains no compiled binaries or source build trees. Findings reported directly to author and Driver.
