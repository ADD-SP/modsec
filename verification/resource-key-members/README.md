# T2884 ordinary RESOURCE key probes

Run from the repository root, using only local public APIs:

```sh
CARGO_NET_OFFLINE=true cargo build -p modsec-reference-regression-replay --locked --offline
CARGO_NET_OFFLINE=true python3 verification/modsecurity-regression/paired.py \
 /opt/modsecurity-3.0.17/test/test-cases/regression --benign-incomplete \
 --rust target/debug/modsec-reference-regression-replay --output /tmp/T2884-originals
# Exit 1 is expected: debug assertion differences and two residual State errors.
python3 -m unittest discover -s verification/resource-key-members -p 'test_*.py'
python3 verification/resource-key-members/reproduce.py \
 --rust target/debug/modsec-reference-regression-replay \
 --native /tmp/T2884-originals/native --output /tmp/T2884-members
```

The eight synthetic cases require a real 418 intervention on both sides after
switching back to the expected RESOURCE key. The literal-value case distinguishes
single-pass expansion from reparsing header bytes as macros. The probes are not
an all-channel compatibility assertion. Verdict KATs reject wrong status,
missing sides, load/phase errors, incomplete execution, holds and process faults.
Original fixtures and expectations are never rewritten. The existing confined
runner supplies identical UTC bytes and denies sockets; no hooks are executed.
