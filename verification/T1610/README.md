# T-1610 characterization evidence (v3.0.17)

This is the supplied independent public-API evidence set from artifact `f1b514f8-7458-4b05-bc95-b36a2bdca978` (archive SHA-256 `135c5a5466b0bee57ad17defb65457de6498ed79c18b0716ca8cc2a74652e84f`). The source rules and byte-exact LF/CRLF Include fixtures are retained verbatim. Raw stdout/stderr and native build/check outputs are retained under `raw/`.

The original probe exercised ordinary bare `SecWebAppId Plum`; LF produced label bytes `Plum` and ordered events 82930,82931, while CRLF produced `Plum\r` and event 82930. Each file and memory load was fresh, as were labeled Include loads. The supplied `check.py` validates these public outcomes. Original native executable source is preserved in the source archive, not rewritten here.

Native setup and exact versions/commands must be taken from raw `status.txt`, `build.*`, and `check.*`; no additional native execution is required. Fixture hashes and bytes: `fixture-bytes.txt`.
