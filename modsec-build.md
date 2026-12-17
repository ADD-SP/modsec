# `MODSEC_BUILD` compatibility

The built-in `MODSEC_BUILD` is an ordinary, case-insensitive scalar rule variable. Against unmodified ModSecurity v3.0.17 its public byte value is `030017100` (nine ASCII bytes). It can be resolved directly and used through the normal rule and macro paths; transformations apply as they do to other scalars. It has no keyed members. The implementation does not infer a host installation version or execute external version-detection tools. Numeric count syntax and any unsupported selector forms remain governed by the measured v3.0.17 contract, not inferred from the scalar value.

This is a fixed v3.0.17 compatibility value, not a claim to report the Rust library's own build identity or a dynamically detected native installation.
