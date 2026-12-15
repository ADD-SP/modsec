# Keyed query argument traversal

The compatibility behavior measured for ordinary literal `ARGS_GET:<member>` rules visits repeated matching query values in reverse arrival order when applying the rule's single `setvar` effect. Retained message/logdata metadata and host readback have distinct ordering behavior; readback is not reversed as a side effect of rule evaluation.

This claim is grounded in the checked-in T1179 fixture and a separate native two-assignment comparison. Rules with multiple `setvar` actions retain candidate-major sequencing; the measured final TX values are reverse arrival order for keyed selectors, whereas the tested bare selector remains source ordered. Regex selectors, form values, chains, multi-match rules, and grouped bare `ARGS_GET` interleaving are not covered. See [T1205 evidence and limits](../verification/gaps/T1205-keyed-args-get-order.md).
