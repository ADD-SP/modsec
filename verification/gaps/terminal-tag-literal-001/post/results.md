# Fresh paired post-fix replay

Current source-derived Rust example and C++ adapter were freshly compiled and run against the same 53 synthetic local fixture roots (119 files), including original 97603, two direct earlier-complete-tag controls, and all six prior-sibling residual controls.

| Observation | Native v3.0.17 | Rust current source |
|---|---:|---:|
| Configuration loads | 53/53 | 53/53 |
| Rule-message records | 560 | 560 |
| Tag records | 740 | 740 |
| Ordered MSG/TAG output records equal | Yes | Yes |

For original 97603 both retain tag hex `6261736b65742e6e6f74652d36382122` (basket.note-68 followed by a double quote). In direct-prefix-1 both retain `6170706c65` then `6261736b65742e6e6f74652d36382122`; direct-prefix-2 retains apple twice followed by that terminal tag. All six sibling variants agree on ordered tag bytes including propagated LF/CRLF suffixes. Both sources produced identical ordered MSG/TAG records across all observed stages and transactions. GET/POST misses and repeated PATCH hits are part of each client's four fresh transactions per config.

Raw stdout/stderr, build output, exact physical input manifest, and adapter sources are preserved alongside this file. The native library was compiled from the image's installed unmodified v3.0.17; archive/library and resulting executable hashes are recorded in provenance.sha256. This finite synthetic replay is bounded evidence, not a broad grammar or compatibility claim. It did not compare all host-visible outcomes, logs, errors, interventions, or behavior outside these fixtures. No instrumentation or external traffic was used.
