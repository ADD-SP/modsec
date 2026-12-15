# REQBODY-PROCESSOR-ERROR-001 — Missing distinct request-body processor status

- **Category/status:** feature gap; open, implementation pending measured native semantics.
- **Source observation:** ModSecurity v3.0.17 observation #678, PR discussion comment 7751299104, reported against Rust SHA `9626524f29136abd0c13051c16bfef80a0f8e8b0`. Reported result: Rust rejects `REQBODY_PROCESSOR_ERROR`; native accepts it. The source observation is linked here; its original exact rule/input and raw output were not present in this checkout at authoring time and are not reconstructed or invented.
- **Scope:** ordinary synthetic JSON object bodies; compare `REQBODY_ERROR` and `REQBODY_PROCESSOR_ERROR` at configured exact and one-extra argument counts, including a prior query argument where measured, and compare normal unprocessed/plain form. Observe public rule marker values and subsequent phase behavior where supported. No security payloads, invalid bodies, corpus, probes, or traffic.
- **Rust reproduction:** temporary public Engine-load fixture, executed with `cargo test -p modsec --test reqbody_processor_error_probe -- --nocapture` on checkout `897b13879eca1e931f0405af3b57e7a7799999df`:
  ```apache
  SecRuleEngine On
  SecRule REQBODY_PROCESSOR_ERROR "@eq 1" "id:991001,phase:2,pass"
  ```
  Actual result: `line 2: unsupported variable`. Temporary test source was removed after capturing the result; permanent discriminating regression is required.
- **Native measurements:** pending designer's paired observations. Do not infer equivalence or flag-setting rules from this missing-variable result.
- **Implementation/reproduction:** pending paired marker measurements. Preserve separate `REQBODY_ERROR` semantics and add only measured state through generated SecLang parsing, variable resolution, and registered host readbacks as supported.
- **Evidence/limits:** only the missing-variable Rust load failure is reproduced here. No native-vs-Rust execution comparison was performed.
