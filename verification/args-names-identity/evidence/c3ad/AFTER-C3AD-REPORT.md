# Paired public-interface observation at c3ad743

Participating Designer agent-5325: AUTHOR evidence, not independent verification.

Actual measured BEFORE: task workspace.base `0ae7ec1ad6fd6aff7562a0c217ba2e10e0f8afd9` (retained, not remeasured).
Actual measured AFTER: `c3ad74353c9afe15ef60cc9d0ab69739dd457012`.
Disposable source: `/tmp/t2250-c3ad-5325`, shared clone of authorized /workspace. reproduce.sh asserts exact HEAD and clean checkout before installing scratch example. Product checkout remains untouched. No implementation commits.

## Findings and assertions

- Build PASS: `RUSTFLAGS='-D warnings' CARGO_TARGET_DIR=/tmp/t2250-target-5325 cargo build --manifest-path /tmp/t2250-c3ad-5325/Cargo.toml --locked -p modsec --example t2250pairs`; dev debug, 22.71s. Native client freshly compiled with C++17 and `pkg-config --cflags --libs modsecurity`.
- Both clients actually loaded/executed identical restored physical .conf/.tsv files. Native freshly executed all three; each stdout byte-identical original native BEFORE. Native phase return 1 and Rust Ok(Continue); Rust stderr empty. Public tx.m_rulesMessages/processURI(uri,method,version), Rust tx.messages(); no instrumentation/interventions/network.
- Exact public224700–2: AFTER native/Rust ordered records equal, including later TX witness224701. BEFORE Rust witness was224702.
- `assert_bare.py` PASS for native AND AFTER, both rambutan and altered lychee. Covers mixed/reversed phase1 combined/GET last successful original identity, phase2 reversed body combined/POST identity, exact later TX witnesses, middle-only no-transform identity, POST phase availability.
- `compare.py` PASS: parity assertion for public reproduction and method/URI/value-only/fresh-negative controls. Broad matrices NOT equal: each native1680/Rust1646 cumulative records,703 keyed differences/508 final differences. Snapshots repeat observations, not separate cases.
- `assert_controls.py after` FAIL at literal first-spelling assertion (line15). Remaining literal behavior is deferred, not fixed by this checkpoint. Raw/normalized evidence retains other explicit-prefix differences too. No claim of total matrix parity.

Focused example: native AND AFTER225009 upper-mixed-lower logdata `ARGS_NAMES:rambutan=rambutan` with later225013 `TX:k225009n=ARGS_NAMES:rambutan`; reversed gives `ARGS_NAMES:RAMBUTAN=rambutan`, later225012. Previously measured4f7 had opposite original spelling in these phase1 controls. Literal225033 remains Rust `ARGS_NAMES:RamBuTan=rambutan` vs native first successful uppercase/lowercase. See focused-c3ad.json for actual BEFORE/native/AFTER ordered records and the complete raw files for every observation. No identity conclusion inferred merely from selector strings.

## Reproduction/provenance

Extract bundle under /tmp. Do not regenerate inputs. In a clean disposable clone checkout exact AFTER; run:

```sh
p=/tmp/t2250-pairs-5325
bash "$p/reproduce.sh" /tmp/t2250-c3ad-5325 c3ad74353c9afe15ef60cc9d0ab69739dd457012 after
for x in public matrix altered; do
 /tmp/t2250-native-5325 "$p/$x.conf" "$p/$x.tsv" > "$p/$x.native-c3ad.raw" 2> "$p/$x.native-c3ad.stderr"
 cmp "$p/$x.native.raw" "$p/$x.native-c3ad.raw"
done
python3 "$p/compare.py"
python3 "$p/assert_bare.py"                 # PASS
python3 "$p/assert_controls.py" after       # FAIL: deferred literal behavior
python3 "$p/provenance.py"
python3 "$p/collectc3ad.py"
```

Original /tmp physical files were lost at turn reset; restored source-only archive9af1bf1d-58ef-4855-b64f-85369c0550d5. All original source/input SHA256 verified against physical-inputs.before.json; physical-inputs.c3ad.json captures restored physical files used by BOTH consumers now. Byte continuity, NOT original-inode continuity across turns. Historical AFTER reports describe their own explicit endpoints; generic `after` now denotesc3ad743, explicit afterc3ad copies retained. Historical reports' generic reproduction filenames are not evidence of the new endpoint. Actual BEFORE and earlier explicit endpoint outputs preserved without rerunning for packaging.

provenance.c3ad.json: Rust/Cargo1.100.1, C++14.2.0, pkg-config3.0.17, Linux x86_64; official tar SHA verified,481 original source/header files match archive; installed native library equals official build library. Runtime string and optional components retained in raw native outputs. Only allowlisted versions/build settings/paths collected; no process environment/cache dump.

Normalization hex-decodes message/logdata bytes and preserves event order/tx/snapshot/rule identity; statuses kept separately, no collapsing distinct transactions. No full audit/error-log parity claim. Finite benign fruit pass/log observations only, not official suites/random testing/global correctness or independent review. No Clippy/format/test/coverage/safety execution claimed; this is public client measurement. Source-only bundle screened for clients, inputs, commands, ordinary outputs and allowlisted provenance; no binaries, secrets or credentials. Author owns product edits/regressions. Earlier REPORT.md preserves BEFORE procedure and public1074-discussion.json provenance.

This measurement responds to author exact-final-production request. All three new Rust raw stdout files are byte-identical to prior explicit after8bd files; no baseline measurement repeated. Both Rust and native were actually executed anew at this endpoint using the same restored physical inputs. Original inode continuity remains unavailable; hashes verified.
