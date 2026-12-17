# Named query `multiMatch` ordering

For one ordinary named `ARGS_GET:key` selector in a non-chain `multiMatch` rule, physical query occurrences are evaluated in reverse selected-occurrence order. Transformation rounds remain forward within each occurrence. Equal-valued occurrences remain distinct; identity/unchanged rounds do not create additional successes. This is not a change to bare `ARGS_GET`, non-`multiMatch`, chains, selector unions, or other families.

The paired synthetic fruit-label reproduction and its limits are recorded with the T-2148 evidence under `verification/gaps/evidence/`. This bounded claim does not imply complete ModSecurity compatibility.
