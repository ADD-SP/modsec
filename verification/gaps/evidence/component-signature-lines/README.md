# SecComponentSignature physical-line native probe

Environment: unmodified installed ModSecurity `pkg-config` 3.0.17 (source `/opt/modsecurity-3.0.17`, repository release archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`). The standalone C++ program uses public `RulesSet::load` and the public `RulesSet::m_components` effective-value list. It uses synthetic component labels only; no CRS or network traffic.

From repository root:

```sh
pkg-config --modversion modsecurity
g++ -std=c++17 verification/gaps/evidence/component-signature-lines/native.cpp -o /tmp/component-native $(pkg-config --cflags --libs modsecurity)
/tmp/component-native
```

Observed: LF, CRLF, literal `#`, quoted backslash+LF and single-line values all load. Native effective values preserve physical LF/CRLF and backslash, and notably include a trailing quote (`Apple\nPear/1"` etc.). With `BogusDirective x` after the multiline declaration, load fails at physical line 2 with the unknown declaration diagnostic; it is not swallowed. The probe prints each scenario independently; use `unknown-after` as the unknown-declaration control. Evidence confirms a real framing gap, but this Rust task intentionally targets raw newlines only and must not infer native backslash continuation semantics from its acceptance.
