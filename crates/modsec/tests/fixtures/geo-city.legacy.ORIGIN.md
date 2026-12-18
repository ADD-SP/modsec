# Provenance of the Appendix A legacy GeoIP City test fixture

Unmodified `test/test-cases/data/geo/GeoIPCity.dat` from the official
ModSecurity v3.0.17 source archive. It is **not checked into this repository**;
the integration test reads the Appendix A installation directly from
`/opt/modsecurity-3.0.17/test/test-cases/data/geo/GeoIPCity.dat` and verifies
the recorded digest. This note documents provenance only. No claim is made
about separate redistribution rights for the database.
SHA-256: 53a17782d60818a1860fb9a8a140dc6fc6807f02b01aef6f75c15e0f8bfa1583.
Archive SHA-256: f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.
The official source archive's adjacent `README.txt` attributes the data to
`https://github.com/maxmind/geoip-api-php/tree/master/tests`. That archive
contains no separate per-file redistribution terms; see the PR discussion for
this unresolved provenance/licensing limitation.
