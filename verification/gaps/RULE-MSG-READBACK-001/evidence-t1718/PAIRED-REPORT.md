# T-1718 participant same-file Rust pairing

Author-design evidence from agent-4107, NOT independent verification or review.
This supplements, does not replace, REPORT.md and native artifact
02fccbfd-dd5d-4090-b568-237127b8b7cc (SHA256
2f379094ec63c115d2aa7e7243d461d09bfa079067b642ec978f0e53a5bc83d8).
Native observations and exact fixtures are reused byte-for-byte, no native rerun.

## Actual revisions and execution

Task workspace.base, independently read through get_task(T-1718):
f457f99a5c80714e79eedddd9388f4ca477da492.
Implementation: aee5982567b869e572a7759b9f623faaaeebbec1.
Both revisions were git-archived into scratch-only separate repositories, then
local git metadata fetched from /workspace. rust-endpoints.txt is actual
`git rev-parse HEAD` from each scratch checkout. No product files were modified;
only the included rust_consumer.rs was copied as a temporary example. Tracked
`git diff --stat` empty for each; primary checkout also remains unchanged.
Cargo.lock was unchanged; build uses each revision's lock with --locked --offline.

Both BUILD steps PASS separately:
- before: CARGO_TARGET_DIR=/tmp/t1718-target-before RUSTFLAGS='-D warnings'
  cargo build --locked --offline -p modsec --example t1718_scratch
- after: CARGO_TARGET_DIR=/tmp/t1718-target-after RUSTFLAGS='-D warnings'
  cargo build --locked --offline -p modsec --example t1718_scratch
Scope: scratch public-API consumer plus modsec library/dependencies, dev profile.
Actual bounded compiler logs in rust-build-{before,after}.{stdout,stderr}.
TEST: these are measured consumer executions, not cargo test or workspace checks.
CLIPPY: not run. FORMATTING: not run. No acceptance claim for either step.
An initial successful build had source/path arguments reversed in load_with_source;
noticed by API source reading before measurement, fixed and both builds rerun.
No measurement results use that faulty consumer. Final executable source included.

rust_run.py invokes each consumer with THE SAME PHYSICAL absolute config path
/tmp/t1718/fixtures/<name>.conf as original native measurements. The original
native-run filesystem is not retained in this turn; fixture bytes are restored
from the immutable archive and /tmp/t1718/fixtures is a symlink to this archive
extraction's fixtures directory, so both Rust versions share the same physical
restored files and original native path spelling. Native-to-Rust identity is
proved by CONFIG bytes/SHA256, not by retention of the original native inode. All 184
Rust processes exit 0: per revision 84 accepted configs, 8 explicit-empty metadata
load rejections, 672 transactions. Each process actually reads the fixture bytes,
prints CONFIG hex, typed load errors, actual lifecycle Result Debug outputs,
actual ordered on_log_delivery callbacks, retained messages and TX readbacks.
All CONFIG hex and fixture hashes are checked. Each ruleset is reused over fresh
PUT, GET, PUT, PATCH, GET, PATCH, POST, DELETE transactions in that order.
URI /nectarine, HTTP/1.1, loopback address/ports match native inputs. Response 200
HTTP/1.1 is attached after request body before response header processing. No
headers/body input, traffic, intervention queries or audit sinks are used.

## Measured results

For accepted fixtures, complete compared semantic match count rises from 51/84
before to 60/84 after. 33 differing files become 24. Exactly 9 fixture observations
change, all nine become matching; remaining 83 fixtures are observationally
unchanged between Rust revisions (including the eight rejecting fixtures).

Six primary SecAction fixtures now match in every compared dimension:
RULE.logdata and RULE:logdata x literal nectarine / present crate-quince /
missing-label crate-. TX.saved is PRESENT EMPTY, source message logdata retains
its declared/evaluated value, downstream count/readback emits present, stored=[],
no value-equality witness. Full ordered host delivery and retained snapshots match
native, for PUT and non-PUT transactions and fresh repeats. No runtime errors.
Additional controls improved: dot+colon empty_label, colon dynamic_empty.
All ordinary unaffected guarded SecRule nonempty controls, actual empty vs missing,
msg controls (apart from preexisting empty-message suppression below), direct
projection controls and eight typed load-error controls retain prior outcomes.

Residuals remain and MUST NOT be claimed fixed:
- Ordinary guarded SecRule RULE:logdata missing-label still errors on PUT:
  State(MissingVariable("label")); dynamic_empty similarly "unset_label".
  Subsequent phase calls return State(PreviousExecutionFailed). Native succeeds
  with present saved crate- / empty respectively and downstream readback.
  The optional seventh ordinary root case is NOT corrected at this head.
- 16 dot-form case-family/member controls still yield State(InvalidMacro(...))
  on matching/executing source; native executes. They cover rule/rUlE family,
  LOGDATA member and mixed-family msg variants, not a blanket casefold request.
- Four guarded mixed-family colon logdata controls (rule/rUlE x literal/missing)
  execute but copy empty on Rust; native copies the evaluated metadata.
- Two SecAction ordinary msg dynamic_empty fixtures copy present-empty correctly
  on BOTH versions, but Rust retains/delivers empty source record 917211 while
  native suppresses it. This is preexisting delivery/retention behavior, NOT a
  copying regression, and not changed here (avoid overlapping #874).
Full per-file/two-snapshot/host/return differences are preserved in
rust-normalized-{before,after}.json; rust-comparison.tsv indexes each fixture.
No newly introduced observable difference found in these 92 fixtures only.

## Comparison and limitations

rust_compare.py compares native vs Rust load accept/reject (not error wording),
transaction order/method, request_headers and logging snapshots (ordered id,
phase, message/data, TX.saved/TX.label missing vs present-empty vs nonempty),
host delivery ordered id/phase/message/data, and all public phase outcomes.
Native return 1 maps to Rust Ok(Continue); URI is construction rather than a
separate Rust API call. Response attachment results are preserved. Native host
strings are retained raw in raw/ and native normalized.json. Native host IDs are
checked against its retained events, whose text/data supplies normalized host
semantics; Rust host callback is independently captured, not inferred from
retained messages. Ignore native formatted boilerplate timestamps/IDs/paths only;
semantic message/data/rule identity/order retained. All fixture content is ASCII,
so public string projections here are lossless. Native integers and Rust typed
errors remain raw; no silent acceptance normalization.

Eight native/Rust load rejections agree in accept/reject only; typed Rust full
SourceError/LoadError debug data is in raw files. This does not validate every
error cause or wording. Runtime-error cases do NOT count compatible merely because
both consumer processes exit 0. No broad cargo tests, product assertions, official
suites, dependency changes/admission, Safety verification or independent approval.
No added product unsafe/FFI, no indirect product §6.4 impact caused by scratch
consumer; author remains responsible for implementation impact assessment.

## Reproduction / source-only preservation

Use supplied reference image and local Git repository with both commits; unpack
this archive to /tmp/t1718-pair. See rust_commands.sh for every replay command.
Run from that path, after removing prior scratch repos/targets if a clean build
is desired. It copies consumer source to scratch only and builds with distinct
locked target directories. To replay just one measurement use:
/tmp/t1718-target-after/debug/examples/t1718_scratch \
  /tmp/t1718/fixtures/action-RULE_dot_logdata-present.conf
No binary, target directory, repository database, environment dump or credentials
are archived. Only allowlisted toolchain/version/lock digest in rust-environment.txt;
original native allowlisted source/license/advisory records remain unchanged.
No network operation or live advisory audit was performed. No new dependencies.
Source/license/advisory limits from native REPORT.md continue to apply.
