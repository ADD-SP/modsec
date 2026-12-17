# T-2215 participating-author comparison: resolved checkpoint

This is participating Designer/author evidence, **not independent verification**.
Measured Rust endpoint: `da15d08bfdfc9db313d6ecad5ef1ab7a68bea5b1`.
Original BEFORE endpoint: `94ad2be147ed42222551de1524822379c449952c`
(the task workspace.base, not moving main). Original native records remain frozen.

## Measurements and findings

1. Executed the original preserved 12 configurations / 36 transactions on Rust
   AFTER in a fresh detached disposable local source clone. Compared with the
   original measured unmodified v3.0.17 native BEFORE records. All shared-file
   checksums pass. Result: **10/12 configurations, 30/36 transactions match**
   (original Rust BEFORE: 2/12 configurations, 6/36 transactions matched).
   Original raw files, normalized records and summaries remain under `before/`;
   new results are under `after-da15/`. Public reconstruction provenance and
   boundaries are explained in `REPORT.md` and `PUBLIC-7798466954.md`.
2. Added five fixed ordinary fruit pass/log configurations specifically requested
   for coexistence: unbound write, unbound no write, explicit empty `initcol` key
   with/without write, and named selection write. Used identical physical rule
   and transaction files for both public clients. Recompiled and ran native
   source against installed unmodified v3.0.17 and Rust source against the exact
   checkpoint, from another fresh disposable local source clone.
   Result: **4/5 configurations, 12/15 transactions match fully**.

### New observed difference (unbound write)

For writer `GET /write`, then reader/fresh `GET /read`, with `setvar:RESOURCE.label=pear`
only in the writer and no `setrsc`/`initcol`:

| Public observation | Native | Rust |
|---|---|---|
| Phase 1 message (883004) | `fruit=pear` | `fruit=` |
| Its logdata | `pear` | `pear` |
| Phases 2/3/5 message | `phaseN=pear` | `phaseN=` |
| Their logdata | `pear` | `pear` |
| Direct RESOURCE:label predicate 883010 | emitted | absent |

The same difference occurs in all three transactions. The message/logdata
asymmetry is within the requested message compatibility scope. Predicate behavior
is separately observable but outside the assigned direct-predicate scope.
All load results and all six phase returns agree (accept/continue), so checking
only phase success would miss this difference. Raw ordered observations reside
in `coexistence/after-da15/{native,rust}.raw`.

### Matching controls

- Unbound no-write: empty message expansion and logdata at phases 1/2/3/5.
- Explicit empty `initcol:resource=%{REQUEST_HEADERS:X-Empty}` selection, write:
  both produce `pear` for all three transactions, including later phases.
- Explicit empty selection without write: both remain empty for all transactions.
- Named `setrsc:plum` selection and write: both retain `pear` for the reader/fresh
  transactions and later phases.
- No negative quince predicate emits on either engine.

The original two separate boundaries remain unchanged: empty-operand predicate
882013 is absent on Rust; explicit empty `setrsc` key reports
`InvalidCollectionKey` then `PreviousExecutionFailed` on Rust. See original report.

## Commands and check accounting

From the extracted evidence directory:

```sh
bash reproduce.sh /workspace da15d08bfdfc9db313d6ecad5ef1ab7a68bea5b1 after-da15
bash coexistence/reproduce.sh /workspace da15d08bfdfc9db313d6ecad5ef1ab7a68bea5b1 after-da15
```

The original script compares with frozen `before/native.raw`; the coexistence
script rebuilds and executes both source clients, compares its own paired raw
records and emits JSON. Neither script changes the product repository. Both use
fresh detached source clones, add only a disposable client example, and run
`RUSTFLAGS='-D warnings' cargo run --locked -p modsec --example t2215_paired`.
The two Rust builds/client executions passed; the C++ client build/execution
passed. No product suites, Clippy, formatting, safety or performance checks were
run or claimed. Product /workspace remains untouched and clean.

Original adapter sanity assertions passed. Coexistence adapter/native
observed-value assertions passed. Equality is reported separately, **not asserted
as a passing result**. An initial exploratory comparison assertion `n == r`
correctly failed on the difference above; an initially assumed per-transaction
native unbound value reset was removed in favor of the measured native persistent
readback. No engine rerun was needed for this adapter-only correction. The initial
assertion failure is not a build/client failure and is not a compatibility pass.

Normalization: raw phase returns 1 and Ok(Continue) map to continue; hex message
and logdata bytes decode to these ASCII strings. Preserve phase, order, rule ID
and transaction name. C++ connection and URI preprocessing returns remain in raw
records (both 1); Rust combines preprocessing through its Request API. API-only
format differences are not compared as engine failures. No timestamps/random
identifiers are collected.

## Environment and limitations

Allowlisted versions/settings are in each `versions.txt`; native runtime reports
ModSecurity v3.0.17 (Linux), compiled via pkg-config `modsecurity` (`/usr/local`).
Official archive checksum matches the mission's pinned SHA-256. No official source
modifications or instrumentation, interventions, network traffic or corpus work.

The previous physical temporary directory did not survive a workspace reset;
original files were restored byte-for-byte from immutable source-only artifact
`4db378f1-1f0a-4c7b-ae0c-58971df05358`. Therefore inode continuity with prior turns
cannot be claimed. This turn preserves restored physical files under
`/tmp/t2215-restored` and uses those very same physical files on both engines.
No original native rerun was done merely for packaging. New coexistence inputs
have no historical BEFORE claim; their paired measurement is native versus
exact Rust AFTER. These finite controls do not prove broader compatibility.
