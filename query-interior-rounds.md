# Ordinary interior query transformation rounds

Positive ordinary literal-key ARGS_GET interior chain members with multiMatch
commit successful transformation-round TX writes and empty starter-owned retained
records before a later ordinary gate. A closed gate does not roll back those
effects. The completed parent record and gate writes still require that gate.

Repeated query occurrences use reverse lookup order; changed rounds within each
occurrence run forward. Adjacent unchanged rounds contribute once. Captures remain
available to later ordinary readback rules. Earlier chain members are not replayed.

See [finite evidence and limits](verification/gaps/INTERIOR-MULTIMATCH-001.md).
This does not claim full explicit member metadata, selector-union, negative,
other-family, non-TX-effect, or error-log delivery compatibility.
