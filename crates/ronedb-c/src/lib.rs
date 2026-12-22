// Copyright (c) 2026-present, Aldianokto

//! C API for ronedb.
//!
//! Keys and values are plain bytes, and tables are named at runtime, so that any language able to
//! call C functions can use the database. Every function returns a status code, and the message
//! of the last failure on the calling thread is available from `ronedb_last_error`. The matching
//! header is `include/ronedb.h`.
//!
//! Each `ronedb_put` and `ronedb_delete` is its own transaction that is committed before it
//! returns. A table is created the first time it is written to.

use ronedb::{Database, ReadableDatabase, ReadableTable, TableDefinition, TableError};
use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char, c_int};
use std::fmt::Display;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::{ptr, slice};

/// The call succeeded
pub const RONEDB_OK: c_int = 0;
/// The key, or the table it would be in, does not exist
pub const RONEDB_NOT_FOUND: c_int = 1;
/// The database reported an error, see `ronedb_last_error`
pub const RONEDB_ERROR: c_int = -1;
/// An argument was null, or was not valid UTF-8 where text is expected
pub const RONEDB_INVALID_ARGUMENT: c_int = -2;
/// The library panicked internally, see `ronedb_last_error`
pub const RONEDB_PANIC: c_int = -3;

/// An open database. C sees it only as a pointer to an opaque struct.
pub struct RonedbDb {
    inner: Database,
}

enum Failure {
    Invalid(String),
    Error(String),
}

fn invalid(message: &str) -> Failure {
    Failure::Invalid(message.to_string())
}

fn db_error(error: impl Display) -> Failure {
    Failure::Error(error.to_string())
}

thread_local! {
    static LAST_ERROR: RefCell<Option<CString>> = const { RefCell::new(None) };
}

fn set_last_error(message: Option<&str>) {
    let value = message.map(|m| CString::new(m.replace('\0', " ")).unwrap_or_default());
    LAST_ERROR.with(|slot| *slot.borrow_mut() = value);
}

/// Runs `body`, turning its result, and any panic, into a status code. Panics must not unwind
/// into the caller, which is not Rust.
fn run(body: impl FnOnce() -> Result<c_int, Failure>) -> c_int {
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(Ok(code)) => {
            set_last_error(None);
            code
        }
        Ok(Err(Failure::Invalid(message))) => {
            set_last_error(Some(&message));
            RONEDB_INVALID_ARGUMENT
        }
        Ok(Err(Failure::Error(message))) => {
            set_last_error(Some(&message));
            RONEDB_ERROR
        }
        Err(_) => {
            set_last_error(Some("ronedb panicked internally"));
            RONEDB_PANIC
        }
    }
}

unsafe fn text<'a>(value: *const c_char, what: &str) -> Result<&'a str, Failure> {
    if value.is_null() {
        return Err(Failure::Invalid(format!("{what} is null")));
    }
    unsafe { CStr::from_ptr(value) }
        .to_str()
        .map_err(|_| Failure::Invalid(format!("{what} is not valid UTF-8")))
}

unsafe fn bytes<'a>(value: *const u8, len: usize, what: &str) -> Result<&'a [u8], Failure> {
    if len == 0 {
        Ok(&[])
    } else if value.is_null() {
        Err(Failure::Invalid(format!("{what} is null")))
    } else {
        Ok(unsafe { slice::from_raw_parts(value, len) })
    }
}

unsafe fn database<'a>(db: *mut RonedbDb) -> Result<&'a Database, Failure> {
    if db.is_null() {
        Err(invalid("db is null"))
    } else {
        Ok(unsafe { &(*db).inner })
    }
}

/// Opens the database file at `path`, creating it if it does not exist.
///
/// On success `*out_db` is set to the new handle, which must be released with `ronedb_close`.
/// On failure it is set to null.
///
/// # Safety
///
/// `path` must be a valid null-terminated string and `out_db` must be valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ronedb_open(path: *const c_char, out_db: *mut *mut RonedbDb) -> c_int {
    run(|| {
        if out_db.is_null() {
            return Err(invalid("out_db is null"));
        }
        unsafe { *out_db = ptr::null_mut() };
        let path = unsafe { text(path, "path")? };
        let inner = Database::create(path).map_err(db_error)?;
        unsafe { *out_db = Box::into_raw(Box::new(RonedbDb { inner })) };
        Ok(RONEDB_OK)
    })
}

/// Closes the database and releases the handle. Passing null does nothing.
///
/// The handle is released even when an error is returned, and must not be used afterwards.
///
/// # Safety
///
/// `db` must be null, or a handle from `ronedb_open` that has not been closed. No other call on
/// it may run at the same time.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ronedb_close(db: *mut RonedbDb) -> c_int {
    run(|| {
        if db.is_null() {
            return Ok(RONEDB_OK);
        }
        let RonedbDb { inner } = *unsafe { Box::from_raw(db) };
        inner.close().map_err(db_error)?;
        Ok(RONEDB_OK)
    })
}

