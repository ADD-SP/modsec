# T-1420 response content type projection evidence

## Scope and result

On v3.0.17 and the Rust public API at `c3f5683defb32a4ba05742226c84ddc60032c695`, the effective response scalar after all ordinary response-header attachments is the **last** case-insensitive `Content-Type` value, projected through the existing scalar media-token rule (truncate at `;`; preserve whitespace). The ordered collection remains unchanged. Direct phase-3 predicates, retained scalar macro message/logdata, downstream TX readback, collection predicates and counts agreed in 12 fresh transactions. Cases include absent/empty/single values, both orders of two distinct fruit types, charset, mixed-case name, whitespace, repeated identical fields, and a fresh absent transaction. Native retained collection macro segment differs from Rust in four two-distinct-field rows (native last collection value vs Rust first); this is distinct from the scalar projection and is disclosed, not claimed as parity.

## Reproduction materials

`native-reference.tar.gz` retains original and minimized native observations, public C++ client, shared physical `shared.conf`, schedule, commands, environment, errors and bilingual notes. SHA256: `c0ad5d350416bbaa5dab2d8933fd885567d63bc7eb8c252c7840a58de2dcd052`. Extract and run its `reproduce.sh` in the supplied local reference environment. It uses only benign synthetic inputs and the unmodified local v3.0.17 library; no external traffic or instrumentation. The full paired Rust/native text report and Rust public-consumer scripts were produced by participant `agent-3422` as artifact `8effc9bd-3129-47cd-8029-2902593ea642` (SHA256 `64ccaad6c241fc4670286668f7db06456c370bcd65a4142458ceb2490efe1410`); artifact retrieval was unavailable in this author checkout, so the paired scripts are not reproduced here. Treat the paired result as participant evidence, not independent verification.

## Code and checks

The projection helper is shared by direct field lookup and macro interpolation. It changes only repeated ordinary Content-Type scalar selection; collection values/order, duplicate handling, whitespace, and body inspection selection are otherwise untouched. `cargo test --workspace --locked` passed on this revision (including doctests). The native-only bundle reports separately: C++17 public API build and native runs passed; Rust public client build with `-D warnings`, 12-row/minimized runs and comparator assertions passed. No Clippy or nightly formatting result is claimed for the current revision here. No dependencies, FFI, or unsafe code were added.

## Known limits

This is scoped evidence, not a full compatibility proof. The separate collection-macro discrepancy remains outside this scalar change. No response-body inspection selection claim is made. The native bundle records errors/edge cases and source/license/advisory provenance; it does not establish binary provenance beyond the local installed v3.0.17 identity checks described therein.
