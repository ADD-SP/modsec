# MULTIPART-FILENAME-PARAMETER-OWS-001

- Category: semantic difference (open; Rust implementation now handles ordinary quoted OWS)
- Discovered at: `fdfc43c8263ebc4b58d2312cc1139f7cd8837592`
- Scope: ordinary quoted `filename` parameter classification and file metadata when optional SP/HTAB follows `=`. Payload and multipart framing are unchanged.
- Independent-origin reproduction: locally installed pristine ModSecurity `3.0.17` (`pkg-config --modversion modsecurity`; `/usr/local/include` and linked `/usr/local/lib`), queried via C++ public `RulesSet`/`Transaction` API. Probe source `/tmp/probe.cpp`, command `c++ -std=c++17 /tmp/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe && /tmp/probe`. Rules: `SecRuleEngine On` and `SecRule FILES:upload "@rx .*" "id:999,phase:2,deny,status:403"`. Each transaction used byte-identical framing with boundary `b`, name `upload`, payload `payload` (7 bytes), and only the parameter value varied:

  | Parameter bytes (appended after `; `) | Native phase-2 intervention |
  |---|---|
  | `filename="leaf.txt"` | status 403 |
  | `filename= "leaf.txt"` (one actual SP, 0x20) | status 403 |
  | `filename=\t"leaf.txt"` (one actual HTAB, 0x09; C++ `\\t` escape) | status 403 |
  | `filename=leaf.txt` | status 403 |
  | `filename="` | none |
  | `filename*=utf-8''star.txt; filename="ordinary.txt"` | status 403 |

  Exact shared body template: `--b\r\nContent-Disposition: form-data; name="upload"; <parameter>\r\n\r\npayload\r\n--b--\r\n`. The Rust permanent API tests are in `crates/modsec/tests/request_body_contracts/multipart_filenames.rs`, including no OWS, SP, HTAB, unquoted, malformed, and coexistence. Rust intentionally retains its existing unquoted behavior (not a FILES match); this is a confirmed remaining native parity gap, not claimed fixed here. Native results above establish classification/matching, not exact filename-value precedence for `filename*`.
- Implementation: classify parts from parsed `filename`/`filename*` parameters rather than searching raw header bytes for literal `filename=`. This preserves borrowing and does not change payload or boundary handling.
- Provenance/review scope: this branch's prior base `ac3910d95732fb0e67d871bb60f07e4113f6f46e` does not contain `verification/gaps/T-3157-occurrence-index.jsonl` or `verification/gaps/T-3157-original-replay.md` (`git cat-file -e ac3910d9:<path>` fails for both). Neither path is deleted in the PR diff from that base; review's 9cb2afa base SHA is not an ancestor of assigned revision. No unrelated verification evidence was removed by this task.
- §6.4: no unsafe code added or modified.
- Reproduction source is archived at `verification/gaps/MULTIPART-FILENAME-PARAMETER-OWS-001/native_probe.cpp`. It passes the C++ literal `"filename=\\t..."`, which constructs an actual HTAB byte. The native coexistence result above confirms a `FILES:upload` match; the Rust coexistence API control intentionally continues without that match, recording the remaining precedence difference.
