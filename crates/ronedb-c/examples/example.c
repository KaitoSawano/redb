/* Copyright (c) 2026-present, Aldianokto */

#include <stdio.h>
#include <string.h>

#include "ronedb.h"

static int check(int code, const char *what) {
    if (code < 0) {
        const char *message = ronedb_last_error();
        fprintf(stderr, "%s failed: %s\n", what, message ? message : "unknown error");
        return 1;
    }
    return 0;
}

int main(void) {
    printf("ronedb %s\n", ronedb_version());

    RonedbDb *db = NULL;
    if (check(ronedb_open("example.ronedb", &db), "open")) {
        return 1;
    }

    const char *table = "people";
    const char *key = "nama";
    const char *value = "Ronedb";

    if (check(ronedb_put(db, table, (const uint8_t *)key, strlen(key),
                         (const uint8_t *)value, strlen(value)), "put")) {
        ronedb_close(db);
        return 1;
    }

    uint8_t *out = NULL;
    size_t out_len = 0;
    int code = ronedb_get(db, table, (const uint8_t *)key, strlen(key), &out, &out_len);
    if (check(code, "get")) {
        ronedb_close(db);
        return 1;
    }
    if (code == RONEDB_OK) {
        printf("%s = %.*s\n", key, (int)out_len, (const char *)out);
        ronedb_free(out, out_len);
    }

    code = ronedb_delete(db, table, (const uint8_t *)key, strlen(key));
    if (check(code, "delete")) {
        ronedb_close(db);
        return 1;
    }
    printf("delete: %s\n", code == RONEDB_OK ? "removed" : "key was not there");

    return check(ronedb_close(db), "close");
}
