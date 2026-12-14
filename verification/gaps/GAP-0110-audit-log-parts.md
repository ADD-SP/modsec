# GAP-0110: SecAuditLogParts payload semantics incomplete

- Category: functional missing
- Status: partial
- Scope: host-visible audit section projection
- Discovery revision: T-265 implementation

`SecAuditLogParts` selection and mandatory A/Z ordering are implemented, with currently available facts exposed for B (request headers), F (response headers), and I (rule message metadata). The engine does not produce serial audit-log records or a file sink. Request/response bodies (C/G), intermediary/trailer/file data (D/E/H/J), producer-specific payloads, formatting/escaping, and exact serialization are not implemented. Selected unsupported sections are identified but have no payload.

## Bounded reference observation

An isolated probe against installed unmodified ModSecurity 3.0.17 used a disposable private directory, Serial audit output, one synthetic `/fruit` request, and a harmless matching rule message. Raw configs, probe source, command, stdout/stderr and audit records are retained in artifact `4e06bd66-3fbf-48c5-932e-504682aa2e09` (SHA-256 `8127474d0fd20dd24db8ed6dae11e79a9e48f416a75db4e92338ae44904ed530`). With no parts directive, sections observed in output order were A/B/F/H. Explicit `ABIJDEFHZ` produced A/B/D/F/H/I/J/Z; explicit `A` produced A/Z. A and Z are mandatory, and output follows canonical order rather than directive order. The recommended-config fixture explicitly specifies `ABIJDEFHZ`; that selection is not the omitted-directive default. The engine default and regressions now distinguish these cases.

This small probe did not test invalid directives, repeated directives, body/response-header payloads, no-match eligibility, or repeated transaction lifecycles. Exact serialization and unsupported section payloads remain a Gap; the observation is not a complete compatibility claim.
