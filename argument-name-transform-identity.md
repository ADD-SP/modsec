# Argument-name transforms and identity

For bare `ARGS_GET_NAMES` and `ARGS_POST_NAMES` targets, transformations such as `t:lowercase` apply to the candidate text presented to the operator. They do not rename the underlying request field. Thus a request field named `Kumquat` can match the transformed value `kumquat`, while `MATCHED_VAR_NAME`, its TX copy, and the corresponding message metadata continue to identify `Kumquat`. Candidate ordering and association with the source field are preserved. This statement is limited to bare argument-name matching; it makes no claim about query captures, `multiMatch`, target updates, or request readback.

The permanent focused regression is `crates/modsec/tests/request_fields.rs::lowercase_on_bare_query_name_keeps_original_name_identity`. Compatibility evidence and remaining scope are tracked in `verification/gaps/ARGS-NAME-LOWERCASE-IDENTITY-001.md`.
