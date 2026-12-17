# T-2392 participating Designer author evidence: BEFORE

Not independent review, integration verification, safety evidence or acceptance.

## Endpoints and source
Actual task workspace.base and disposable clean source clone HEAD both
6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21.
Primary product checkout untouched. Clone /tmp/T2392-before has only a temporary
example consumer copied from client.rs. Installed reference is unmodified
ModSecurity v3.0.17; pkg-config and runtime identify 3.0.17. Appendix A source
tarball checksum agrees. No archived executable, product edits, instrumentation,
intervention calls, traffic, security tests or unsafe/ABI tests.

All 146 PR #962 discussion entries were traversed to next_offset=null.
public-comment.txt is full public comment7806780152. public.conf is the exact
UTF-8 LF apache fence extracted from that body, compared byte-for-byte.
Prior public PR #923 discussion was also paged to null; prior-public-comment.txt
is full comment7779953515 and original.conf prepends SecRuleEngine On to its
exact reduced 893209 apache fence. Historical whole fixture/client bytes were
not used and are not asserted available. These reduced public inputs are
reconstructed from publicly specified text, not claimed original historical
inodes or execution.

## Shared input and API method
Both independently compiled clients open the same physical *.conf and *.tsv
files in /tmp/T2392-paired. cases.txt selects configuration/header combinations;
standard-cases.txt preserves its standard contents; original-cases.txt selects
the original reduced control. Rulesets reused for three fresh transactions
per case; repeated rule loading occurs per config/header pair. No state is
shared between fresh transactions.

PATCH /orchard/nectarine; protocol 1.1; Host orchard.invalid; empty bodies;
pre-attached response headers; phases1/2/3; response200/HTTP/1.1 on native
(Rust default response metadata). Native processURI(uri,method,version).
Public retained messages: native tx.m_rulesMessages and Rust tx.messages().
Actual TX values: native m_collections.m_tx_collection->resolveFirst and
Rust tx.tx_get(). No intervention call/status claim. Native phase return
integers1 and Rust Continue are recorded separately, not equated.

## Observed results (not inferred assertions)
24 standard config/input pairs ×3 fresh repeats ×3 cumulative phases =
216 snapshots. 171 agree and 45 differ. All differences occur on broad
/^X-.*$/ @rx .* across the five nonempty inputs. Native retained logdata and
TX.p1s3/p1s3n select the actual inserted X-Other=guava occurrence, or
X-Else=guava after the unrelated label alteration. Rust instead selects
X-Crate=apricot, reversed x-crate=fig, or changed-last X-Crate=papaya.

The exact public mixed fixture therefore reproduces the public mismatch.
Reversal and same-spelling controls still select guava natively; this is not
explained by first/last insertion. Narrow anchored /^X-Crate$/, literal
X-Crate and broad @streq apricot agree in all snapshots, including actual case
of name and value. Predicate with final papaya has no match on either.
Empty fresh input has no message or TX value on either.
All retained message IDs/text/logdata/ordered tags and TX presence/bytes
are compared, not merely phase results. See before-summary.txt and raw records.

Original public reduced 893209: 18/18 snapshots agree (basket + empty ×3×3).
Actual native and Rust logdata is RESPONSE_HEADERS:X-Basket=nectarine;
TX.p1s9=nectarine, p1s9n=RESPONSE_HEADERS:X-Basket. Original controls retain
no stale TX state in empty transactions. This does not claim replay of the
full historical35-rule fixture.

## Normalization and assertions
Raw stdout is retained as *.raw. MSG/TX records encode bytes in hex; '-' means
absent, not empty. Normalized JSON decodes hex without changing case, sorting,
removing ordered tags or dropping names. Transaction/repeat/phase keys retained.
Only these retained message/TX records define equality. Native default stderr
logs also contain ordinary generated transaction IDs; those are retained raw
in native-version.txt but not compared. Complete audit/error-log equivalence
is not asserted. No randomness/time fields enter compared MSG/TX records.

compare.py actually executed: snapshot count, allowed phase return types,
determinism across repetitions/retained phases, fresh absence, existence of
original mismatch and equality of narrow/literal/predicate controls all PASS.
Original ordered-record equality and expected nectarine logdata assertions
actually executed separately, result original-before-summary.txt.
These assertion outcomes are separate from 45 observed incompatibilities.

## Build/check tracking and reproduction
C++17 pkg-config compile PASS (native-build.log).
Rust cargo run --locked -p modsec --example t2392_pair -- /tmp/T2392-paired
PASS (standard and original; before-build.log/original-before-build.log).
The first build was normal inherited cached Cargo configuration in a new source
clone; no clean uncached-build claim. No target deletion/relocation.
No cargo test, build-only, Clippy, formatting, workspace, §2.1 disruptive
example, official/CRS/random suite or safety validation was run by this study.
Author owns production checks and permanent regression tests.

SOURCE=/path/to/disposable/base-checkout LABEL=before bash reproduce.sh
rebuilds clients and runs preserved shared files. Script copies temporary
consumer only into the disposable source checkout. Use exact recorded base
SHA, inherited Cargo settings and installed native v3.0.17.
Cargo.lock and allowlisted environment/version/hash facts are retained.
No dependency changed; no new advisory/license claim is made.

## Limits and continuation
Finite ordinary synthetic fruit pass/log observations only. No full variable
domain, complete message fields/audit sink, phases4/5, count/request/chain/
multiMatch behavior, concurrency, native helper ABI/failure or universal order
claim. No historical attribution or complete compatibility claim.
Source-only archive excludes compiled clients/build outputs. Physical files,
clone and client sources remain preserved in /tmp for exact-checkpoint AFTER
once requested; endpoint provenance will remain separate.
