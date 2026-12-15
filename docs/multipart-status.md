# Multipart status

The multipart parser records whether the `boundary` parameter was quoted after a successful parse. Rules can read `MULTIPART_BOUNDARY_QUOTED` and the supported contribution to `MULTIPART_STRICT_ERROR` as `1` for quoted and `0` for unquoted boundaries. Rules can also read `MULTIPART_UNMATCHED_BOUNDARY`: `2` means a valid terminal boundary followed a parsed part, and `0` means the accepted empty multipart form contained only its terminal boundary. This reflects states the in-memory parser actually recognizes; it does not synthesize status `1`. Inputs that fail parsing remain typed request-body processing errors rather than becoming status flags.

These are actual parser observations; the strict-error aggregate is not a complete implementation of the v3.0.17 flag set. Other strict-error causes, malformed-input flags, and phase-one availability are not represented. In particular, a multipart parse failure is returned as a typed request-body processing error and is not silently converted into a strict-error flag.

The fact is transaction-local and only available after multipart body processing. Non-multipart requests do not synthesize a value. Multipart text-field extraction is in-memory and does not handle file uploads.
