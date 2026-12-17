# Participating Designer paired evidence (author, not independent)

## BEFORE
Actual T2313 workspace.base and disposable source endpoint:
c41bda30222d195c86e58476e6587fd3bf2c23b8.
Primary product checkout untouched. The freshly created detached worktree
/tmp/t2313-before built a new Rust example from client.rs. Native client.cpp
was freshly compiled against installed unmodified /usr/local v3.0.17 via
pkg-config. Installed library was reused, not independently rebuilt/certified.

Public provenance: read_discussion PR1091 exhausted next_offset=null,
all eight full bodies retained in public-discussion.json. Exact public comment
7802410229 directive is checked by prepare.py and public-origin.txt:
SECRULEUPDATETARGETBYMSG 'LoQuAt' 'ARGS_GET:crate'
The public comment does not provide complete historical conf bytes.
The shared complete conf is an explicitly disclosed reconstruction around
that byte-exact directive, not a claim of historical fixture identity.
Other public examples are context, not claimed as complete reruns.

Eleven configurations; native accepts six, Rust nine. Both reject missing
and extra operands. Public and altered single-quoted target configurations
are native-rejected/Rust-accepted. Native public rejection is line6,column51,
"Expecting a variable". No native transaction exists after rejected load.

Six common accepted configurations produce 60 ordered phase snapshots:
all equal in IDs, msg, logdata, ordered tags and multiplicity. Each ruleset
is reused by five ordered independent transactions: added hit, added miss,
original hit, both hit, fresh miss. Lowercase message-selector control
does not select mixed-case message. Single-quoted selector + bare target,
double quote and bare target forms, case-varied keywords work.
Method-control message87300 discriminates actual GET call argument order.
Later phase2 witness87303 observes TX.hits: original+added counts2;
single-hit counts1. Miss after hits has only method control; no TX leak.

Separate residual: older-spaces.conf uses
SecRuleUpdateTargetByMsg 'fruit label' "ARGS_GET:basket".
Native rejects at label token, Rust accepts and executes. This is NOT
the single-quoted target problem and is explicitly outside the repair scope.
Do not describe all prior single-quoted message selectors as native-supported.

317 BEFORE assertions passed, including assertions explicitly expecting known
differences. Assertion success is NOT compatibility success for those loads.
A preliminary assertion assumed old spaces form would load; native disproved
that assumption, and it was corrected to preserve actual evidence. A leading
blank emitted by native missing-operand loading is retained raw, ignored only
when finding explicit LOAD records. There is no engine-output filtering.

## Host inputs and observables
Both fresh clients read the SAME physical conf and case TSV paths, not copied
equivalent rules. physical-inputs-before.json records hashes, size, inode/device.
Native processURI(uri,"GET","1.1"), Rust Request::with_uri(b"GET",uri).
Both execute request header then body phase; fresh transaction per row,
one shared ruleset/configuration; default settings other than SecRuleEngine On.
No request/response headers or nonempty bodies are supplied; no connection,
response or logging stage is invoked. Public m_rulesMessages and tx.messages()
observations are recorded after each phase, in order. Strings are losslessly
hex encoded raw; normalized.json decodes known UTF-8 fixture fields.
Native returns1, Rust Ok(Continue), retained separately and asserted per API;
neither is inferred to be HTTP/intervention status. No intervention API.

## Reproduction
Source-only package. From extracted directory:
  bash reproduce.sh /path/to/disposable-checkout EXACT_SHA /tmp/result
This verifies actual checkout HEAD, adds only a scratch example to that
disposable checkout, builds both clients from source with locked Cargo
dependencies and pkg-config, rereads packaged shared files, records stdout,
stderr, build logs and endpoint, removes native executable from result.
Do not use primary product checkout. Analyze packaged results:
  python3 analyze.py before
For new results, place them in a directory named before/after beside scripts.
prepare.py documents original input preparation and exact public-line check;
DO NOT rerun it between BEFORE and AFTER: preserve physical files.
environment.sh plus version.cpp reproduce allowlisted environment inventory.
BEFORE command actually executed:
  bash /tmp/t2313-pairs/reproduce.sh /tmp/t2313-before c41bda30222d195c86e58476e6587fd3bf2c23b8 /tmp/t2313-pairs/before
  python3 /tmp/t2313-pairs/analyze.py before

