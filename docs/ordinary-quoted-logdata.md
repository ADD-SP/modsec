# Ordinary quoted `logdata` action values

The directive grammar accepts ordinary double-quoted `logdata` action values, including nested quoted label text, while preserving the existing rejection behavior for an unrelated nested-quoted `msg` value. This is a narrow syntax compatibility increment; it does not change `logdata` expansion or retained-byte semantics.

The regression uses benign local GET/pass/log rules only. The permanent record, exact fixture scope, native 3.0.17 context and limitations are in [ORDINARY-QUOTED-LOGDATA-001](../verification/gaps/ORDINARY-QUOTED-LOGDATA-001.md). A separate retained-byte readback issue is documented in [Retained logdata bytes](retained-logdata-bytes.md).

Run `cargo test -p modsec --test grouped` to execute the grouped integration suite. The relevant regression module is `message_logging::quoted_logdata`; it includes the synthetic accepted label, the unrelated rejection control, and the two supplied inert label records. This focused evidence is not a claim of general ModSecurity compatibility.
