# Retained logdata bytes

`Transaction::message_logdata_bytes(index)` provides a lossless readback of
expanded `logdata` for retained ordinary phase-1 messages. The index is the
same zero-based index used by `messages()`. `None` means the message path is
unsupported, the index is invalid, or the rule has no `logdata`; `Some(&[])`
means supported expansion produced an empty value. The existing
`RuleMessage::logdata` remains a display-oriented UTF-8 string and the public
`RuleMessage` layout is unchanged. This accessor does not alter observer
callbacks or expose bytes through them. Other phases, interventions, and
special message-producing paths are not covered in this increment.

The retained byte readback was checked against the matched v3.0.17 public
fixture: a phase-1 POST rule with `msg:'fruit label'` and
`logdata:'%{REQUEST_HEADERS.X-Fruit}'`. Native `RuleMessage::m_data` returned
`70 ea 63 68 65` for Latin-1 `pêche` and `70 c3 aa 63 68 65` for UTF-8 `pêche`;
absent and empty header values each retained an empty byte string, while a
fresh GET transaction retained no message. The Rust regression exercises the
same rule and header inputs and asserts exact bytes, display behavior, empty
and absent distinctions, and a fresh nonmatching transaction. This is a
focused fixture comparison, not a claim of general compatibility.
