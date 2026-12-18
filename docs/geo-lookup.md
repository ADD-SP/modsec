# Geolocation lookup: bounded support

The engine accepts parameterless `@geoLookup` (ASCII case-insensitive, optional
trailing spaces). Without a configured geolocation database, a present candidate
is a nonmatch; `!@geoLookup` matches. A missing candidate does not match either
form. Inputs are bytes; the operator performs no address/name resolution.

`SecGeoLookupDb` is explicitly unsupported, not silently ignored. Database-backed
lookup, GEO fields and nonempty operator tails remain unimplemented. The supplied
native v3.0.17 profile has both GeoIP and MaxMind support and can load the supplied
local test databases; this Rust slice must not be described as a no-backend
native profile or as complete geolocation compatibility.

Run `cargo test -p modsec --locked --test label_semantics geo_lookup` for permanent
regressions and `bash verification/geo-profile/reproduce.sh` for offline native
measurements. See `verification/gaps/GEO-LOOKUP-PROFILE-001.md` for exact scope,
raw evidence and HELD work. No real addresses, network or invented database
verdicts are used.

Configured MaxMind support supersedes the original unconfigured-only limitation; see [configured guide](geo-configured.md). Legacy GeoIP and other held scopes remain open.

Unconfigured lookup also accepts individual header and TX count targets,
including zero counts, through ordinary transformations and negation. Count
unions, configured counts and other count families are not claimed compatible.
Replay: `bash verification/geo-profile/count-reproduce.sh`; scope and evidence:
`verification/geo-profile/COUNT.md`.
