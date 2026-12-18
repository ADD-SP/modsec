# MULTIPART-FILENAME-PARAMETER-OWS-001

- Category: semantic difference (open pending independent recheck)
- Discovered at: `fdfc43c8263ebc4b58d2312cc1139f7cd8837592`
- Scope: ordinary quoted `filename` parameter classification and borrowed file metadata when optional SP/HTAB appears after `=` or around the parameter key/delimiter. Payload bytes and multipart framing are unchanged.
- Paired reproduction: minimal byte-accurate body uses `--b\r\nContent-Disposition: form-data; name="upload"; filename= <SP-or-HTAB>"leaf.txt"\r\n\r\npayload\r\n--b--\r\n`; controls are no whitespace, SP, HTAB, and whitespace around `filename`/`=`. Record native results from pristine v3.0.17 before claiming the precise compatibility delta; the Rust API regression is `multipart::tests::quoted_filename_parameter_spacing_is_parsed_as_file_metadata`.
- Implementation: classify parts through parsed `filename`/`filename*` parameters instead of searching raw header bytes for the literal `filename=` substring. This preserves borrowing and does not change payload or boundary handling.
- Remaining validation: independent native paired run and controls for malformed and unquoted filename values are still required. No compatibility closure claimed.
- §6.4: no unsafe code added or modified.
