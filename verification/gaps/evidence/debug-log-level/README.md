# SecDebugLogLevel 0 loading discrepancy

Observed locally with the supplied v3.0.17 reference: the public report identifies a harmless failure loading `SecDebugLogLevel 0`; this engine's generated directive grammar did not recognize the setting. This scoped change recognizes only value `0` (disabled debugging). Other values remain explicit load errors because no debug logging is implemented. The setting does not suppress retained rule messages or create a debug sink.

Permanent regression: `cargo test -p modsec --test debug_log_level --locked`. It covers disabled configuration with a later retained `fruit` rule message and rejects empty, negative, nonzero, and nonnumeric levels. The regression checks the public transaction message channel; it does not claim native host callback equivalence. This evidence is limited to the reported loading discrepancy and these controls.
