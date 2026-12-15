# T914 host log delivery observation

## Scope and observation

This bounded phase-one check concerns synthetic `REQUEST_METHOD` rules only. Existing native public-interface observations in `verification/reference-regression/README.md` and `verification/crs_offline/README.md` distinguish registered `ModSecurity::setServerLogCb` records from retained `m_rulesMessages`; callback absence is not inferred from an empty retained list. The native runner documents callback delivery separately and its public disruptive-rule control reports both callback data and HTTP 418 intervention. Existing callback fixtures also include a `nolog` control which emits no callback record. This supports representing host log delivery separately from retained message observation, without claiming serialized-message parity.

## Rust reproducer

`cargo test -p modsec --test observer_tx_assignment --locked host_log_delivery_is_correlated_and_nolog_is_not_delivered`

The test loads `pass,log` ID 620 followed by `deny,log` ID 621, then checks two retained records and two host-delivery events with ordered occurrences 0 and 1, shared transaction token, IDs, and 403 intervention. A separate fresh ruleset checks `nolog` ID 622 retains and delivers nothing; a fresh POST miss also delivers nothing. No network traffic or live target is used. Existing native observations are referenced as prior evidence, not rerun in this Rust test.

## Limits

No full callback serializer comparison, arbitrary sink, I/O, audit-log behavior, redirect path, cross-phase or chain claim is made. Native host callback evidence comes from the project's supplied local public-interface fixtures; future direct paired observations may refine this narrow mapping.
