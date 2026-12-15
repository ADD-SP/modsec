# Keyed query argument traversal

For ordinary literal `ARGS_GET:<member>` rules, successful candidate contexts are replayed for TX effects in reverse query-arrival order. This projection occurs after matching at a common aggregation point. Retained singular message/logdata context and host readback have distinct ordering behavior; readback is not reversed as a side effect of rule evaluation.

This claim is grounded in the checked-in T1179 fixture and a separate native two-assignment comparison. Rules with multiple `setvar` actions retain candidate-major sequencing; the measured final TX values are reverse arrival order for keyed selectors, whereas the tested bare selector remains source ordered. Regex selectors, form values, chains, multi-match rules, and grouped bare `ARGS_GET` interleaving are not covered. See [T1205 evidence and limits](../verification/gaps/T1205-keyed-args-get-order.md).
