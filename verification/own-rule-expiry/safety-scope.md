# §6.4 affected-object inventory: T-3424

Scope: `evaluate::evaluate_phase`'s retained-logdata capture and projection plus
public API tests and standalone observation examples. Production diff contains
safe Rust only. No dependencies or build/FFI configuration change.

Affected project unsafe functions/methods: **none identified**.
Affected safe methods internally using project unsafe: **none identified**.
Affected unsafe impls: **none identified**.

Indirect screen: capture resolves only exact IP/GLOBAL/RESOURCE member tokens via
`TransactionState::expand_logdata_for_rule`; these branches use safe collection
store reads and owned Vec bytes. Existing token boundaries prevent stored bytes
from being reparsed. No borrowed request buffer is stored in the capture map;
the map lives for one rule round. No new call into operator, XML, regex,
libinjection, CPU-clock or other FFI is introduced by this capture. Existing final
non-captured macro dispatch is unchanged. Synchronization, Send/Sync contracts,
collection deletion and lifetimes are unchanged. Native C++ is a standalone
verification executable, never a production dependency.

This is scope screening, not an independent §6.4 safety conclusion. If review
identifies an affected unsafe object, escalate staffing and block merge pending
its current-head independent report.
