# Multipart text-field headers

After `Transaction::process_request_body`, `Transaction::request_body_arguments()` exposes parsed ordinary multipart text fields. Each `OwnedArgument::part_headers()` returns that field's raw part-header bytes as an optional borrowed, read-only slice. The slice preserves original bytes and header order, including repeated header lines; it is `None` for argument sources without multipart part headers. The transaction owns neither the input bytes nor a copied header representation, and the view remains tied to the request lifetime. File uploads are outside this interface.

This is only the host-side parsed-header surface. The `MULTIPART_PART_HEADERS` keyed selector/count behavior is not implemented here; compiler/evaluator integration remains a separate follow-up.

`OwnedArgument` is a public struct. Adding its public `part_headers` field is source-incompatible for downstream struct-literal construction; consumers constructing it directly must initialize the new field. Prefer the accessor for reading it. This additive change does not preserve source compatibility for those struct literals.
