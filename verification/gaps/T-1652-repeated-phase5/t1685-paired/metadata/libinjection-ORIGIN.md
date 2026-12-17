# Vendored libinjection source

This directory contains an independently fetched source subset from the upstream `libinjection/libinjection` repository. It is not copied from the ModSecurity adapter or linked against libmodsecurity.

- Upstream tag: `v4.0.3` (lightweight tag; no tag-signature claim).
- Pinned commit: `40946c5c6a0800a6d6c77d829635e66a6353a934`.
- Root tree: `1c847af7140a4fcf461f2ac87d4a855e42975664`.
- Upstream commit signature status: GitHub API reported `verified=true`, `reason=valid`; no local GPG key verification was performed.
- The upstream source boundary and each distributed file's Git blob and SHA-256 were checked in provenance artifact `190474f7-b035-49a9-8226-7c845a222d5c`; machine-readable manifest `bc9a65d3-6b59-4e77-bc33-18fbef2690ad` has SHA-256 `239bf3bfc170a603399d83421caa99707bf73c0352553d5dfab87ce7d84f1323`. Exact commands and metadata evidence: `71f3c229-b55d-4078-98f1-989260f64f3e`.
- Upstream BSD-3-Clause terms and copyright notices are preserved in `COPYING` unchanged. Source redistribution must retain the notice, conditions and disclaimer; binary redistribution must reproduce them in accompanying documentation/materials.
- The checked upstream advisory metadata lists `GHSA-r97g-xfh2-h3jj` as patched in 4.0.3 (versions through 4.0.2 affected). This is a limited advisory lookup, not a guarantee that no other advisories exist.

Only the three C translation units, six required public/private headers and `COPYING` are included. No tests, samples, generated build outputs, ModSecurity-specific code, adapters, private binaries or network-fetching build logic are included. `build.rs` compiles only these pinned C sources with the workspace toolchain.

| File | SHA-256 |
|---|---|
| `COPYING` | `0f99a954c6c009245b50c8fbd64de90b8667350df40a72a0f2b2843a521d24c9` |
| `src/libinjection_sqli.c` | `0c0f3fa6c36a7896e4c0425768bfd8fc5150fe469a62f8535ec6c8d8066a0123` |
| `src/libinjection_html5.c` | `47d74c16cf96a0a38ba4ca200e1f3a9893d09fa42a7a3c82bc07e796dd7e1235` |
| `src/libinjection_xss.c` | `6448fe3b3724c8a94f9e707e7e76542019d792d993002cdcea0b56c35637eb69` |
| `src/libinjection.h` | `c5c67b4c00e0f39dc7fc4b735d436fcf488d4a6da6cf686bf1e84bb1fdb307fb` |
| `src/libinjection_error.h` | `7a9b932aa389d9234da698805a3ae8b4e6ff6fe60c20cf451738fb62058ebd21` |
| `src/libinjection_sqli.h` | `b38cac094e537be22acba3bcbc4eac41c85ae20dd2fd6db8e2737134c9c73722` |
| `src/libinjection_sqli_data.h` | `07974df2c151ae82ac7fc6ec74d33b52965f2a224f9b52ad90c3727e0f54caaf` |
| `src/libinjection_html5.h` | `7c0c79c5198613d12aab32e057343c9763c3103034e3a8b5e5ba6527d8f6498a` |
| `src/libinjection_xss.h` | `8e51bfa2c8dc6e4d0265616db037cc83900889451d29af93d935882b337d2717` |
