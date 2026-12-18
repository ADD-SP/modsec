/* Private ABI: libmaxminddb owns the mapping; no resolver or global state. */
#include <maxminddb.h>
#include <arpa/inet.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <unistd.h>
#include <GeoIP.h>
#include <GeoIPCity.h>

struct modsec_geo_handle { int kind; void *db; };

struct modsec_geo_field { const unsigned char *data; size_t len; };
struct modsec_geo_result {
    struct modsec_geo_field text[9];
    /* Keeps legacy record strings alive until Rust has copied this result. */
    unsigned char text_storage[9][256];
    double coordinates[2];
    unsigned int coordinate_mask;
};

void *modsec_geo_open(const char *path, int *status) {
    struct modsec_geo_handle *handle = calloc(1, sizeof(*handle));
    if (!handle) { *status = MMDB_OUT_OF_MEMORY_ERROR; return NULL; }
    MMDB_s *db = calloc(1, sizeof(*db));
    if (!db) { free(handle); *status = MMDB_OUT_OF_MEMORY_ERROR; return NULL; }
    /* Snapshot into an anonymous file: callers may replace/truncate the source
       safely after open. The mapped inode has no externally mutable pathname. */
    FILE *source = fopen(path, "rb");
    FILE *snapshot = source ? tmpfile() : NULL;
    if (!snapshot) {
        if (source) fclose(source);
        free(db);
        free(handle); *status = MMDB_FILE_OPEN_ERROR; return NULL;
    }
    unsigned char buffer[16384];
    size_t count;
    int failed = 0;
    while ((count = fread(buffer, 1, sizeof(buffer), source)) != 0) {
        if (fwrite(buffer, 1, count, snapshot) != count) { failed = 1; break; }
    }
    failed |= ferror(source) != 0;
    fclose(source);
    failed |= fflush(snapshot) != 0;
    char private_path[64];
    snprintf(private_path, sizeof(private_path), "/proc/self/fd/%d", fileno(snapshot));
    *status = failed ? MMDB_IO_ERROR : MMDB_open(private_path, MMDB_MODE_MMAP, db);
    if (*status != MMDB_SUCCESS) {
        free(db);
        /* Only try legacy parsing from the completed private snapshot. */
        GeoIP *legacy = failed ? NULL : GeoIP_open(private_path, GEOIP_MEMORY_CACHE);
        fclose(snapshot);
        if (legacy && GeoIP_database_edition(legacy) == GEOIP_CITY_EDITION_REV1) {
            handle->kind = 1; handle->db = legacy; *status = 0; return handle;
        }
        if (legacy) GeoIP_delete(legacy);
        free(handle); return NULL;
    }
    fclose(snapshot);
    handle->db = db;
    return handle;
}
void modsec_geo_close(void *handle) {
    struct modsec_geo_handle *h = handle;
    if (h->kind) GeoIP_delete(h->db);
    else { MMDB_close(h->db); free(h->db); }
    free(h);
}
int modsec_geo_lookup(const void *handle, const char *address,
                      struct modsec_geo_result *out) {
    struct sockaddr_storage storage;
    memset(&storage, 0, sizeof(storage));
    struct sockaddr_in *v4 = (struct sockaddr_in *)&storage;
    struct sockaddr_in6 *v6 = (struct sockaddr_in6 *)&storage;
    if (inet_pton(AF_INET, address, &v4->sin_addr) == 1) {
        v4->sin_family = AF_INET;
    } else if (inet_pton(AF_INET6, address, &v6->sin6_addr) == 1) {
        v6->sin6_family = AF_INET6;
    } else { return 0; }
    int error = 0;
    struct modsec_geo_handle *h = (struct modsec_geo_handle *)handle;
    memset(out, 0, sizeof(*out));
    if (h->kind) {
        GeoIPRecord *r = GeoIP_record_by_addr((GeoIP *)h->db, address);
        if (!r) return 0;
        const char *values[5] = {r->country_code, r->country_name,
            r->continent_code, r->city, r->postal_code};
        for (int i = 0; i < 5; ++i) if (values[i]) {
            size_t len = strnlen(values[i], sizeof(out->text_storage[i]));
            if (len == sizeof(out->text_storage[i])) {
                GeoIPRecord_delete(r);
                return -MMDB_INVALID_DATA_ERROR;
            }
            memcpy(out->text_storage[i], values[i], len);
            out->text[i].data = out->text_storage[i];
            out->text[i].len = len;
        }
        int country_id = r->country_code ? GeoIP_id_by_code(r->country_code) : 0;
        const char *country_code3 = country_id > 0 && country_id < 256
            ? GeoIP_country_code3[country_id] : NULL;
        const char *region = GeoIP_region_name_by_code(r->country_code, r->region);
        const char *extra[2] = {country_code3, region};
        for (int i = 0; i < 2; ++i) if (extra[i]) {
            size_t len = strnlen(extra[i], sizeof(out->text_storage[i + 5]));
            if (len == sizeof(out->text_storage[i + 5])) {
                GeoIPRecord_delete(r);
                return -MMDB_INVALID_DATA_ERROR;
            }
            memcpy(out->text_storage[i + 5], extra[i], len);
            out->text[i + 5].data = out->text_storage[i + 5];
            out->text[i + 5].len = len;
        }
        const int numeric[2] = {r->area_code, r->dma_code};
        for (int i = 0; i < 2; ++i) if (numeric[i] > 0) {
            int len = snprintf((char *)out->text_storage[i + 7],
                               sizeof(out->text_storage[i + 7]), "%d", numeric[i]);
            if (len < 0 || (size_t)len >= sizeof(out->text_storage[i + 7])) {
                GeoIPRecord_delete(r);
                return -MMDB_INVALID_DATA_ERROR;
            }
            out->text[i + 7].data = out->text_storage[i + 7];
            out->text[i + 7].len = (size_t)len;
        }
        /* GeoIPRecord provides both numeric fields but no presence bits; zero
           is valid data (notably the geographic origin), so preserve both. */
        out->coordinates[0] = r->latitude; out->coordinates[1] = r->longitude;
        out->coordinate_mask = 3;
        GeoIPRecord_delete(r);
        return 1;
    }
    MMDB_lookup_result_s result = MMDB_lookup_sockaddr(h->db,
        (const struct sockaddr *)&storage, &error);
    if (error) return -error;
    if (!result.found_entry) return 0;
    const char *paths[7][4] = {
        {"country", "iso_code", NULL}, {"country", "names", "en", NULL},
        {"continent", "names", "en", NULL}, {"city", "names", "en", NULL},
        {"postal", "code", NULL}, {"location", "latitude", NULL},
        {"location", "longitude", NULL}
    };
    for (unsigned int i = 0; i < 7; ++i) {
        MMDB_entry_data_s value;
        int status = MMDB_aget_value(&result.entry, &value, paths[i]);
        if (status == MMDB_LOOKUP_PATH_DOES_NOT_MATCH_DATA_ERROR) continue;
        if (status != MMDB_SUCCESS) return -status;
        if (!value.has_data) continue;
        if (i < 5) {
            if (value.type != MMDB_DATA_TYPE_UTF8_STRING)
                return -MMDB_INVALID_DATA_ERROR;
            out->text[i].data = (const unsigned char *)value.utf8_string;
            out->text[i].len = value.data_size;
        } else {
            if (value.type != MMDB_DATA_TYPE_DOUBLE)
                return -MMDB_INVALID_DATA_ERROR;
            out->coordinates[i - 5] = value.double_value;
            out->coordinate_mask |= 1U << (i - 5);
        }
    }
    return 1;
}
