# `t:cmdLine` transformation

## Design and scope

The compiler registers `t:cmdLine` as the `Transformation::CmdLine` byte transform. It runs in the ordinary ordered transformation pipeline before operator evaluation; it neither parses nor executes command text. It accepts borrowed bytes and returns the original borrow when unchanged, allocating an owned result only when bytes change. It is not a shell, command-line parser, sanitizer, or security boundary.

The implementation follows the byte loop in the unmodified ModSecurity v3.0.17 `src/actions/transformations/cmd_line.cc`:

| Input byte | Result |
| --- | --- |
| `"`, `'`, `\\`, `^` | removed |
| space, comma, semicolon, tab, CR, LF | one ASCII space for each contiguous run |
| `/` or `(` immediately after a separator run | discard that run's output space, then copy the byte |
| any other byte | copy, ASCII-lowercasing `A`–`Z` |

Consequently, punctuation is **not** universally replaced by spaces. For example, `Green-apple!  Red` becomes `green-apple! red`; `Green,;\t apple /(Red` becomes `green apple/(red`. No trimming is performed at the end, and behavior composes in declared transformation order (for example URL decoding before or after `cmdLine` can differ). `t:none` resets the active transformation list according to the compiler's normal semantics; it does not invoke this transform.

## Validation

Unit and public Engine phase tests cover ordinary fruit/color labels, retained punctuation, selected removed characters and separators, empty and unchanged input, a non-UTF-8 byte, transformation ordering, `t:none`, and malformed spelling. Run:

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly fmt --all -- --check
```

This documents implementation and source correspondence, not a claim of full ModSecurity compatibility. The recorded independent review inspected the local v3.0.17 source and ran the locked Rust workspace tests; neither the reviewer nor author reported executing a v3.0.17 runtime transaction. CRS requests were not run. Runtime parity, locale-sensitive behavior outside ASCII, and broader transformation interactions remain outside the demonstrated evidence. No shell/security payloads were used as test inputs.