/// Stores `value` under `key` in `table`, replacing any earlier value, and commits.
///
/// # Safety
///
/// `db` must be an open handle, `table` a null-terminated string, and `key` and `value` valid for
/// reads of `key_len` and `value_len` bytes. They may be null only if their length is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ronedb_put(
    db: *mut RonedbDb,
    table: *const c_char,
    key: *const u8,
    key_len: usize,
    value: *const u8,
    value_len: usize,
) -> c_int {
    run(|| {
        let db = unsafe { database(db)? };
        let name = unsafe { text(table, "table")? };
        let key = unsafe { bytes(key, key_len, "key")? };
        let value = unsafe { bytes(value, value_len, "value")? };
        let definition: TableDefinition<&[u8], &[u8]> = TableDefinition::new(name);

        let txn = db.begin_write().map_err(db_error)?;
        {
            let mut table = txn.open_table(definition).map_err(db_error)?;
            table.insert(&key, &value).map_err(db_error)?;
        }
        txn.commit().map_err(db_error)?;
        Ok(RONEDB_OK)
    })
}

/// Looks up `key` in `table`.
///
/// Returns `RONEDB_OK` and sets `*out_value` and `*out_len` to a copy of the value, which must be
/// released with `ronedb_free`. Returns `RONEDB_NOT_FOUND` if there is no such key or table, with
/// `*out_value` set to null and `*out_len` to 0.
///
/// # Safety
///
/// `db` must be an open handle, `table` a null-terminated string, `key` valid for reads of
/// `key_len` bytes (or null if it is 0), and `out_value` and `out_len` valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ronedb_get(
    db: *mut RonedbDb,
    table: *const c_char,
    key: *const u8,
    key_len: usize,
    out_value: *mut *mut u8,
    out_len: *mut usize,
) -> c_int {
    run(|| {
        if out_value.is_null() || out_len.is_null() {
            return Err(invalid("out_value or out_len is null"));
        }
        unsafe {
            *out_value = ptr::null_mut();
            *out_len = 0;
        }
        let db = unsafe { database(db)? };
        let name = unsafe { text(table, "table")? };
        let key = unsafe { bytes(key, key_len, "key")? };
        let definition: TableDefinition<&[u8], &[u8]> = TableDefinition::new(name);

        let txn = db.begin_read().map_err(db_error)?;
        let table = match txn.open_table(definition) {
            Ok(table) => table,
            Err(TableError::TableDoesNotExist(_)) => return Ok(RONEDB_NOT_FOUND),
            Err(error) => return Err(db_error(error)),
        };
        let found = table.get(&key).map_err(db_error)?;
        match found {
            None => Ok(RONEDB_NOT_FOUND),
            Some(guard) => {
                let copy: Box<[u8]> = guard.value().to_vec().into_boxed_slice();
                let len = copy.len();
                unsafe {
                    *out_value = Box::into_raw(copy).cast::<u8>();
                    *out_len = len;
                }
                Ok(RONEDB_OK)
            }
        }
    })
}

/// Removes `key` from `table` and commits.
///
/// Returns `RONEDB_OK` if the key was removed and `RONEDB_NOT_FOUND` if it was not there.
///
/// # Safety
///
/// `db` must be an open handle, `table` a null-terminated string, and `key` valid for reads of
/// `key_len` bytes (or null if it is 0).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ronedb_delete(
    db: *mut RonedbDb,
    table: *const c_char,
    key: *const u8,
    key_len: usize,
) -> c_int {
    run(|| {
        let db = unsafe { database(db)? };
        let name = unsafe { text(table, "table")? };
        let key = unsafe { bytes(key, key_len, "key")? };
        let definition: TableDefinition<&[u8], &[u8]> = TableDefinition::new(name);

        let txn = db.begin_write().map_err(db_error)?;
        let existed = {
            let mut table = txn.open_table(definition).map_err(db_error)?;
            let removed = table.remove(&key).map_err(db_error)?;
            removed.is_some()
        };
        if existed {
            txn.commit().map_err(db_error)?;
            Ok(RONEDB_OK)
        } else {
            txn.abort().map_err(db_error)?;
            Ok(RONEDB_NOT_FOUND)
        }
    })
}

/// Releases a value returned by `ronedb_get`. Passing null does nothing.
///
/// # Safety
///
/// `ptr` and `len` must be exactly the pair that `ronedb_get` returned, and be freed only once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ronedb_free(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(ptr, len)) });
    }
}

