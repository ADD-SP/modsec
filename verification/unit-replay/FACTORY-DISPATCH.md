# Factory dispatch repair (T2769)

## Design and scope

The verification stream command `factory-transform-<name>\t<input-hex>`
removes its complete literal prefix using `strip_prefix`, then passes the
unchanged name to the existing verification-only factory model. It does not
normalize case, rewrite aliases, change factory mappings or rule admission.
The previous numeric offset (17 rather than 18) retained a leading `-`; every
name therefore fell through to the generic identity binding. This is a tool
fault, not an engine semantic difference.

Permanent end-to-end tests execute the actual Rust stream client with ordinary
ASCII. Nonidentity lowercase, uppercase, trim, hexEncode and length controls
prevent an identity implementation from passing. Identity, empty input/name,
case-sensitive names, factory-prefix names, malformed hex/field counts, tagged
output and the unaffected direct component route are covered separately.

## Reproduction and evidence

Baseline: `58df8578be9d04e5203055ee8bf0db462bc88a54`.
`evidence/T2769/inputs.tsv` and `before.stdout` preserve the five original
ASCII requests and raw Rust output. Reproduce on that baseline:

```sh
cargo run --locked --offline -q -p modsec-unit-replay < verification/unit-replay/evidence/T2769/inputs.tsv
```

(The input files were added by this task; restore those exact public bytes
when checking out the baseline.) Four nonidentity controls incorrectly return
their input; the fifth is a deliberate identity control. After the fix:

```sh
cargo test --locked --offline -p modsec-unit-replay
python3 verification/unit-replay/reproduce_factory_dispatch.py /tmp/factory-dispatch
```

The second command runs twelve synthetic controls against both real clients,
checks each producer independently against known answers, and saves exact
requests, raw stdout/stderr/status, argv, source/lockfile hashes, revision and
allowlisted build settings. Its native client is the checked-in
`verification/unit-inventory/reference_runner.cpp`: it calls unmodified
v3.0.17 `Transformation::instantiate("t:" + name)` and `transform` with a real
transaction. No official data or expectations are changed. No traffic,
instrumentation or hooks are used. This is a dispatch/output-byte control,
not complete rule or transaction compatibility verification.

## Historical evidence disposition

The faulty command was introduced in
`82c20f99b55730f0b5eba0238e83aacaf9164ffe`. Any observation made through
`factory-transform-*` from that commit until this repair is invalid as proof
that the requested named transform ran, even where identity happened to be
correct. The original failed exploratory KAT is retained as a tool-fault
reproducer, not counted as compatibility evidence. This task reruns only the
factory dispatch controls.

Tracked-source audit (`git grep 'factory-transform-'`, and history of the
command and result file) found no checked-in producer invoking that route.
`replay_transformations.py` emits `transform-*`, not `factory-transform-*`.
`results/transformations.jsonl` has no authenticated raw factory-command
receipts and must not be promoted to factory execution evidence; its old
assertions are not rerun or rewritten by this task. The source-derived
`FACTORY-BINDING.md` inventory is not execution evidence either.

T2759 PR #1320, head `bd7f3d3cb4a702867d26c0222c97e5914329929e`, explicitly
uses the direct `transform-*` route. Its six synthetic controls and 17
executed original cases are unaffected by this prefix bug; its 364 held cases
remain held. Its artifacts are `84973a49-83a8-4031-9a28-bbebede2837d` and
`718ad260-879a-49d8-9424-5c9c926fed02`. T2761 PR #1322 owns operator routing;
this repair leaves that branch unchanged. Neither task's unexecuted cases
are counted as passed here. Unlocated or private historical executions cannot
be audited from this checkout and remain held pending authenticated receipts.

## Safety and limitations

Only safe string dispatch, a verification client and tests change. No engine,
public API, dependencies, lockfile, FFI implementation, unsafe block/function,
unsafe impl, resource contract or concurrency invariant changes, directly or
indirectly. Existing transform implementations and native reference calls are
unchanged. No new §6.4 object is identified. No full official/CRS replay or
random campaign is run; these remain held. §2.2 is not met. The gap remains
open pending independent verification on the integrated fixed revision.
