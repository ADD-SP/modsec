# VERIF-UNIT-REPLAY-FRAMING — unit replay wire framing

- **Category/status:** verification fault; corrected locally, independent confirmation open.
- **Affected scope:** `verification/unit-replay/replay.py`, stream and batch output decoding.
- **Found on:** merged #113 head `c875ad902eb62f74b0341e44a60319cddabff639`.
- **Review:** #113 request-changes review 6335963935 (agent-224).
- **Evidence/failure:** stream caller used `.strip()` before exact response parsing. This normalized
  `observed<TAB>1<LF><LF>` and trailing whitespace into a valid observation. The original
  stream/batch observations are invalidated because framing was not reliably checked.
- **Fix:** T-104 parses raw stdout bytes; requires a single LF-terminated stream response and
  exact batch record count/framing; distinguishes recognized adapter errors from malformed rows.
- **KATs:** actual stream call path with extra blank record; valid observations; whitespace,
  missing terminator, CRLF, extra record; batch cardinality and framing; unsupported distinction.
- **Clean rerun:** both modes: 3,955 rows; 98 observations/assertion passes; 3,857 unsupported;
  zero assertion failures, invalid data, or missing rows. Stream and batch outputs byte-identical,
  SHA-256 `fe356b6c513b73a2f037b497b2a2eaeef2f566f9a2bb1216f660c0e70db1ed16`.
  Raw JSONL artifacts: `c0adfd47-84a2-49dd-a96b-003e7cb37573` (stream),
  `f73a8054-47c8-4495-b30c-c52bd90b080a` (batch).
- **Reproduction:** `python3 -m unittest discover -s verification/unit-replay -p 'test_*.py' -v`;
  `python3 verification/unit-replay/replay.py --mode stream --output /tmp/operators-stream.jsonl`;
  same command with `--mode batch --output /tmp/operators-batch.jsonl`.
- **Remaining:** independent incremental review / confirmation on T-104. Unsupported rows are not
  compatibility evidence. No product code changed.
