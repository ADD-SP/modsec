# Concurrent audit storage: bounded author evidence

Task T-2671; baseline `dd33f44312c7eb75878142b81898e922a3695c55`;
initial implementation `d3e6dffaa4be574e8b9d6c60cd48bb95fe4361eb`.
Independent confirmation remains pending. This is partial capability, not closure
of AUDIT-CONCURRENT-TYPE-001.

## Fresh ordinary comparison

Only synthetic `GET /garden` transactions with independent `apple` and `pear` IDs,
public documentation addresses/ports, and A/Z audit sections were used. Both sides
load once and process both independent transactions through logging. Native uses
its public C++ RulesSet/Transaction API; Rust uses the public Engine/Request,
serialize_audit_serial and dispatch_audit_record APIs. No production reference
linkage was introduced. Both executables create fresh private scratch trees, accept
no external file arguments and remove only their own tree after closing users.
No preexisting logs, external traffic, incident material or command hooks are used.

Native provenance: `provenance.txt` records the Appendix A tarball SHA-256,
pkg-config 3.0.17 and byte equality of the relevant writer source against that
archive; `native.txt` records runtime `ModSecurity v3.0.17 (Linux)`. No source
instrumentation or reference modifications were made. The C++ program is compiled
with `-std=c++17` and pkg-config's installed modsecurity flags.

Reproduce from this repository:

```sh
sha256sum /opt/modsecurity-v3.0.17.tar.gz
pkg-config --modversion modsecurity
tar -xOf /opt/modsecurity-v3.0.17.tar.gz modsecurity-v3.0.17/src/audit_log/writer/parallel.cc | cmp - /opt/modsecurity-3.0.17/src/audit_log/writer/parallel.cc
c++ -std=c++17 verification/concurrent-audit-storage/reference.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/t2671-native-garden
/tmp/t2671-native-garden > verification/concurrent-audit-storage/native.txt
cargo run -p modsec --example concurrent_audit_garden --locked > verification/concurrent-audit-storage/rust.txt
python3 verification/concurrent-audit-storage/compare.py
```

Raw input is embedded in the two checked-in programs; raw observations are in
`native.txt` and `rust.txt`, with comparison output in `comparison.txt`. The checker
compares A/Z section order and bytes after normalizing generated boundaries and
clock labels, preserving independent IDs and all endpoint fields. It separately
checks each actual file's associated index path, byte length and MD5. File iteration
order and generated timestamps/boundaries are not compared. Native phase calls
return 1 (success); Rust successful calls return Ok and successful dispatch is
checked. Both accept the common rules. Native filesystem directives are represented
by explicit host store creation on Rust; they are not claimed as accepted Rust
syntax. Neither sample produces rule matches, captures or intervention.

Observed native behavior: two distinct files in date/minute/second-ID hierarchy,
with index records linking their paths, sizes and MD5. Rust baseline already
accepted Concurrent and dispatched bytes to custom sinks, but had no concrete
storage adapter and explicitly left all filesystem/index work to the host (see
baseline gap and destination tests). Thus the missing storage capability was not
stale; merely accepting the enum could not create or index these files. The new
adapter supplies this capability without changing rule evaluation or prior sinks.
The minimized distinction is two ordinary independent IDs sharing a storage root.

## Bounded differences retained

Native indexes full HTTP metadata with absolute filenames; the new host adapter
indexes only ID, relative path, byte length and MD5 as TSV. Host timestamps are
explicit, no time source is inferred. Existing native duplicate-file append,
permission directives, secondary indexes, storage-directory rule configuration,
restart and cross-process behavior remain out of scope. Errors and cleanup are
explicitly host-owned, not claimed identical to native. The adapter's eight-thread
regression checks bounded synchronous sharing, not native concurrency performance
or crash behavior. Existing serialization restrictions are unchanged.

Permanent regressions are grouped in `audit_harness/concurrent.rs`; the controlled
index failure is in `concurrent_audit::tests`. The executable example is also a
permanent public-API reproducer. Existing audit destination, finalization, parts
and serial text regressions are retained unchanged.

## Unsafe / dependency inventory

No dependencies, Cargo.lock, unsafe code, FFI wrappers, build scripts or unsafe
contracts are changed. New production objects are safe Rust
`concurrent_audit::{ConcurrentAuditStore, ConcurrentAuditSink, ConcurrentAuditError}`;
only standard-library filesystem and per-store Mutex operations and the already
locked pure-Rust MD5 dependency are used. Existing transaction dispatch/serialization
implementations are not modified. No project-defined unsafe function or unsafe impl
is directly or indirectly affected by this adapter. This is an impact inventory,
not an independent safety clearance.
