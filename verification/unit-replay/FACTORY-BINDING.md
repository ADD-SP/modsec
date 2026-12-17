# v3.0.17 transformation factory binding profile

This is a source-derived inventory of the upstream transformation *component
factory*, not a claim that rule parsing admits or executes these spellings.
The reference is the unmodified
`/opt/modsecurity-3.0.17/src/actions/transformations/transformation.cc`
(`Transformation::instantiate`) and its base `Transformation::transform`.
The inherited generic implementation returns `false` without changing its
string argument. `transformation` and unknown names both instantiate that
generic class; they are not identities. `compress_whitespace` binds a concrete
class (the factory repeats that mapping). The mapping is prefix-based: the
`IF_MATCH` macro compares from offset 2, as its callers pass action text with
the `t:` prefix.

Concrete factory bindings in source order (duplicate aliases retained):

| Name | Component |
|---|---|
| base64DecodeExt | Base64DecodeExt |
| base64Decode | Base64Decode |
| base64Encode | Base64Encode |
| cmd_line | CmdLine |
| compress_whitespace | CompressWhitespace |
| cssDecode | CssDecode |
| escapeSeqDecode | EscapeSeqDecode |
| hexDecode | HexDecode |
| hexEncode | HexEncode |
| htmlEntityDecode | HtmlEntityDecode |
| jsDecode | JsDecode |
| length | Length |
| lowercase | LowerCase |
| md5 | Md5 |
| none | None |
| normalizePathWin / normalisePathWin | NormalisePathWin |
| normalizePath / normalisePath | NormalisePath |
| parityEven7bit | ParityEven7bit |
| parityOdd7bit | ParityOdd7bit |
| parityZero7bit | ParityZero7bit |
| removeCommentsChar | RemoveCommentsChar |
| removeComments | RemoveComments |
| removeNulls | RemoveNulls |
| removeWhitespace | RemoveWhitespace |
| replaceComments | ReplaceComments |
| replaceNulls | ReplaceNulls |
| sha1 | Sha1 |
| sqlHexDecode | SqlHexDecode |
| trimLeft | TrimLeft |
| trimRight | TrimRight |
| trim | Trim |
| uppercase | UpperCase |
| urlDecodeUni | UrlDecodeUni |
| urlDecode | UrlDecode |
| urlEncode | UrlEncode |
| utf8toUnicode | Utf8ToUnicode |

Names implemented by the Rust public `Transformation` API but absent from
this list (for example `urlEncode`'s inverse is not inferred from an unrelated
Rust name) must be evaluated against this source profile, not conflated with
factory binding. Likewise, a factory binding does not establish public rule
admission. Existing rule-parser tests and the public component replay remain
separate evidence. This profile records source mapping only; it does not
execute the native component objects or claim transformation compatibility.

Source identity: installed release tree reports ModSecurity v3.0.17; source
file SHA-256 is recorded at run time by `sha256sum` when evidence is captured.
The checked-in profile is manually derived from that released source and must
be rechecked if the reference tree changes.
