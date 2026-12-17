# T-2215 corrected ordinary message readback: author evidence

Participating Designer agent-5239; **not independent verification**.
Measured exact Rust checkpoint `b5d1a5c38b146b2024897e1c7ad3aa2c889e6285`
in two fresh detached disposable local source clones. Original actual task-fork
BEFORE remains `94ad2be147ed42222551de1524822379c449952c`.

## Findings

- Original 12 configurations / 36 transactions: AFTER **10/12, 30/36 fully
  match** native, versus original BEFORE **2/12, 6/36**. Freshly rebuilt native
  client raw output is byte-identical to frozen original native BEFORE records.
- Requested coexistence set: **4/5 configurations, 12/15 transactions fully
  match**. The only remaining difference is the already excluded unbound direct
  RESOURCE:label predicate 883010: native emits `pear-positive`, Rust does not.
- **The reported message/logdata mismatch is fixed.** For unbound write,
  both engines now emit `fruit=pear`, `phase2=pear`, `phase3=pear`, `phase5=pear`,
  with logdata `pear` on writer, reader and fresh transactions. No-write remains
  empty; explicit empty-key selection write/read and no-write, and named selection
  controls agree. Excluding only direct predicate 883010 yields **5/5
  configurations, 15/15 transactions equal**, with explicit value assertions.
- Both accept all coexistence rule files and return continue through all six
  stages. Original two boundary differences remain: empty-operand predicate
  882013 missing on Rust, and explicit empty setrsc key produces
  InvalidCollectionKey then PreviousExecutionFailed on Rust. No new difference
  was observed in these finite controls; broader compatibility is not proven.

## Reproduction and evidence

From extracted evidence root (repository must contain exact checkpoint):

```sh
bash reproduce.sh /workspace b5d1a5c38b146b2024897e1c7ad3aa2c889e6285 after-b5d1 native
bash coexistence/reproduce.sh /workspace b5d1a5c38b146b2024897e1c7ad3aa2c889e6285 after-b5d1
python3 coexistence/message_scope.py
cmp before/native.raw after-b5d1/native.raw
```

Original comparison script intentionally uses frozen BEFORE native records;
byte equality above also confirms the newly measured native endpoint agrees.
All commands passed. Two Rust locked dev builds/client executions with
RUSTFLAGS=-D warnings passed; two C++ public-client builds and executions passed.
Adapter/native sanity assertions passed. Full equality is reported separately,
not asserted to pass. New message-scope equality and explicit pear assertions
passed. No product tests, Clippy, formatting, performance or safety checks were
run or claimed. No product changes or commits; primary checkout remains clean.

Raw ordered records, normalized records, endpoint and checksum verifications,
build logs and narrowly allowlisted versions/settings are under after-b5d1/ and
coexistence/after-b5d1/. Clients use Rust tx.messages(), native public
m_rulesMessages and correctly ordered processURI(uri, method, version), compiled
against installed pkg-config modsecurity v3.0.17. Native reference is unmodified;
no instrumentation, interventions, external traffic or corpus execution.
Normalization retains phase, order, rule IDs and message/logdata bytes; phase
return 1 and Ok(Continue) map to continue. Original reports contain full adapter
scope and reconstruction provenance (not exact original unavailable fixture).

Previous physical files were absent after workspace recreation. Restored all
inputs and source bytes from immutable artifact
`d425f578-f3a0-48b8-b610-a27217811bba`, checksum
`38bc41794f3039eb772748d25db45e3347e7c3b5f6b3bbe559614ca54e76430c`.
No inode-continuity claim. Both freshly compiled clients read the same restored
physical files under /tmp/t2215-restored, preserved unchanged here. All fixed
input/source checksum checks passed. New message-scope script is separate; no
original client or rule was changed. Source-only archive includes historic
BEFORE/AFTER evidence and this new paired run; no executable or full environment.
