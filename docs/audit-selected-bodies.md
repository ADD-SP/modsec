# Selected audit body sections

`Transaction::audit_sections()` exposes borrowed body facts only when their
sections are selected: C carries the host-attached request body and E carries
the host-attached response body. Access settings control body inspection and
rule-variable behavior, not these host-supplied audit facts. The projection
does not parse, redact, truncate, or synthesize bytes. Unattached bodies are
`None`; attached empty bodies are `Some(&[])`. Unselected parts carry no body
field, and existing B/F/H projections are unchanged. No sink is invoked.

## v3.0.17 reference evidence

The local synthetic-text comparison covered 148 cases (native sink and public
serializer): C/E individually, both and neither; per-body absent, empty and
fruit text; independent request/response body access on/off; plus a five-byte
`ProcessPartial` case for each access combination. Native appended C=`apple
pear` and E=`mango plum` only when the corresponding selected body was
nonempty. Empty or absent inputs omitted the respective serialized section.
Access Off suppressed matching body rule messages, but did not suppress audit
C/E when the host explicitly appended the body. ProcessPartial serialized C
`apple` and E `mango`. These are serializer observations, not a claim that the
engine itself limits or transforms the bytes exposed by this Rust API.

Evidence: T-867 native measurement artifact `0924f4b4-77d4-49af-809c-e9bf211bc4d6`
(`T867-native-v3.0.17-fruit-CE-measurement.tar.gz`, SHA-256
`e9cff36552026a443c12a5206c5f1686b21282f5e8ce478cc23377c3cc470bff`). It
contains fixture generator, exact synthetic cases, raw outputs and bilingual
report. Scope is AuditEngine On and accepted `text/plain`; no MIME exclusions,
binary data, other body processors or sink behavior are claimed.

The ordinary in-memory Native Serial serializer also emits selected, attached,
nonempty C/E bytes in canonical section order with native section framing.
Empty and unattached body sections are omitted; unselected body bytes are never
serialized. This does not change the legacy text adapter's typed unsupported
contract, or introduce body processing, implicit I/O, or policy decisions.
