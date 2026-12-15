# Native v3.0.17 UNIQUE_ID evidence

This directory contains the ordinary text source and captures behind `UNIQUE-ID-OMITTED-001.md`; it is not an artifact-only reference. The observations are limited to synthetic `/apple` and `/pear` transactions against the unmodified local ModSecurity 3.0.17 C++ API. No Rust code was run for this native observation. Audit is off, the server-log callback discards output, and no network or real log sink is used. Read `observations.txt` first for interpretation, event order, normalization rules, source provenance, and limitations.

## Reproduction

In the assigned `kon-modsec:swarm-v2` environment with the local reference, extract/copy `client.cpp`, `rules.conf`, `reproduce.sh`, `normalize.py`, and `check.py` into `/tmp/t917-native/`. Then run:

```sh
cd /tmp/t917-native
sh reproduce.sh
python3 check.py
```

The script compiles against `pkg-config modsecurity`, captures both initialized and no-`processConnection` control runs, and normalizes only the distinct generated IDs. `raw*.txt` are the preserved original captures; `normalized*.txt` and `mapping*.txt` show normalization and per-run original IDs. `checks.txt` records the historical assertion result; rerunning `check.py` verifies the fresh captures. `environment.txt` records versions and the offline environment; `source-check.txt` records the archive/source comparison.

## Observed comparison

With `processConnection` initialized, omitted constructor IDs became distinct native-generated IDs and were visible consistently through `m_id`, rule `UNIQUE_ID` at phases 1 and 2, saved TX data, and retained error-log message attribution. An explicitly empty label remained empty; supplied `apple` / `pear` labels remained exact. The no-connection control used the same rules/stages but omitted `processConnection`: rule `UNIQUE_ID` and saved TX values were empty in all three modes, even though constructor IDs and retained-log tails still distinguished modes. Do not treat that control as the initialized path. The Rust PR intentionally retains its default missing-ID error and offers a caller-provided effective-ID opt-in; this evidence establishes native observations only, not Rust parity or that the discrepancy is fixed.

See the gap record for test linkage and remaining limits. No dependency was added and no production libmodsecurity linkage is introduced by these evidence files.
