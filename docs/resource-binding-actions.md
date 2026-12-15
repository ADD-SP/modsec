# RESOURCE binding and assignment ordering

A RESOURCE `initcol` binding is committed after its action list. Consequently, a RESOURCE `setvar` in that same `SecAction` does not populate the newly pending collection, and a following literal selector observes no member. This narrow behavior matches the measured ModSecurity v3.0.17 fixture. A later action after binding can assign the member, which is visible to literal RESOURCE selectors in subsequent transactions sharing the collection store.

This does not imply that every unbound assignment is ignored: assignment without a pending or committed binding remains an error. Dynamic members, action-order permutations, and assignment into a previously committed binding from a new same-action initcol are outside the verified scope. RESOURCE macro expansion in `logdata` is also not supported by this increment. See [T1091 gap evidence](../verification/gaps/T1091-resource-same-action.md).
