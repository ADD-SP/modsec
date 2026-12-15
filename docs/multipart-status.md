# Multipart status

The multipart parser records whether the `boundary` parameter was quoted after a successful parse. Rules can read `MULTIPART_BOUNDARY_QUOTED` and the supported contribution to `MULTIPART_STRICT_ERROR` as `1` for quoted and `0` for unquoted boundaries. This is an actual parser observation; the strict-error aggregate is not a complete implementation of the v3.0.17 flag set. After successful body parsing the fact is retained for later transaction phases; it is not available before that parse. Other strict-error causes and malformed-input flags are not represented. In particular, a multipart parse failure is returned as a typed request-body processing error and is not silently converted into a strict-error flag.

The fact is transaction-local and only available after multipart body processing. Non-multipart requests do not synthesize a value. Multipart text-field extraction is in-memory and does not handle file uploads.

For parsed in-memory multipart file parts, `FILES_SIZES` is available as a
collection keyed by each part's field label, with the part content's byte
length as its value. Repeated labels preserve separate values; an empty part
has size `0`. This support does not read or write files and does not derive
labels from host-supplied upload metadata. Regex selectors and filesystem
upload processing are outside this implementation scope.
