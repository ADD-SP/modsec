# T-2861 four ordinary residual positions

Execution revision: `37b3edbf049447bfb75d811bd2843946057aeb35`.
Incremental regression/check revision: `b94e1d9c5e9ca0a35f4f32fa90ed9357762ead9f`.
Production and adapter source are identical at these revisions; the latter adds
one configured-geo regression and bilingual/open-gap documentation only.

Raw source bytes (`sources.json`), original expectations, effective bytes, both
actual observations, original assertion verdicts and raw request/stdout/stderr
(`results.json`) are committed here. Four new actual pairs agree:
geoLookup#1 init true / nonmatch; validateByteRange#1,#2,#3 init false /
match, match, nonmatch. Both sides pass all four original ret assertions.
No original capture assertion is declared. The original NUL input in #3
becomes empty through the unchanged UNIT loader conversion, not Rust API changes.

Reproduce from root:
`verification/unit-replay/reproduce_residual_operators.sh /tmp/unit-residuals`.

Full commands/logs, 10 separate synthetic KAT pairs, two native pre-dispatch
fault controls, runtime identity, source/library/lockfile hashes and allowlisted
environment metadata are in artifact
`7fc4218f-a4e1-4344-985b-47b409309c0e`, SHA-256
`0b198393bb305e0c866e82de92abd69045cfae249c2cfee6ef6bca62ea84cc39`.
Source/archive registration provenance is reused from T2844/T2808, not rerun.
Runtime identifies pristine ModSecurity v3.0.17; pkg-config PCRE2 10.46.
Only local synthetic values and the existing isolated local MaxMind fixture
are used. No source instrumentation, external traffic or invalid native path.

## Separate checks

Clean container `d54d228c-7e6e-4d57-9dcd-5ecd73a83bde` started without preheat,
shared sccache or target artifacts. It fetched the exact checkpoint through a
local Git bundle. First offline build lacked registry entries (preserved
`first-attempt.log`); only Cargo registry cache/sources were then copied,
not compiled artifacts. Inherited Cargo settings were retained.

At execution revision, all succeeded:
- Build: `cargo build --offline --locked -p modsec`, then
  `cargo build --offline --locked -p modsec-unit-replay`.
- Self-tests: `cargo test --offline --locked -p modsec --lib --features verification-components`:
  337 passed, including normal/boundary/error and partial initialization.
- Public examples: `cargo test --offline --locked -p modsec --doc --features verification-components`:
  76 ordinary doctests and one compile-fail doctest passed.
- Existing regressions: `cargo test --offline --locked -p modsec --test phase1 --test label_semantics`:
  131 phase1 and 165 label tests passed, including §2.1.
- Tool regressions: `cargo test --offline --locked -p modsec-unit-replay`:
  25 main unit, three factory and 14 stage tests passed.
- Python: `python3 -m unittest discover -s verification/unit-replay -p 'test_*operators.py' -v`:
  nine passed, including held nonexecution, source faults, bad status/framing,
  expectation independence, timeout and missing-process controls.
- Clippy: `cargo clippy --offline --locked -p modsec -p modsec-unit-replay --all-targets -- -D warnings`.
- Format: `cargo +nightly fmt --all -- --check`.

At incremental revision, the same clean environment passed the two
`ignored_geo_operand` tests (including new configured FFI reachability), and
reran the above affected Clippy and nightly fmt commands successfully.
Unaffected checks are reused; no workspace duplication or coverage/full
compatibility claim. Initial local new selector test incorrectly expected the
two-character escape rather than original JSON NUL; it was corrected before the
clean run. No official input or expectation changed.

## Design, §6.2, and complete §6.4 scope

The feature-gated public ByteRange receipt delegates to the existing shared
initializer. Strict parser/production loading still discard failed initialization.
No fixture IDs/expected values enter production or adapter evaluation.
GeoLookup drops only the unsupported-operand rejection: pristine native ignores
that operand and uses the selected value. An old project-owned limitation
assertion is replaced by acceptance/field-effect regressions; official tests and
all original expectations are untouched.

No dependency, feature selection of third-party dependencies, build dependency,
Cargo.lock or native shim changes. Existing pinned dependencies only; no new
§6.2 admission. Native libmodsecurity remains verification-only.

Direct changed safe Rust objects:
- `validation::ByteRange::initialize_component` (new, feature-gated);
  `compile_component`, `initialize`, `parse`, `matches` reused unchanged.
- Compile operator admission path; `paired_operators::execute`;
  `operators::process`; associated safe tests.
- Python residual selection/CLI and fault tests, shell recipe.

Indirect safe paths:
`Engine::load`, `RuleSet::transaction`, `Request::with_uri`,
`Transaction::{process_request_headers,messages,geo_value}`,
`TransactionState::lookup_geo`, GeoLookup matching/negation/configuration,
database ownership shared by compiled rules and transactions.
No function containing unsafe, unsafe fn/impl, native shim, lifetime, generic
constraint, safety contract or FFI invariant is changed directly.

New operand admission can indirectly reach the existing configured-geo FFI.
Conservative independent §6.4 inventory (all unchanged):
- `geo::GeoDatabase::open` → `geo::modsec_geo_open`;
- `geo::GeoDatabase::lookup` → `geo::modsec_geo_lookup`, plus returned-field
  `std::slice::from_raw_parts` and immediate copying;
- `<geo::GeoDatabase as Drop>::drop` → `geo::modsec_geo_close`;
- `unsafe impl Send for geo::GeoDatabase`;
- `unsafe impl Sync for geo::GeoDatabase`.
The extern signatures' complete obligations remain in `geo.rs`.
`crates/modsec/geo_abi.c` is the unchanged reference implementation of these C calls.
Existing configured tests cover open/error, numeric misses/hits, snapshot/source
mutation/drop, ownership transfer and shared parallel lookup. These ordinary
tests do not substitute for independent per-object safety evidence on the PR head.
Unconfigured four-position replay does not enter the MaxMind calls.
Existing libinjection detector FFI is not affected by this operand/component
change, and held original detector rows are never dispatched.
No safety proof or self-closure is claimed.
