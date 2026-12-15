# TX count string equality

For the existing `&TX:name` count target, `@streq` compares the decimal byte representation of the selected TX count. Numeric operators keep their existing behavior. The ordinary rule transformation pipeline runs on the decimal count before comparison; the right-hand operand uses the existing TX macro expansion. Missing TX names count as zero, while a present empty scalar remains a present member. Repeated assignment to a name updates that scalar rather than creating another member.

This is limited to the existing TX count selector and `@streq`; it does not add selectors or change unsupported operator handling elsewhere. A later rule can observe an ordinary TX assignment retained by the preceding matching count rule. Regression: `cargo test -p modsec --test request_count --locked`.
