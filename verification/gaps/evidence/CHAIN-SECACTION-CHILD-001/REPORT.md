# T-1751 participating native measurement

## Scope and provenance

Measured locally through the public, unmodified C++ API of installed ModSecurity
v3.0.17. This is **participating native design evidence**, not independent
verification and not a Rust before/after comparison. No repository files were
edited. The Rust implementation, permanent regressions, bilingual Gap update,
and product unsafe reachability assessment remain the author's responsibility.
No new dependency or production FFI is proposed by this evidence.

Only ordinary offline synthetic fruit labels, pass/log actions and TX copies
were used. No policies, interventions, network/live interactions, security
experiments, instrumentation, credentials or session data were involved.
Public transaction and rule fields were read directly, not reconstructed from
hypothetical logs. The client calls processURI(URI, method, version).

### Exact public controls versus reconstruction

* `fixtures/public-original.conf` reproduces the exact original fixture committed
  under #885's `action-boundary-native/fixtures/interrupted.conf` at the mounted
  repository. It contains starter 976900 and independent action 976901 (`lemon`).
* `fixtures/public-two-tail.conf` is verbatim the three rule/configuration lines
  displayed in public #885 comment **7766736846**, with starter 917421 and
  independent actions 917422 and 917423.
* `fixtures/public-reconstructed-child-after-action.conf` adds an explicitly
  **new, reconstructed** nondisruptive `ARGS_GET:child @streq melon` child after
  action 917422, before action 917423. This demonstrates the described boundary,
  but is **not claimed to be the identical unavailable residual fixture** from
  that comment. The public artifact c284a1be-da3b-4609-b053-aeb4ecacf67f returned
  `artifact unavailable`, and its original producer was unavailable. The active
  author approved proceeding with this clearly labelled reconstruction.
* All `named-*`, `child-*`, `invalid-*` and ordinary-default fixtures are newly
  chosen controls, not purported recovered historical inputs. The named
  controls use ordinary query arguments, not request headers.

Every config and the ordered transaction file are actual physical inputs to
both file/text native runs. Only the two exact historical public controls use
inert artificial X-Fruit1/X-Orchard labels. Inputs are `inputs.tsv`, five tab
separated fields: transaction label, method, URI, X-Orchard label or `-` for
absent, X-Fruit1 label or `-`. Seven fresh transactions reuse each loaded ruleset.
Their URIs exercise all-hit, last-child-miss, starter-miss, middle-miss,
absent-arguments, all-miss, repeated-all-hit.

## Reproduce in scratch

Extract this source-only bundle to `/tmp/native1751` or another local directory:

```sh
cd /tmp/native1751
./reproduce.sh
cat raw/analysis.stdout
```

The script compiles the supplied executable C++ client source:

```sh
c++ -std=c++17 -Wall -Wextra -Werror client.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/native1751-client
/tmp/native1751-client file "$PWD/fixtures/named-one-action.conf" "$PWD/inputs.tsv"
/tmp/native1751-client text "$PWD/fixtures/named-one-action.conf" "$PWD/inputs.tsv"
```

The executable is scratch-only and is not archived. Each invocation loads the
entire file once, then executes seven transactions on that ruleset. Each calls
connection, URI, artificial label headers, request headers/body, response
headers (200 HTTP/1.1), response body, and logging, in that order. Bodies are
empty. No intervention API, audit/debug destination, or custom logging callback
is configured. The in-process connection API receives literal loopback metadata;
it does not open a connection or transmit traffic.

`raw/*.stdout` and `raw/*.stderr` are actual unnormalized results, including load
errors, phase returns, public group roots/member links and source line numbers,
retained message order/id/message/data, and TX `resolveFirst` presence/value at
phases 1, 2 and 5. Repeated messages in later snapshots are cumulative readbacks,
not duplicate deliveries. `analyze.py` asserts the observed bounded results and
creates `summary.json`. It does not infer or claim Rust parity. The reproduction
script uses supplied fixtures; optional `python3 generate.py` regenerates them.

## Measured results

C++ build: PASS with warnings as errors. 13 configurations in each of two loading
modes; 11 accepted and 2 rejected in each mode. **154 completed fresh native
transactions**, each through phases 1–5. Every actually printed host return was
1. Normalized file/text observations agree exactly (mode/config path preamble
excluded). All exact prefix/child/action/message/TX/fresh assertions pass.
No Rust build, test, Clippy or formatting command was run by this native-only
assignment. No safety finding is claimed.

| Fixture | Native loading and effective grouping |
|---|---|
| public-original | Accept; 976900 extent1, 976901 independent extent1; only lemon delivered |
| public-two-tail | Accept; 917421 extent1, 917422 independent phase1, 917423 independent phase2 |
| public-reconstructed-child-after-action | Accept; 917421 extent2 (lines2+4), 917422 remains independent line3, 917423 independent phase2 |
| named-one-action | Accept; starter 918701 extent2 (lines2+4); independent 918702 remains a first-class group at line3; later group 918705 retained |
| named-two-actions | Accept; starter extent2 (lines2+5); actions 918702/918703 remain separate, in their declaration-relative order |
| named-three-links | Accept; starter extent3 (lines2+4+6); actions 918702/918703 remain separate at lines3/5; later group retained |
| named-completed | Accept; ordinary contiguous completed chain extent2; action and later groups retained |
| named-tail-only | Accept; starter extent1 without terminal delivery, independent action retained; prefix TX effects still occur |
| child-id | Accept; explicit child id918709 remains a member of starter group, not an independent root |
| child-phase | Accept; explicit phase:1 child remains a member of starter group |
| ordinary-default-phase | Accept; ordinary explicit-ID rule with omitted phase executes in phase1 |
| invalid-orphan | Reject; same nondisruptive id-less rule without pending starter: Rules must have an ID (source line2) |
| invalid-pass | Reject; explicit pass child after action: Disruptive actions can only be specified by chain starter rules |

