# Selected argument collisions

Ordinary positive single `ARGS:name` rules preserve duplicate query and parsed
body occurrences. TX assignments replay successful candidates in reverse source
order; captures stay associated with each occurrence. Retained singular metadata
and the final capture use the first successful source occurrence and its actual
name spelling. Host argument storage is not reordered.

Author evidence covers 108 local deterministic v3.0.17 comparisons, including
query/JSON and query/form collisions, empty/missing values, captures and phases
1/2/3/5. This is not full compatibility. Chains, multiMatch, negation, unions,
target updates/exclusions, generalized plural metadata, disruptive actions and
complete JSON conformance remain outside this measured scope. The Gap remains
open pending independent validation. See verification/evidence/T2881-selected/.
