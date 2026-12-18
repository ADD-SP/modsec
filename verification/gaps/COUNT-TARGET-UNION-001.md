# COUNT-TARGET-UNION-001

- Category: semantic difference / missing functionality; **OPEN**.
- Discovery: T-2778 count follow-up, baseline e79a2ffbb59b33fe2499cb3796f915af124154cd.
- Affected author implementation checkpoint: b2a017b552151f5e47d6c1cf36c07db7752fdc31.
- Evidence: verification/geo-profile/count-{native,rust}.{raw,stderr};
  minimal inputs are target 3/4, operators 0/6 in count-native.cpp and
  crates/modsec/examples/geo_count_profile.rs.
- Reproduce: bash verification/geo-profile/count-reproduce.sh (retains and verifies
  different observations, does NOT count unions as compatible).

Minimal semantic counterexample:
`SecRule &REQUEST_HEADERS:X-Textile|&REQUEST_HEADERS:X-Missing "@eq 1" "id:277801,phase:1,deny,status:409"`
with SecRuleEngine On and local header X-Textile: linen.
Native loads and denies 409; Rust loads but continues. The absent-header
negative control continues on both. A mixed ordinary/count union instead
rejects loading in Rust while native accepts (target 3 in sources).

Root-cause hypothesis: single count-selector compilation treats target-union
text as one selector rather than independent candidate counts. This general
selection issue predates the new GeoLookup dispatch; similar errors are not
being merged into the Geo database root cause. Scope and fix not completed.
No changes to official inputs/expectations. Remaining union scope HELD.
No permanent passing regression or independent closure claimed; raw
counterexample and replay preserved for follow-up.
