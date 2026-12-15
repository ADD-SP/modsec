# Multipart text-field headers

After `Transaction::process_request_body`, `Transaction::request_body_arguments()` exposes parsed ordinary multipart text fields. Use `Transaction::request_body_argument_part_headers(index)` to read the raw part-header bytes for the argument at that index as an optional borrowed, read-only slice. The slice preserves original bytes and header order, including repeated header lines; it is `None` for argument sources without multipart part headers or for an invalid index. The transaction owns neither the input bytes nor a copied header representation, and the view remains tied to the request lifetime. File uploads are outside this interface.

Parsed part-header slices are also retained for later request phases. Rules may select `MULTIPART_PART_HEADERS` (including keyed selectors and counts) after phase 2; this rule-facing projection is separate from the host accessor above. Reattached data is the already-parsed transaction view; the body is not parsed again. Ordinary multipart text-field names are likewise directly selectable through keyed `MULTIPART_NAME` rules in later phases; this does not extend to file parts.

`OwnedArgument` retains its original public fields (`name` and `value`), so existing struct-literal construction remains source-compatible. Header facts are held separately by each transaction and exposed by argument index.
