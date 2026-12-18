/* Private ABI: libmaxminddb owns the mapping; no resolver or global state. */
#include <maxminddb.h>
#include <arpa/inet.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <unistd.h>

struct modsec_geo_field { const unsigned char *data; size_t len; };
struct modsec_geo_result {
    struct modsec_geo_field text[5];
    double coordinates[2];
    unsigned int coordinate_mask;
};

void *modsec_geo_open(const char *path, int *status) {
    MMDB_s *db = calloc(1, sizeof(*db));
    if (!db) { *status = MMDB_OUT_OF_MEMORY_ERROR; return NULL; }
    /* Snapshot into an anonymous file: callers may replace/truncate the source
       safely after open. The mapped inode has no externally mutable pathname. */
    FILE *source = fopen(path, "rb");
    FILE *snapshot = source ? tmpfile() : NULL;
    if (!snapshot) {
        if (source) fclose(source);
        free(db); *status = MMDB_FILE_OPEN_ERROR; return NULL;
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
    fclose(snapshot);
    if (*status != MMDB_SUCCESS) { free(db); return NULL; }
    return db;
}
void modsec_geo_close(void *handle) {
    MMDB_close(handle);
    free(handle);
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
    MMDB_lookup_result_s result = MMDB_lookup_sockaddr(handle,
        (const struct sockaddr *)&storage, &error);
    if (error) return -error;
    if (!result.found_entry) return 0;
    const char *paths[7][4] = {
        {"country", "iso_code", NULL}, {"country", "names", "en", NULL},
        {"continent", "names", "en", NULL}, {"city", "names", "en", NULL},
        {"postal", "code", NULL}, {"location", "latitude", NULL},
        {"location", "longitude", NULL}
    };
    memset(out, 0, sizeof(*out));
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
