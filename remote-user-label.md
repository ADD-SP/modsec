# REMOTE_USER host-label slice

The offset-variable regression fixture's entry 30 is `REMOTE_USER`; it is not an argument-offset case. In untouched ModSecurity v3.0.17, `src/variables/remote_user.cc` derives this variable from the first `Authorization` header only when it starts with `Basic `, Base64-decodes it, and exposes the prefix before `:`. The fixture therefore exercises credential-derived behavior.

This implementation intentionally does **not** parse credentials or inspect Authorization. It adds an explicit, borrowed `Request::with_remote_user` host input that makes an inert label available for rule matching and transaction readback; an omitted host value remains unavailable. This is a deliberately limited host-mapping slice, not semantic equivalence with native v3.0.17. A future integration that wants native behavior must explicitly map authorization semantics outside this slice.

Regression coverage uses only the synthetic label `synthetic-label`; no fixture credentials or sensitive values are copied.
