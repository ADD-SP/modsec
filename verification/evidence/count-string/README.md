# Count-string native comparison evidence

`native-v3.0.17.tar.gz` is the retained local original ModSecurity v3.0.17 measurement for this change (SHA-256 `ac15e5de651429e1439f890c24c4d8cc77e7ad23580167263d668ba5fbf3edab`). It includes all 375 exact configuration/header fixture pairs, generator, native client, checker, raw output/stderr, environment and source/provenance notes.

Reproduce in the mission image with the installed `/usr/local` ModSecurity 3.0.17 and Python >=3.12:

```sh
mkdir -p /tmp/count-string-reference
tar -xzf verification/evidence/count-string/native-v3.0.17.tar.gz -C /tmp/count-string-reference
cd /tmp/count-string-reference/fruit-count-native
./run.sh
```

The archive's report records 375 completed cases, 239 retained rule-9001 positives and 136 negatives. Positive/negative discrimination uses actual retained target records, not status codes. It explicitly limits conclusions to the measured operators and count pathways; it is a participating designer's native measurement, not an independent Rust verification or a claim of full compatibility. See `REPORT.md` inside the archive for precise scope and omissions.
