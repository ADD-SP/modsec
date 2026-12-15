# Legacy `t:md5` byte transformation

The built-in `t:md5` is available in the ordinary compiled rule pipeline. It replaces the input with the raw 16-byte digest; hexadecimal text is a separate encoding step (`t:hexEncode`). `t:none` retains the compiler's existing reset behavior, and built-in names follow its ASCII case-insensitive policy. The implementation delegates digest computation to RustCrypto `md-5` 0.11.0, a pure Rust library; no digest algorithm is authored here.

MD5 support exists solely for legacy ModSecurity behavior compatibility. MD5 is cryptographically broken and **must not** be used for passwords, secrets, security decisions, or new cryptographic designs. Tests use only ordinary synthetic labels and empty bytes. The unit tests assert raw known-answer bytes; the Engine test exercises compiled execution and byte output via a subsequent explicit hex-encoding transform.

Run `cargo test -p modsec --locked`. This is scoped feature evidence, not a claim of full v3.0.17 compatibility. Runtime comparison evidence is recorded separately in the PR.
