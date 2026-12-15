# TIME-CIVIL-MACROS-001: civil time macros in rules and assignments

Status: behavior confirmed against installed public ModSecurity v3.0.17 and covered by Rust regression tests.

## Paired probe

`TIME-CIVIL-MACROS-001-native.cpp` uses only the installed public C++ transaction API; it builds with:

```sh
c++ -std=c++17 $(pkg-config --cflags modsecurity) verification/gaps/TIME-CIVIL-MACROS-001-native.cpp $(pkg-config --libs modsecurity) -o /tmp/time-probe
/tmp/time-probe
```

Observed in this environment (`pkg-config --modversion modsecurity` = `3.0.17`):

```
hour-gt load=1 headers=1 intervention=1 status=403
hour-lt load=1 headers=1 intervention=1 status=403
assigned load=3 headers=1 intervention=1 status=418
invalid load=-1 error=Rules error. File: civil-time-invalid. Line: 2. Column: 65. Expecting a variable, got:  :  _NOT_A_REAL_COMPONENT "@rx ." "id:1906,phase:1,deny"
```

The strict numeric comparisons on `TIME_HOUR` exercise valid hour values without assuming a particular hour or equality across clock reads. The assignment case expands `TIME_MON` into `TX:fruit`, matches that later, and verifies the existing decimal `TIME_EPOCH` target. A non-existent time selector is rejected at load. The negative load diagnostic is preserved above; wording/location are version/build specific.

Rust paired cases: `crates/modsec/tests/time_epoch.rs`, especially `hour_numeric_thresholds_use_direct_scalar_target`, `civil_time_macros_expand_in_assignments_without_changing_epoch`, and `calendar_components_are_ordinary_scalar_targets_and_reject_keys`. Run with `cargo test --locked -p modsec --test time_epoch`.

## Scope and limits

This confirms ordinary scalar rule-target availability, macro expansion in `setvar`, assignment visibility to a later rule, and invalid-name rejection for the shown selectors. It does not compare every civil component or formatting under all timezones, nor claim full v3.0.17 compatibility. No clock/environment changes or live traffic were used. Native outputs are observed execution results, not timing-sensitive equality assertions.
