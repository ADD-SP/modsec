# Author paired post-integration measurement

Participating designer agent-4970: author evidence, NOT independent review,
verification, safety evidence or acceptance. Exact requested production endpoint
c34f440365d0985e972fa221b14ee3a8c531d610; original task fork
b23289e6502afcd9ecd9aa56220e2dfe5964bd8d.

## Actual result

Built both unchanged source clients anew. All five configurations loaded in
both consumers; all 60 separate transactions completed. Each of bare, prefix,
mixed, literal and TX has 12/12 equal ordered public rule-message arrays and
12/12 paired successful connection/header/body return classes. No mismatch in
that projection. Remeasured native normalized records also equal original BEFORE.
Bare empty-write stores plum; subsequent absent-read, empty-read and empty-last
show label=plum on both consumers. Repeated order and mixed header-name case
controls remain equal. Rust-only key getter reports Some("") for empty binding;
there is no corresponding native public getter. Native visibility is inferred
only from subsequent rules, not fabricated host readback.

comparison-integration.json and integration-comparison-output.txt separate
observed compatibility from assertions. The first printed array comes from
compare.py import, which checks ORIGINAL BEFORE known answers (36 dynamic
differences and 24 equal controls); it is NOT the integration result. The second
array describes this measurement: all 60 agree. The integration assertion passed.

## Inputs, execution and reproduction

Restored verified source-only artifact 85398063-bd97-4f2c-8458-8d1e6495f997
(archive SHA256 902b062d0c884988a72c97d383337ee9780394d74d8a66fd381cb2540196256f).
Prior scratch files did not survive replacement: identical bytes restored,
not cross-turn physical inode continuity. No regeneration or edits to clients,
rules or inputs. For this run both consumers read the SAME physical *.conf,
cases.txt and inputs.tsv, verified before/after. Preserved physical files now
reside at /tmp/t2104-evidence. Integration source/input hashes included.

Fresh disposable local source /tmp/t2104-reproduction.sc30Ql/source was checked
out at the exact SHA (asserted by reproduce.sh). Only addition was the public
Rust example client in that clone. Isolated fresh target, locked dev build
succeeded; C++ source compiled with g++ -std=c++17 and pkg-config modsecurity.
Installed runtime reports ModSecurity v3.0.17 (Linux). See integration-build.txt,
integration-endpoint.txt and versions-integration.txt. Product /workspace stayed
clean: no source edits or commits. Build exit 0 and comparator exit 0 are distinct
checks. No product tests, Clippy, formatting or coverage run/claim.

```
bash t2104-evidence/reproduce.sh /workspace c34f440365d0985e972fa221b14ee3a8c531d610 integration
python3 t2104-evidence/compare-integration.py
```

Local repository must contain exact SHA. Reproduction rewrites native.raw.tsv
and rust-integration.raw.tsv; frozen native-integration.raw.tsv records this run.
All raw records and stderr retained. Prior BEFORE and AFTER records retained;
consult README.md and AFTER.md for their respective endpoint scopes.

## Scope and non-comparability

Fixed local ordinary synthetic fruit labels, pass/log only; no traffic,
interventions, instrumentation, suites, security research or real data.
Five fresh rules/engine instances per consumer; twelve ordered transactions
reuse each configuration's state. Raw POST/GET, ordered header inputs and phase
calls are in inputs.tsv and unchanged clients. Native processURI(uri,method,
version), m_rulesMessages; Rust Request and messages() only public interfaces.
Native explicit loopback connection setup versus Rust default connection context
is not an identical context; no rule inspects connection fields. URI/header-add
returns and native numeric load counts lack Rust equivalents. Rust-only key
getter lacks native equivalent. Equal projection is ordered ID/message/logdata
and connection/header/body success classes, not full host-API identity. Full
stderr/audit semantics, later phases, expiry, other stores and general engine
compatibility unmeasured. No nondeterministic fields in compared message
projection; native stderr retains synthetic random IDs and local paths without
claiming cross-engine ID equivalence. Allowlisted nonsensitive versions, flags,
hashes and paths only; no full environment, caches, binaries or credentials.
