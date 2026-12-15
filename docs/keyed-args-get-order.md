# Keyed query argument evaluation

The engine evaluates duplicate values selected by an ordinary literal `ARGS_GET:<member>` selector in the order measured against ModSecurity v3.0.17. This evaluation order is distinct from host readback order. For an ordinary successful single-action rule, retained message and log data correspond to the last successful candidate; global match state and multi-action sequencing are not changed by this compatibility behavior.

The checked-in T1179 local native fixtures document the tested cases and limitations. In particular, bare `ARGS_GET` interleaved duplicates are grouped in the measured fixture and must not be assumed to follow query arrival order. This document makes no claim for regex selectors, form provenance, chains, arbitrary collection sizes, or multi-action sequencing.
