# Ordinary size lifecycle comparison (T-2692)

Baseline: `fe6c832352647d388fe378bfca5f8def82a48df1` (also verified T-2695
checkout). Reference: pristine Appendix A v3.0.17 installed in `/usr/local`;
archive SHA-256, pkg-config version and runtime library location are recorded
in `provenance.txt`. Runtime identifies itself in each raw native case. No
instrumentation, traffic, actual uploads, saved upload contents or external
inputs. Bodies are inert text supplied to the public transaction API in memory.

Reproduce from repository root:

```sh
python3 verification/files-size-lifecycle/generate.py
g++ -std=c++17 verification/files-host-metadata/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/files-size-native
cargo build --locked -p modsec --example files_metadata_probe
# For every *.body, lexical order, access On then Off:
/tmp/files-size-native verification/files-size-lifecycle/On.rules \
  verification/files-size-lifecycle/duplicate.body 'multipart/form-data; boundary=garden'
target/debug/examples/files_metadata_probe verification/files-size-lifecycle/On.rules \
  verification/files-size-lifecycle/duplicate.body 'multipart/form-data; boundary=garden'
# Repeat for Off.rules and each body, retaining CASE <access> <basename> headings.
python3 verification/files-size-lifecycle/compare.py
cargo test --locked -p modsec --test request_body_contracts multipart_file_sizes
```

`native.txt`, `before.txt`, `before-count.txt`, `after.txt` retain original public
outputs. Baseline uses `*-baseline.rules` (only unsupported combined count rules
removed); full admission failure is separately preserved. `compare.py` compares
all 438 case/transaction/rule/logdata rows and identifies exactly three existing
physical-name differences, not a full parity claim. Stage returns are all native
1 and Rust Ok(Continue); no disruptive actions are used. Each rule set is reused
for a populated POST followed by an independent absent GET. Tests additionally
check idempotent calls, errors, all count IDs and numeric values.

The fixed scope is empty combined-size scalar versus actual zero-byte file,
phase-1 absence, On/Off size finalization/retention, ordinary keyed newest-size
macro lookup, count admission, and non-file empty-filename exclusion. Later TX
reads are separately observed in `followup.rules` and paired followup outputs.

`target-order.rules` and paired outputs disclose an additional all-value target
context/capture/order issue, including the downstream TX read. Baseline raw
output comes from the verified T-2695 checkout with only unsupported count rules
removed (`target-order-baseline.rules`). It predates and is unaffected by this
fix. See FILES-SIZES-TARGET-CONTEXT-001; it remains open. Other records:
FILES-SIZE-LIFECYCLE-001 and FILES-SIZE-COUNT-001 remain pending independent
confirmation. No full multipart grammar, filename-star, disk-backed behavior,
CRS execution or complete compatibility claim.

Safety inventory: no new dependencies, unsafe blocks/functions/impls, FFI
contracts or indirectly affected unsafe objects. Changes only manipulate safe
borrowed metadata, sizes, scalar values, macro selection and count admission.
Existing adjacent FILES/name regressions are retained unchanged.
