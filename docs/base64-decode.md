# `t:base64Decode` ordinary line-formatted input

The built-in transformation decodes standard Base64 bytes and accepts ASCII space, tab, CR, LF, vertical tab, and form feed between symbols (including line-wrapped text/plain values). Padding is still validated after whitespace removal. On invalid syntax, the original bytes are returned unchanged; decoding is byte-oriented and does not require UTF-8. `base64DecodeExt` remains the separate forgiving transformation, and `base64Encode` remains standard padded output.

Example synthetic TX value: `YXBw\n bGU=` decodes to the bytes `apple`. A rule can apply `t:base64Decode` to a transaction-local variable before comparison. Ordinary checks belong in `cargo test -p modsec --lib base64_decode --locked`; the permanent test covers contiguous and whitespace forms, malformed syntax fallback, binary orientation, and Ext compatibility.

## §5.5 reference record

Stable local regression: `base64_decode_accepts_line_whitespace_and_preserves_invalid_input` in `crates/modsec/src/transformations.rs`. Inputs are synthetic Base64 encodings of `apple` plus binary `AP8=`. Expected observations: wrapped/contiguous encodings yield `apple`; invalid padding/alphabet/incomplete encodings remain byte-for-byte unchanged; `AP8=` yields `[0,255]`; Ext remains callable and forgiving. No external data or network traffic is used. Scope is the transformation API, not a claim of general engine parity. At implementation checkout, run `cargo test -p modsec --lib base64_decode --locked` (2 tests passed).
