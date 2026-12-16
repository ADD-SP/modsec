# T-1610 characterization evidence (v3.0.17)

This is the supplied independent public-API evidence set from artifact `f1b514f8-7458-4b05-bc95-b36a2bdca978` (archive SHA-256 `135c5a5466b0bee57ad17defb65457de6498ed79c18b0716ca8cc2a74652e84f`). The source rules, executable probe (`native.cpp`), runner (`run.sh`), environment/version record, and byte-exact LF/CRLF Include fixtures are retained. Raw stdout/stderr and native build/check outputs are under `raw/`.

The original probe exercised ordinary bare `SecWebAppId Plum`; LF produced label bytes `Plum` and ordered events 82930,82931, while CRLF produced `Plum\r` and event 82930. Each file and memory load was fresh, as were labeled Include loads. `check.py` validates these public outcomes. No further native execution was performed for this PR.

Reproduce on the recorded Appendix-A image with the v3.0.17 installation unchanged: extract/copy this directory to `/tmp/plum1610`, then run `bash /tmp/plum1610/run.sh` and `cd /tmp/plum1610 && python3 check.py`. `run.sh` compiles the preserved C++17 public-API client and runs only the archived successful cases. See `environment.txt`, `REPORT.md`, `raw/build.*`, `raw/check.*`, and `raw/status.txt` for tool/library versions and results. Fixture hashes and exact bytes: `fixture-bytes.txt`.
