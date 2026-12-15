# `t:base64Decode` ordinary line-formatted input

`t:base64Decode` decodes standard Base64 bytes, accepting LF/CRLF line folds and trailing ASCII spaces. Leading or internal spaces, tabs, and other syntax errors leave the original bytes unchanged. Padding is validated; decoding is byte-oriented and does not require UTF-8. `base64DecodeExt` remains separate and forgiving, and `base64Encode` emits standard padded output.

Synthetic transaction-local value `YXBw\nbGU=` decodes to `apple`; `YXBwbGU=  ` also decodes to `apple`. ` YXBwbGU=`, `YXBw bGU=`, and `YXBw\tbGU=` remain unchanged. Apply the transformation to a TX value through the existing transformation API.

## §5.5 reference record

Permanent regression: `base64_decode_accepts_line_folds_and_trailing_spaces_only` in `crates/modsec/src/transformations.rs`. Inputs are synthetic encodings of `apple`; the syntax controls cover leading/internal/trailing-newline spaces, tab, invalid alphabet, padding and incomplete input. Binary control `AP8=` decodes to `[0, 255]`. Ext compatibility is separately asserted. This is a local transformation-API observation, not a general parity claim; no external data or network traffic is used. Run `cargo test -p modsec --lib base64_decode --locked`.
