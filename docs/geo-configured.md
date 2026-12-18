# Configured local geolocation

Linux builds now require the system libmaxminddb development package (measured:
1.12.2). No production code links libmodsecurity. Configure an ordinary local file:

    SecGeoLookupDb /path/to/city.mmdb
    SecRule REQUEST_HEADERS:X-Address "@geoLookup" "id:101,phase:1,pass"
    SecRule GEO:COUNTRY_CODE "@streq BR" "id:102,phase:1,deny,status:403"

Paths are unquoted, one operand, relative to the configuration's source directory
(or the current directory for anonymous text). Loading fails with a typed cause
if the file cannot be read as MaxMind format. GeoIP .dat is **not implemented**,
not silently simulated or ignored.

The database is snapshotted into an anonymous temporary file and mapped by
libmaxminddb. Subsequent replacement/truncation of the original is safe. Linux
/proc/self/fd and writable temporary storage are required. Each compiled
ruleset owns its database; cloning shares an immutable handle. Existing
transactions retain that ruleset's snapshot. Concurrent lookup has no global lock.
A per-database mutex serializes native lookup and copying of record bytes on
the same handle; separate databases remain independent. This preserves Send +
Sync without relying on libmaxminddb concurrent lookup support. A poisoned mutex
is recovered: unwinding Rust code cannot leave an in-progress native call or
change the immutable snapshot. Returned fields are owned and outlive the database.

Only numeric IPv4/IPv6 inputs are accepted; names/invalid bytes are misses and
never trigger resolution or traffic. This deliberately excludes native hostname
resolution. Successful lookup updates transaction-local GEO fields; misses do
not clear prior fields. New transactions start empty. Available database fields:
COUNTRY_CODE, COUNTRY_NAME, COUNTRY_CONTINENT, CITY, POSTAL_CODE, LATITUDE, LONGITUDE.
Coordinates use six decimal places. Whole GEO and ordinary literal GEO:member targets (with literal or whole-family exclusions),
canonical GEO:member matched-variable identity, message macros %{GEO.member}, and Transaction::geo_value can read the values.
GeoDatabase::open/lookup also provide synchronous standalone access.

Remaining scope is **HELD/open**, not compatibility: legacy GeoIP, pattern/count GEO targets (ordinary pattern selectors explicitly reject),
multi-hit traversal/action ordering,
all macro contexts, native process-global singleton/reload behavior, unusual
nonempty operator tails, full diagnostics/audit parity and other platform builds.

Run cargo test -p modsec --test label_semantics geo_lookup --locked and
bash verification/geo-configured/reproduce.sh offline in the supplied image.
The latter pairs fixture-only public API results and checks known-answer and
negative controls. See the evidence README and GEO-LOOKUP-PROFILE-001.

Whole/literal exclusion replay: `bash verification/geo-selectors/reproduce.sh`.
Seven selectors each run six independent fixture-only transactions, including
missing fields and exclusion negative controls. This is bounded evidence, not
full selector, macro, logging or profile compatibility.
