# Rust unit fixture replay (incremental)

This test-only workspace binary directly invokes the public byte operator APIs
(`modsec::operators`) using hexadecimal byte fields on stdin. It does not
modify the engine or claim upstream tests were executed. `rx` is explicitly
reported unsupported by this slice; use the public-rule API for regex cases.

Input rows are `operator<TAB>input-hex<TAB>parameter-hex`; output is either
`observed<TAB>0|1`, or a categorized adapter/not-supported result. Expected
values are intentionally not supplied to Rust and are never used to produce
actual results. Build with `cargo run --locked -p modsec-unit-replay`.
The original inventory remains untouched in `../unit-inventory`.