/// The message of the last failed call on this thread, or null if the last call succeeded.
///
/// The string belongs to the library, and is valid until the next call on the same thread.
#[unsafe(no_mangle)]
pub extern "C" fn ronedb_last_error() -> *const c_char {
    LAST_ERROR.with(|slot| slot.borrow().as_ref().map_or(ptr::null(), |m| m.as_ptr()))
}

/// The version of the library, as a static null-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn ronedb_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path_of(file: &tempfile::NamedTempFile) -> CString {
        CString::new(file.path().to_str().unwrap()).unwrap()
    }

    unsafe fn get(db: *mut RonedbDb, table: &CStr, key: &[u8]) -> (c_int, Option<Vec<u8>>) {
        let mut out: *mut u8 = ptr::null_mut();
        let mut out_len = 0usize;
        let code = unsafe {
            ronedb_get(db, table.as_ptr(), key.as_ptr(), key.len(), &mut out, &mut out_len)
        };
        if out.is_null() {
            return (code, None);
        }
        let value = unsafe { slice::from_raw_parts(out, out_len) }.to_vec();
        unsafe { ronedb_free(out, out_len) };
        (code, Some(value))
    }

    #[test]
    fn put_get_delete() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let path = path_of(&file);
        let table = CString::new("people").unwrap();
        let mut db: *mut RonedbDb = ptr::null_mut();
        unsafe {
            assert_eq!(ronedb_open(path.as_ptr(), &mut db), RONEDB_OK);
            assert!(!db.is_null());

            let (code, value) = get(db, &table, b"nama");
            assert_eq!((code, value), (RONEDB_NOT_FOUND, None));

            let key = b"nama";
            let value = b"ronedb";
            let code = ronedb_put(db, table.as_ptr(), key.as_ptr(), key.len(), value.as_ptr(), value.len());
            assert_eq!(code, RONEDB_OK);
            let (code, found) = get(db, &table, key);
            assert_eq!(code, RONEDB_OK);
            assert_eq!(found.as_deref(), Some(&value[..]));

            let code = ronedb_put(db, table.as_ptr(), key.as_ptr(), key.len(), ptr::null(), 0);
            assert_eq!(code, RONEDB_OK);
            let (code, found) = get(db, &table, key);
            assert_eq!(code, RONEDB_OK);
            assert_eq!(found, Some(Vec::new()));

            assert_eq!(ronedb_delete(db, table.as_ptr(), key.as_ptr(), key.len()), RONEDB_OK);
            assert_eq!(ronedb_delete(db, table.as_ptr(), key.as_ptr(), key.len()), RONEDB_NOT_FOUND);
            let (code, found) = get(db, &table, key);
            assert_eq!((code, found), (RONEDB_NOT_FOUND, None));

            assert_eq!(ronedb_close(db), RONEDB_OK);
        }
    }

    #[test]
    fn data_survives_reopen() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let path = path_of(&file);
        let table = CString::new("t").unwrap();
        let key = b"k";
        let value = b"v";
        let mut db: *mut RonedbDb = ptr::null_mut();
        unsafe {
            assert_eq!(ronedb_open(path.as_ptr(), &mut db), RONEDB_OK);
            let code = ronedb_put(db, table.as_ptr(), key.as_ptr(), key.len(), value.as_ptr(), value.len());
            assert_eq!(code, RONEDB_OK);
            assert_eq!(ronedb_close(db), RONEDB_OK);

            assert_eq!(ronedb_open(path.as_ptr(), &mut db), RONEDB_OK);
            let (code, found) = get(db, &table, key);
            assert_eq!(code, RONEDB_OK);
            assert_eq!(found.as_deref(), Some(&value[..]));
            assert_eq!(ronedb_close(db), RONEDB_OK);
        }
    }

    #[test]
    fn errors_are_reported() {
        unsafe {
            let mut db: *mut RonedbDb = ptr::null_mut();
            let missing = CString::new("/nonexistent-directory/db.ronedb").unwrap();
            assert_eq!(ronedb_open(missing.as_ptr(), &mut db), RONEDB_ERROR);
            assert!(db.is_null());
            assert!(!ronedb_last_error().is_null());

            assert_eq!(ronedb_open(ptr::null(), &mut db), RONEDB_INVALID_ARGUMENT);
            assert_eq!(ronedb_open(missing.as_ptr(), ptr::null_mut()), RONEDB_INVALID_ARGUMENT);

            let table = CString::new("t").unwrap();
            let code = ronedb_put(ptr::null_mut(), table.as_ptr(), ptr::null(), 0, ptr::null(), 0);
            assert_eq!(code, RONEDB_INVALID_ARGUMENT);

            assert_eq!(ronedb_close(ptr::null_mut()), RONEDB_OK);
            assert!(ronedb_last_error().is_null());
            ronedb_free(ptr::null_mut(), 0);
            assert!(!ronedb_version().is_null());
        }
    }
}
