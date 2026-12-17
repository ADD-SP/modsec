# T2483-001: plural candidate identity

Scope: PR #1185 comment 7815715480, reproduced on assigned base
`6fb0fd28dc78ca1c6f2b098913a84cd269dc5297`. This is separate from singular
starter identity PR #1191; no existing assertions were removed or weakened.

`MATCHED_VARS` and `MATCHED_VARS_NAMES` select source entries using their original
keys. A successful candidate must expose `FAMILY:original-name` through
`MATCHED_VAR_NAME`, not just `original-name`. The fix qualifies the successful
candidate identity only after selection. Value projection, predicates,
transformations, actions, rule IDs and log associations are unchanged.

## Reproduction and evidence

Run `bash verification/gaps/T-2483-plural-identity/run.sh` from the repository.
The native client uses unmodified released v3.0.17 public APIs, with no
instrumentation. `environment.out` records runtime/build versions, archive hash,
inherited flags and byte comparison of released C/C++ source/header files.
`native.out` retains original logs including unique transaction IDs. No official
corpus was used. Audit is Off, no external traffic is sent.

Twelve configurations cover query/header × values/names × keyed/anchored-regex/
neighbor-miss. Each ruleset is reused for hit, different fruit, absent input,
fresh hit. Headers include repeated X-Fruit values and an X-Other neighbor.
Both engines continue without intervention. Later TX and phase-1/phase-5 logdata
match in 48 transactions: 192 TX fields and 96 later logdata fields, compared
byte-for-byte by `compare.py`. Native transaction IDs are not compared; no
identity or value bytes are normalized. The permanent Rust regression also
checks exact ordered message IDs and labels. Starter diagnostic wording is not
asserted equal. Captures, bodies, persistent state, response phases, official
suites, random sampling and exhaustive grammar are outside this evidence.

`rust-before.out` records the same permanent regression failing on the assigned
base: TX name is `REQUEST_HEADERS:X-Fruit` rather than
`MATCHED_VARS:REQUEST_HEADERS:X-Fruit`. `rust-after.out` records both permanent
tests passing after the fix. The second test preserves the existing typed
transaction regex error path. An initial assertion expecting load rejection was
corrected because this engine currently compiles that selector at evaluation;
this change does not claim to fix invalid-selector loading compatibility.

## Safety and dependencies

No dependencies, contracts, FFI declarations or unsafe blocks change. Changed
names can indirectly reach the existing CXX ordering bridge through
`evaluate::{plural_metadata_match,native_ordered_matches,native_order_indices}`
and `variables::collection_indices`. Affected §6.4 object:
`header_bridge::ffi::header_indices` (native `header_indices`, borrowed slices,
owned initialized index vector, synchronous lifetime, exception containment).
`header_bridge::decode_order` validates returned indices. Inputs now include
plural-qualified byte names. Driver was alerted for dedicated independent
Safety review and two independent reviewers; ordinary regression results are
not a substitute. Downstream rules can also consume the new identity via MATCHED_VAR_NAME or a
stored TX value: affected safe wrappers with internal unsafe are
`detector::detect_sqli` and `detector::detect_xss` (unchanged libinjection
bindings). Include both in independent Safety scope. PCRE2 downstream subjects
can change too, but the project wrapper uses the third-party safe pcre2 API.
No `unsafe impl` is present. The immediate plural predicate/selector still
receives the original bytes; downstream input-domain changes are intentional.

Independent reverification and final gap closure remain pending.
