# Local GEO lookup native requirements

`SecGeoLookupDb` accepts local MaxMind DB files through libmaxminddb and legacy
GeoIP City Rev1 (`GeoIPCity.dat`) files through the system `libGeoIP` library.
The legacy reader is restricted to the city database edition; country-only
GeoIP files and unrecognized formats are rejected. Lookup accepts numeric IP
addresses only and does not perform name resolution or network access.

Building `modsec` requires the libmaxminddb and GeoIP development headers and
linkable libraries (`maxminddb` and `GeoIP`). The legacy implementation uses
GeoIP's `GeoIP_open`, `GeoIP_record_by_addr`, `GeoIPRecord_delete`, and
`GeoIP_delete` APIs. GeoIP is distributed under LGPL-2.1-or-later; libmaxminddb
is Apache-2.0. These are native system dependencies, not Cargo dependencies,
so Cargo.lock does not pin or install them. Packaging must provide compatible
libraries and satisfy their respective license notices and relinking terms.

The native adapter snapshots the configured file into an anonymous temporary
file at load time. GeoIP's memory-cache mode loads the legacy database into the
owned handle; each returned record is copied into bounded result storage before
it is released. A per-database Rust mutex serializes lookups and copying. The
current snapshot adapter uses POSIX temporary-file APIs and `/proc/self/fd`,
so the native GEO backend is currently Linux-specific. No claim of portability
to non-Linux targets is made; such a port must provide equivalent immutable
snapshot semantics and rerun the GEO lifecycle/concurrency tests.

The legacy GEO regression uses the installed Appendix A fixture at
`/opt/modsecurity-3.0.17/test/test-cases/data/geo/GeoIPCity.dat`. The database
is not included in this repository or redistributed by this project. The test
verifies its SHA-256 before use; it requires the Appendix A source installation
and is not self-contained on arbitrary developer machines.
