# Ordinary terminal query rounds

Positive single literal-key ARGS_GET chain members with `multiMatch` now commit
ordinary TX/capture effects for each changed successful transformation round,
including terminal members. Each round keeps its empty starter-owned record;
parent completion remains a separate record. An unchanged transformation does not
duplicate a round. The later independent rule and host TX view see the same value.

The bounded terminal extension covers members whose effects are ordinary TX
assignments/capture; other effect paths remain unchanged. It adds no API or syntax.
See [evidence and limits](verification/gaps/TERMINAL-QUERY-ROUNDS-2559.md).
Standalone ordered-message scheduling (T-2560) is not changed.
