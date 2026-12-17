# T-2104 author paired BEFORE evidence

Participating designer agent-4970; NOT independent verification or acceptance.
Product base verified from get_task.workspace.base and git rev-parse:
`b23289e6502afcd9ecd9aa56220e2dfe5964bd8d`.
Read public #1007 discussion through next_offset=null, including full review #6383360210.
The cited old artifact was not needed/read: these are fresh reconstructions of its
public `initcol:resource=%{REQUEST_HEADERS:X-Bucket}` example, not claims of exact
original files. No product edits, commits, instrumentation, suites, interventions,
traffic or native production linkage.

## Actual conditions and observations

Both source-built public consumers read the SAME physical cases.txt, *.conf and
inputs.tsv under `/tmp/t2104-evidence`. Files and hashes are retained unchanged
for AFTER. Five configurations, twelve separate transactions each, fixed listed
order; fresh engine/rules per configuration, reused rules and collection state
within it. Request URI `/orchard/check`, raw methods POST/GET from inputs.tsv,
protocol HTTP/1.1, ordered headers as listed, no other headers/body supplied.
Native processConnection uses loopback literals only (no sockets); processURI is
called `(uri, method, version)`. Rust Request::with_uri(method, uri) plus
with_protocol and with_headers; process_connection uses its default host context,
not an explicitly paired connection context. Rules inspect no connection values.
Native public processURI/addRequestHeader have no separate Rust return equivalent.

Both load all five rule files. Native load counts 6/6/6/6/7; Rust exposes success,
not these native counts. Connection returns native 1 / Rust Ok(Continue).
All native URI, header-add, headers and body returns are 1.
Rust bare/prefix/mixed: every header phase returns typed
`Err(State(InvalidMacro("REQUEST_HEADERS:X-Bucket")))` (mixed uses x-bUcKeT),
then body returns `Err(State(PreviousExecutionFailed))`; no RESOURCE key bound.
The method GET message before the failing action is retained, so this is not
inferred solely from return codes. **36 executions diverge**, not passes.
Literal/TX controls: 24/24 ordered message arrays agree exactly, headers/body
return Ok(Continue). These controls are actual executions, not just load checks.

Native request-label visibility: POST quince writes plum in one transaction;
GET fig remains empty and later GET quince sees plum. POST explicitly empty
writes plum; later absent and explicitly empty both read plum. Repeated values
[quince,fig] read empty; [fig,quince] read plum. Mixed header-name case and mixed
selector spelling behave the same. [empty,fig] reads empty; [fig,empty] reads plum.
These results support last-supplied-value selection in this finite ordinary
setting. They do not expose a native bound-key getter: key identity is inferred
from later observable rule/logdata visibility, not asserted as public native
host key readback. Bare empty/absent succeeds natively; prefixed key and controls
are measured separately. Rust-only key readback is explicitly non-comparable.

`compare.py` preserves ordered {id,message,logdata} records, per-method raw returns,
native header-add results and Rust-only keys; missing Rust fields are not filled
with native equivalents. No timestamps/random IDs occur in this normalized
projection. Native stderr is also retained, with its original nondeterministic
synthetic transaction IDs and source paths. Normalization does not claim to
compare full native stderr wording or IDs against Rust. Message labels are not
expanded to fabricated host state. No assertions about phases 3–5, audit logs,
expiry, arbitrary labels/bytes, non-keyed selectors, user/session data or general
compatibility. Normalizer assertions are distinct from compatibility results:
BEFORE known-answer checks passed while dynamic compatibility fails.

An initial client reused one native ModSecurity engine across distinct rule sets,
which leaked native collection state across configs unlike default Rust. That
setup was rejected; final client creates fresh native engine per config and ALL
native cases were rerun. Initial Rust client used a nonexistent Header::new;
fixed to public Header fields, rebuilt, and all cases rerun. Neither adapter
failure is a product failure. Only final trustworthy observations are retained.

## Reproduction and checks

`bash reproduce.sh /workspace b23289e6502afcd9ecd9aa56220e2dfe5964bd8d before`
uses a clean disposable local source clone and a new isolated target dir. It adds
only the source client as an example in that disposable clone; never edits product
checkout. Installed unmodified libmodsecurity is compiled/linked using pkg-config.
See versions.txt and input-sha256.txt. No archived executables or build caches.

Actual initial build commands match reproduce.sh, with source
`/tmp/t2104-before-src`, target `/tmp/t2104-before-target`, binary `/tmp/t2104-native`.
Final source consumer builds succeeded; Python known-answer checks passed.
No product tests, Clippy, formatting, coverage or workspace acceptance runs were
performed/claimed for this evidence-only assignment. Those are separate checks.
Exact physical files remain in /tmp/t2104-evidence awaiting concrete AFTER request
on an exact checkpoint; fresh source/target checkout must be used for that SHA.

