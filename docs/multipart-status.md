# Multipart status

After successful multipart parsing, `MULTIPART_STRICT_ERROR` is `1` for a quoted boundary parameter or when any multipart framing line used bare LF, otherwise `0`. `MULTIPART_BOUNDARY_QUOTED`, `MULTIPART_LF_LINE`, and `MULTIPART_CRLF_LF_LINES` expose these individual observations to rules. The LF contribution is based on parsed framing, and facts are transaction-local and available after request-body processing. This is a partial strict-error aggregate: other native contributions (including whitespace boundary syntax, data before/after framing, folded/duplicate headers and malformed-part diagnostics) are not yet represented. A multipart parse failure remains a typed request-body processing error rather than being silently converted into a strict-error flag.

The fact is transaction-local and only available after multipart body processing. Non-multipart requests do not synthesize a value. Multipart text-field extraction is in-memory and does not handle file uploads.

For parsed in-memory multipart file parts, `FILES_SIZES` is available as a
collection keyed by each part's field label, with the part content's byte
length as its value. Repeated labels preserve separate values; an empty part
has size `0`. This support does not read or write files and does not derive
labels from host-supplied upload metadata. Regex selectors and filesystem
upload processing are outside this implementation scope.
