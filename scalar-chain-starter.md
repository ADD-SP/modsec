# Scalar URI chain starters

Ordinary positive single `REQUEST_URI` chain starters with `multiMatch` retain
their successful transformation-round actions and messages before the later
chain gate, even when that gate does not match. Adjacent unchanged full URI
rounds contribute once; equal capture text does not merge distinct URI rounds.
The later gate's actions still require its own match.

See [evidence and permanent regression](verification/gaps/SCALAR-STARTER-MULTIMATCH-001.md).
This correction does not extend to other scalar targets or interior members;
standalone and named-query behavior is preserved.