## Scope and limitations
Finite ordinary synthetic fruit pass/log only; no traffic, credentials, corpus,
policies, interventions, instrumentation, safety research or internal tracing.
No product edits/commits. No independent review or conformance claim.
No official suite, random testing, §2.1 deny example, Rust tests, Clippy,
fmt, coverage or Miri run/claimed by this evidence package. Product author
owns such tests. Build is distinct from paired execution/assertion outcome.
No audit/error log sink, response, Include, arbitrary target families,
concurrency/persistence, target-identity or phase-ordering conclusion.
The installed reference runtime reports ModSecurity v3.0.17 (Linux);
allowlisted build/runtime versions and release-tar/library hashes retained.

## Combined AFTER and replay provenance
Measured AFTER exact production checkpoint:
6b98b425611c7157fee7faec72211af64803d7e4.
Its actual parent is the verified task workspace.base
c41bda30222d195c86e58476e6587fd3bf2c23b8.
Production source delta from 6b98 to author checkpoint
31fcc81185e8dc9145c6e2ba6e2d2d46e124f8d5 is empty; the only modsec
file changed between those endpoints is tests/target_update.rs.
Measurement endpoint remains 6b98, not an unmeasured descendant.

The next execution environment did NOT preserve prior /tmp files. Original
historical inode continuity is therefore lost and is NOT claimed. Recovered
source-only artifact 925082fb-b997-4a51-bdbd-8a7ff28bbde7 (SHA256
51765e27688961ee72605b3fd58c0a6da04973836fe587afb264261c962efe0a)
contains all original bytes and observations. No fixtures were regenerated.
Original observations are now under original-before/. Restored fixture bytes
and sizes match original physical-inputs-before.json exactly. On this restored
set I repeated BEFORE in a fresh detached disposable source worktree and then
measured AFTER in a second fresh detached disposable worktree. Both Rust and
native clients in BOTH new runs read the SAME restored physical rule/TSV files;
device/inode/bytes before and after match (physical-inputs-restored.json and
physical-inputs-after.json). compare.py verifies these assertions.

BEFORE replay normalized records exactly equal the original measurements.
Native normalized observations are identical between new BEFORE and AFTER.
Fresh native and Rust source builds succeeded separately for both endpoints;
build logs retained. AFTER: native accepts6, Rust7; six common accepted
configurations yield60 equal ordered phase snapshots, zero differing snapshots.
279 AFTER assertions pass; the smaller count reflects no Rust transactions
executed after the two newly rejected single-quoted target configurations.
BEFORE replay: native6/Rust9,60 equal snapshots,317 assertions passed.
The ONLY changed Rust observations are public-single and altered-single:
both now reject loading, matching native. Public rejection is at line6 in both;
Rust reports Syntax with file context, native says Expecting a variable.
Diagnostic wording/column parity is not claimed. Every other Rust normalized
record is unchanged. Residual older-spaces.conf still native-rejected and
Rust-accepted: preexisting selector-with-spaces difference, not repaired here.
Assertion success must not be represented as whole-scope compatibility success.

Actual new commands (run in this order, scratch examples only):
  bash environment.sh > environment-repeat.txt 2>&1
  bash reproduce.sh /tmp/t2313-before c41bda30222d195c86e58476e6587fd3bf2c23b8 /tmp/t2313-pairs/before
  python3 analyze.py before
  bash reproduce.sh /tmp/t2313-after 6b98b425611c7157fee7faec72211af64803d7e4 /tmp/t2313-pairs/after
  python3 analyze.py after
  g++ version.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2313-version
  /tmp/t2313-version > runtime-version-repeat.txt
  python3 compare.py
Use git worktree add --detach for fresh disposable checkouts at each endpoint;
do not put scratch examples in primary product sources. Installed unmodified
native runtime again reports ModSecurity v3.0.17 (Linux); environment-repeat.txt
contains only allowlisted versions/build settings/source and library hashes.
The installed native library hash matches the original run. No product source
was edited, no implementation commit created, no engine tests/Clippy/fmt or
independent verification claimed. All conclusions remain author evidence.
The combined archive excludes executables, target artifacts and Git databases.
