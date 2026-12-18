# Effective FTW request mapping

`host_request.py` is a pure offline mapping helper for decoded FTW input. Its
defaults follow the pinned go-ftw 2.3.0 source at
`/opt/crs-reference/src/go-ftw-2.3.0/test/defaults.go`: method `GET`, URI `/`,
version `HTTP/1.1`, protocol `http`, destination `localhost`, port `80`, and
empty headers/body. Destination metadata is data only; this code performs no
name resolution or network operation.

Absent and YAML-null scalar fields for method, URI, version, protocol,
destination, and port use those same pinned defaults. The source schema makes
port nullable and pinned `Input.GetPort()` maps nil to 80; explicit port zero
is retained as zero. `present` still records a key whose input value was null,
distinguishing source presence from an absent field. Other malformed values
remain rejected, including non-integer or out-of-range non-null ports.

Non-null `ordered_headers` preserves pair order and duplicates, including an
explicit empty list. An absent or null value corresponds to Go's nil slice and
falls back to `headers`; pinned go-ftw 2.3.0 sorts legacy map keys before
creating ordered pairs. Raw source-key presence remains recorded separately.
Body `data` takes precedence
over `body`. `present` separately records explicitly supplied keys, so an
explicit empty value is not confused with an FTW default. Text is encoded as
UTF-8 bytes without rewriting it. Non-text and malformed fields are rejected
rather than normalized. `headers` remains the fixture-supplied list.
`wire_headers` separately contains pinned go-ftw BuildRequest generated headers
and `header_sources` attributes each entry to fixture input or producer code.
With autocomplete enabled (the pinned default), this models `Content-Type` for
non-empty data when absent, followed by `Connection: close` and applicable
`Content-Length`; explicit headers are preserved case-insensitively.
`autocomplete_headers: false` and `stop_magic: true` disable generation. This
is source reconstruction, not captured wire or nginx/ModSecurity observation;
form encoding and multipart rewrites are not represented. Run
`python3 -m unittest discover -s verification/crs_offline -p test_host_request.py`
for mapper KATs; not an original-stage replay or CRS compatibility result.