## Exact integrated-head paired measurement

The subsequent author-side rerun at integrated production endpoint
`c34f440365d0985e972fa221b14ee3a8c531d610` is documented in
`evidence/integration-c34f440/REPORT.md` (Chinese: `REPORT.zh-CN.md`). Both
unchanged source clients were rebuilt and consumed the same verified physical
rules and inputs. All five configurations and 60 ordered synthetic transactions
completed; the stated ordered-message and phase-success projections matched
60/60, including empty RESOURCE-key persistence and later absent/empty reads.
Raw ordered records, comparison output, exact build/version/source-input
provenance, and stderr are retained alongside the report. This is participating
designer evidence, not independent verification. Its projection and limits are
explicit; it does not claim general compatibility. Build and comparator exits
are separately recorded; no product tests, Clippy or formatting are claimed by
this evidence rerun. This current-head report supersedes neither the historical
BEFORE evidence nor its measured regression; both remain preserved.

## Empty-key clear interaction (public report #7795102242)

The independent combination trial found a distinct failure at published head
`9830a4007c859edbdbbc566675d508d08604147f`: `setvar:!RESOURCE.label` on an
empty rule-selected key errored, although assignment, arithmetic and nonempty
clear controls worked. Participating designer BEFORE evidence is preserved
uncompressed under `evidence/clear-empty-key-before/`; `REPORT.md` gives exact
source-built v3.0.17/Rust commands, fixture construction, ordered counts and
limits. Both consumers used the same five physical configurations and inputs.
Bare/mixed dynamic clear failed in Rust while native cleared and later reported
the member absent; prefix/literal/TX and named pear controls matched their
measured behavior. This is distinct from unbound RESOURCE assignment, which is
out of scope.

The fix uses `ResourceCollection::bind_rule_key` for the rule-only clear path;
the public host bind API remains strict. Permanent regression
`resource_empty_rule_key_can_be_cleared_across_transactions` is in the shared
`persistent_collection_integration_tests` module. At checkpoint
`bb93cd01d9596675a1622a947f1cffac68c2848f`, the focused test, the complete
`modsec` lib tests (280), and `resource_binding_action` (22) passed. Locked
`-D warnings` package build and package all-target Clippy passed; nightly fmt
initially found only formatting in this test, which was fixed and the check
rerun. Matched native AFTER evidence is recorded under
`evidence/clear-empty-key-after/`. At exact production checkpoint
`bb93cd01d9596675a1622a947f1cffac68c2848f`, rebuilt Rust and unmodified
installed v3.0.17 source clients consumed the same fixtures and inputs for all
70 transactions. Participating designer reports 70/70 ordered message arrays
and 70/70 successful phase pairs; absent, empty and repeated-empty-last clears
remove the member, while named pear, prefix, literal and TX controls continue
to agree. BEFORE on `9830a400` was 58/70 message and 64/70 phase pairs. Because
the original temporary filesystem was unavailable across turns, exact bytes
were restored from the source-only BEFORE artifact and checked against all
seven hashes; cross-turn physical identity is not claimed. Within each paired
run both clients used the same physical files. This is participating author
evidence, not independent verification. Scope is finite synthetic pass/log
cases; no broad compatibility claim. No unsafe/FFI or §6.4 objects are affected.

## Exact integrated-head paired remeasurement (2b9d25a4)

Artifact `6c13c91f-8055-4d8e-b707-4b1c20ead8f0` was restored and its
SHA-256 verified (`109dcd499acc01e2032e3e1c0bcf241fd9c2fa281d2ebfd394c2830c59107c5`).
Its full text/source evidence is now checked in uncompressed under
`evidence/t2104-current/`; start with `EXACT-2b9d25a4.md` (and its Chinese
counterpart). This is participating designer evidence, not independent
verification. Two detached exact-head locked Rust source builds and source-built
clients against the installed unmodified public v3.0.17 used identical physical
rule/input files within each paired run. They cover 60 header-macro transactions
and 70 empty-key write/read/clear transactions. Ordered messages and applicable
phase-success outcomes match 60/60 and 70/70 respectively. The report documents
restored byte-identical inputs, non-comparable public API observations, exact
commands/versions, and limitations; no general compatibility claim is made.
No §6.4 unsafe objects are affected. This paired measurement does not replace the
separately recorded Rust build/test/Clippy/fmt results.
