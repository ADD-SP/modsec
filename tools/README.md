# Official suite batch adapter

`suite_adapter.py` creates immutable-input, per-case JSONL evidence inventories
for the pinned ModSecurity v3.0.17 source tests and OWASP CRS v4.31.0 regression
fixtures. It never contacts a network service. CRS YAML is parsed with PyYAML
when installed; each YAML `tests[]` entry is a separate case and its complete
expected stanza is retained. Install PyYAML only in the tooling environment.

```sh
python3 tools/suite_adapter.py crs /opt/owasp-crs-4.31.0 --output crs.jsonl
python3 tools/suite_adapter.py modsecurity /opt/modsecurity-3.0.17 --output modsec.jsonl
```

Without `--runner`, every actual result is explicitly `unsupported`, and every
assertion is `not_run`; this is inventory, not a pass. An adapter runner can be
provided as a command accepting one JSON record on stdin and returning one JSON
object on stdout for each case. Nonzero exits and malformed output are retained
as runner errors. Records preserve upstream expected data, source path and
SHA-256; compatibility remains undetermined until a harness compares normalized
observations from both reference and Rust runners.

Limitations: ModSecurity's native C++ unit and regression tests are compiled
test programs rather than one-file/one-case fixtures. This initial adapter
inventories textual test-case inputs but cannot enumerate compiled test names
or their expectations; those cases must remain explicitly unsupported pending
a native test-list adapter. CRS execution also requires a local HTTP integration
harness configured with synthetic loopback requests and loaded CRS rules; no
external target or traffic is used here. Do not interpret runner completion as
compatibility unless both implementations, assertion results, and normalized
evidence have been recorded.
