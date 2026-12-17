# T-2151 participating-author combined BEFORE/AFTER evidence

Direct Designer measurements; **not independent** verification, review, Safety evidence or acceptance. No product edits or instrumentation. Only fixed local synthetic ordinary fruit pass/log inputs. Historical BEFORE endpoint is actual task workspace.base d0797e29701d72374e6b1fddef128191574164eb; AFTER is 4a32c9585dd28a070e83f795c91f63731fc9bff3, verified primary HEAD, fresh disposable clone HEAD, task checkpoint and public PR #1052 head. PR's moving base is not used as comparison origin.

The prior `/tmp` filesystem was reset between turns. Frozen source/input artifact 93fad933-f759-4eb2-94ed-0c6b000465f4 was restored byte-for-byte and `sha256sum -c inputs.sha256` passed. No claim of original inodes across reset. Restored historical reference and BEFORE records are unchanged; installed-reference measurement was not repeated merely for packaging. For AFTER, the same preserved Rust client opens those restored physical rule and transaction files. Exact corresponding reference inputs were measured in BEFORE. No copied/similar regenerated rules used.

## Actual commands and separate outcomes

```
git clone --shared --no-checkout /workspace /tmp/t2151-pairs/after
git -C /tmp/t2151-pairs/after checkout --detach 4a32c9585dd28a070e83f795c91f63731fc9bff3
# assert rev-parse equals full SHA and status --porcelain empty
cd /tmp/t2151-pairs
sha256sum -c inputs.sha256
python3 reproduce.py --source /tmp/t2151-pairs/after --label after
python3 normalize.py
python3 compare_after.py
```

External Rust client build: offline locked debug build passed (command and endpoint in records/endpoint-after.txt, build output rust-build-after.txt). All 28 client process executions exited zero, which includes printed load/runtime errors and does not imply compatibility. Existing 15 BEFORE evidence assertions passed; 10 AFTER evidence assertions passed. Product build, unit/integration regressions, Clippy and formatting NOT run by Designer; author owns those distinct checks. Checkout status remains clean. No dependency/source/lock edits to product. Reproduction requires a clean checkout at the stated endpoint; no source/binary/cache bundle is supplied.

## Findings

10/28 file-level AFTER observations match installed v3.0.17 at normalized outcome level, versus 3/28 BEFORE. Eight matching AFTER files are core-deferred-write, core-fresh-control, core-positive-control, core-separate-apple, core-separate-condition, core-separate-quince, core-separate-rebind and core-separate-tx; plus two common load rejections (grammar-empty and grammar-missing) make **10/28** total AFTER outcome matches. The 8 core-file matches include the unchanged positive control. All seven changed core setrsc files were load rejects BEFORE and now match full ordered reference records.

The deferred binding discriminators match: same-rule writes/logdata target prior binding, subsequent statements read newly selected binding; separate apple/quince records survive rebinding; TX.label changes select runtime record keys; a new transaction starts unbound but reselecting a prior key reads its stored value. Earlier/later probes and dictionary predicates are preserved. These are observed public outputs, not inferences from internal state.

**Remaining acceptance difference:** grammar-equals.conf has ordinary `setrsc:apple=pear`. Reference ACCEPT; AFTER Rust REJECT at line 3, Syntax `setrsc requires a nonempty resource key`. This file uses exploratory concatenated bare RESOURCE logdata, but that cannot account for the earlier load acceptance mismatch. No claim about its Rust runtime if accepted. Author notified directly.

Other preserved mismatches concern separately unsupported bare RESOURCE or RESOURCE.KEY selectors and unbound assignments. `core-unbound` remains Rust InvalidSetVar versus reference continuation; excluded from claimed setrsc core compatibility, not hidden. Bare macro probes may produce InvalidMacro after now-successful load; several full exploratory files reject unsupported bare RESOURCE variable. Normalized data preserves exact observable differences. No blanket setrsc compatibility claim; all 28 rows reported.

## Records and limitations

REPORT.md retains original BEFORE findings and adapter correction. records/normalized.json now has 84 observations (28 each reference/BEFORE/AFTER). comparison-combined.tsv reports load outcomes and full transaction/message equivalence separately; exact diagnostic text excluded only from rejection-outcome equality, retained in raw/normalized records. assertions-after.json are assertions about evidence, **not** a product pass count. The raw records retain stage errors, unique message identity, data, order and transaction indices. Original client/input manifest unchanged. Re-run normalization before comparison after fresh measurements.

No timestamps/random IDs emitted; none normalized away. Environment collection restricted to versions, endpoint, flags, library path and input/source checksums. Reference uses unmodified installed `/usr/local` pkg-config modsecurity v3.0.17 and public tx.m_rulesMessages/processURI(uri,method,version). Rust uses tx.messages(). No intervention API, traffic, credentials, security testing or instrumentation. No public counterexample was cited or required for this task. Scope excludes body/response phases, audit sinks, optional-component rebuild matrix, arbitrary grammar and general compatibility. Historical reference installation provenance is in REPORT.md and records/environment-allowlist.txt.
