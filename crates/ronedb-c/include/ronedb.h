/* Copyright (c) 2026-present, Aldianokto */

/*
 * C API for ronedb.
 *
 * Keys and values are plain bytes and tables are named at runtime. Every function returns a status
 * code, and ronedb_last_error() gives the message of the last failure on the calling thread.
 *
 * Each ronedb_put() and ronedb_delete() is its own transaction, committed before it returns. A
 * table is created the first time it is written to.
 *
 * A handle may be shared between threads, but ronedb_close() must not run while another call is
 * using the same handle.
 */

#ifndef RONEDB_H
#define RONEDB_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Status codes */
#define RONEDB_OK 0               /* The call succeeded */
#define RONEDB_NOT_FOUND 1        /* The key, or the table it would be in, does not exist */
#define RONEDB_ERROR (-1)         /* The database reported an error, see ronedb_last_error() */
#define RONEDB_INVALID_ARGUMENT (-2) /* A null argument, or text that is not valid UTF-8 */
#define RONEDB_PANIC (-3)         /* The library failed internally, see ronedb_last_error() */

/* An open database. Only ever used through a pointer. */
typedef struct RonedbDb RonedbDb;

/*
 * Opens the database file at `path`, creating it if it does not exist.
 * On success *out_db is the new handle, to be released with ronedb_close(). On failure it is NULL.
 */
int ronedb_open(const char *path, RonedbDb **out_db);

/*
 * Closes the database and releases the handle. NULL does nothing. The handle is released even if
 * an error is returned, and must not be used afterwards.
 */
int ronedb_close(RonedbDb *db);

/*
 * Stores `value` under `key` in `table`, replacing any earlier value, and commits.
 * `key` and `value` may be NULL only if their length is 0.
 */
int ronedb_put(RonedbDb *db, const char *table,
               const uint8_t *key, size_t key_len,
               const uint8_t *value, size_t value_len);

/*
 * Looks up `key` in `table`.
 * Returns RONEDB_OK with a copy of the value in *out_value and its length in *out_len, to be
 * released with ronedb_free() (also when the length is 0). Returns RONEDB_NOT_FOUND if there is no
 * such key or table, with *out_value set to NULL and *out_len to 0.
 */
int ronedb_get(RonedbDb *db, const char *table,
               const uint8_t *key, size_t key_len,
               uint8_t **out_value, size_t *out_len);

/*
 * Removes `key` from `table` and commits.
 * Returns RONEDB_OK if the key was removed and RONEDB_NOT_FOUND if it was not there.
 */
int ronedb_delete(RonedbDb *db, const char *table,
                  const uint8_t *key, size_t key_len);

/*
 * Releases a value returned by ronedb_get(). Pass the same pointer and length that it returned,
 * once. NULL does nothing. Do not use free() for this.
 */
void ronedb_free(uint8_t *ptr, size_t len);

/*
 * The message of the last failed call on this thread, or NULL if the last call succeeded. The
 * string belongs to the library and is valid until the next call on the same thread.
 */
const char *ronedb_last_error(void);

/* The version of the library, as a static string. */
const char *ronedb_version(void);

#ifdef __cplusplus
}
#endif

#endif /* RONEDB_H */
