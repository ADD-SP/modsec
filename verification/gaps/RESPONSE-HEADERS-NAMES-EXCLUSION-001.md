# RESPONSE-HEADERS-NAMES-EXCLUSION-001: preserve compiled selector slots

- Category: functional regression / narrow compatibility correction.
- Status: implemented; local native v3.0.17 and Rust direct checks pass; independent review pending.
- Scope: ordinary positive match after selecting the whole `RESPONSE_HEADERS_NAMES` collection while omitting `X-Omit`. No changes to removal directives, enforcement, policy, status, parsing breadth, detection, or action multiplicity.
- Discovery SHA: `021e91f4322323232621ead4ead4be0bebe4078e`; fix checkpoint: `be5628d5f9b563dd684686c08e0166baa23faef3`.
- Fixture: `SecRule RESPONSE_HEADERS_NAMES|!RESPONSE_HEADERS_NAMES:X-Omit "@streq X-Fruit" "id:68101,phase:3,pass,log,msg:'fruit-name'"`; synthetic response header input only.
- Cause: compile-time legacy selector-slot construction treated `RESPONSE_HEADERS_NAMES` as a noncompiled scalar family whenever the same family had an exclusion. The selector was replaced with an empty slot even though the compiled target list selected surviving candidates. The correction classifies both response header collections as compiled families, preserving their original slots.
- Native v3.0.17: `/usr/local` reported `pkg-config --modversion modsecurity` = `3.0.17`. Run `g++ -std=c++17 verification/gaps/probes/response_names_exclusion.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/response_names_exclusion && /tmp/response_names_exclusion`. Output: `retained-name-key logged=1`, `value-only-control logged=0`, `omitted-name logged=0`. Rule uses pass/log only; server log reports `RESPONSE_HEADERS_NAMES:X-Fruit` with value `X-Fruit`.
- Rust: `cargo test -p modsec --test header_name_selectors --locked`; targeted test confirms a retained header key triggers logged rule 63807 after the correction; before it, it failed because no message was retained. Existing request-name and response-name controls pass.
- Boundaries: the native probe and current Rust regression do not exercise external traffic or non-synthetic data. Order, multiple retained names, fresh transaction, and request-family controls beyond existing name-selector coverage remain follow-up coverage, not claimed here.