Native public phase slots are raw 2 for declared phase1 and raw 3 for declared
phase2. `declared_phase` in the client is the public `getPhase()-1`; raw slots
are also retained. No member is counted as a separate top-level group. Positive
native load return is not treated as the number of all chain members.

### Crucial ordering: a child's grouped evaluation precedes an intervening action

For named-one-action full hit:

1. Phase1 message 918701 `apple [melon]/[]`, data
   `fruit=apple;child=melon;action=`.
2. Phase1 message 918702 `guava [apple]/[melon]`.
3. Phase1 message 918705 `later-melon [guava]`.
4. Phase2 message 918704
   `read [apple]/[melon]/[guava]/[]/[melon]/[]/[]`.

The child, although declared after action 918702, sets TX.child=melon and
TX.child_saw to a **present-empty** copy of TX.action before the action executes.
Action 918702 then sets TX.action=guava and TX.copy=melon. The phase2 reader saves
TX.saved=melon. This is directly observed from real messages and collection
reads. It rules out executing the action between parent and child, silently
turning the child into a new root, dropping the action, or delaying the group
past that action. It does not claim an internal callback/step trace.

For named-three-links full hit, actual phase1 message IDs are
918701,918702,918703,918705. Action 918703 sees `pear [melon]/[plum]/[guava]`.
Thus the entire three-member group is evaluated first, and both independent
actions remain in their original relative order; neither is absorbed/dropped.

### Hit/miss prefix effects and fresh isolation

In the three-link control:

| Input | fruit | middle | child | child_saw | action | copy | starter delivered |
|---|---|---|---|---|---|---|---|
| Full hit | apple | plum | melon | present-empty | guava | melon | yes |
| Last-child miss | apple | plum | absent | absent | guava | present-empty | no |
| Starter miss | absent | absent | absent | absent | guava | present-empty | no |
| Middle miss | apple | absent | absent | absent | guava | present-empty | no |
| Absent/all miss | absent | absent | absent | absent | guava | present-empty | no |

The second independent action always sets second=pear. The later TX:child rule
runs only when child=melon. Phase2 saved is present-empty on a miss, not absent;
it is melon on full hit. Retained phase2/phase5 observations agree exactly.
The repeated last hit equals the first hit at every recorded snapshot; misses
following a hit do not inherit fruit/middle/child/later. Every transaction is a
new public Transaction object on the same RulesSet.

The two-link control behaves analogously without a middle link. Its middle-miss
input still hits because that fixture does not reference the middle argument.
Completed-chain and tail-only controls preserve their separately measured
behavior: tail-only starter effects on hit without starter message delivery,
and actions on both hit and miss. The exact public two-tail control copies
apricot on hit and present-empty on miss, while always running its independent
actions. The reconstructed child control gains native starter delivery only
when both its starter and child hit.

## Environment, sources, advisories and limitations

`provenance/` contains allowlisted compiler/platform/pkg-config settings, upstream
Apache-2.0 license text, native tar/library/selected source hashes before the
final run, successful unchanged-hash verification afterwards, and comparison of
three relevant local native source files with the Appendix A release tar. The
tar hash is f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50;
pkg-config, installed header macros, and runtime report v3.0.17. The existing
configure summary labels itself `v3.0.16-70-g19257539`; that historical label is
preserved rather than substituted for the checked installed/runtime version.
The summary lists optional components and LMDB disabled. Sources were not
modified or rebuilt. Hash checks cover the named files, not every installed
binary dependency; they are not a complete supply-chain proof.

Known public advisory metadata was checked **offline** from the already
Git-maintained #885 native evidence metadata (30 records). Only public advisory
identifiers, dates and URLs are copied into this bundle. This is not a new
online advisory sweep or assurance the required reference has no advisories;
no advisory was exercised. No crate/dependency change, Cargo audit/deny command,
registry release-age audit or production libmodsecurity dependency is involved.

Native public load outcome is integer plus diagnostic string, not a Rust typed
error. Categorizing the two rejection reasons here does not establish the
engine's required typed errors or all invalid-child placement behavior. In
particular explicit child ID and phase:1 were accepted in these measured cases;
they must not be mislabeled blanket rejection controls. Extra unsupported child
features must not be accepted by inference from this limited matrix.

Not covered: the separate dangling two-member EOF root (deliberately omitted),
all malformed child properties, split incremental loading/includes, configured
default actions, other phases of chain matching, callback/error rendering,
severity/tags, audit files, intervention handling, transformations beyond
`t:none`, persistent collections, concurrency, official/CRS suites, random-scale
coverage, Rust parity, current-head §6.4 or independent acceptance. No claim of
full engine compatibility. Preserve source/raw evidence in the author's Git
before/after bundle and permanent exact behavioral regressions; do not weaken
rejection tests without measuring the identical old case.
