# Fixed CRS load-only profile and identity evidence

`verification/crs_offline/identity_manifest.py` is opt-in and records a fixed local startup profile: explicit `SecRuleEngine On`, request and response body access `On`, request body limit `13107200`, and no-files limit `131072`. The generated profile includes the installed recommended configuration, CRS setup example, then the existing ordered 27-file profile. It does not replace `generated-load-profile.conf`.

Run `python3 verification/crs_offline/identity_manifest.py /opt/owasp-crs-4.31.0 /etc/modsecurity/modsecurity.conf-recommended identity.json`. The manifest contains requested/resolved paths, path ancestry, byte lengths and SHA-256 in order. It does not include file contents. These are external file identities, not proof of parser admission and not evidence of native source reads. Compare native receipts only when independently captured; `verify_reads` requires exact ordered identity fields including SHA-256. Hash agreement does not establish configuration or rule behavior parity. This utility does not execute configuration scripts, rules or transactions.

`write_startup_profile(output, crs, installed)` emits the fixed load-only profile when called by a local harness; caller controls no arbitrary file list.
