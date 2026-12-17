# FULL_REQUEST and FULL_REQUEST_LENGTH

The engine supports these scalar request variables in rule targets and macro expansion. They are populated when phase two publishes the request body; before that point both resolve as empty values. `FULL_REQUEST` is byte-oriented and preserves header insertion order. Each header is formatted as `name: value\n`, followed by two additional LF bytes and the borrowed request-body bytes. `FULL_REQUEST_LENGTH` is the decimal byte count of that aggregate, not a character count.

For example, with ordered headers `apple: pear` and `Content-Type: text/plain`, and body `fig`, the aggregate is exactly:

```text
apple: pear\nContent-Type: text/plain\n\n\nfig
```

Its byte length is 42. The executable regression is `cargo test -p modsec --test request_body_contracts full_request --locked`.
