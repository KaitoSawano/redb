# ronedb-c

C API for ronedb, so the database can be used from any language that can call C functions.
Keys and values are plain bytes and tables are named at runtime. The header is
[`include/ronedb.h`](include/ronedb.h).

## Build

```sh
cargo build -p ronedb-c --release
```

This produces a shared library (`libronedb_c.so`, `libronedb_c.dylib` or `ronedb_c.dll`) and a
static library (`libronedb_c.a`) in `target/release`.

## Try the C example

```sh
gcc crates/ronedb-c/examples/example.c -Icrates/ronedb-c/include \
    -Ltarget/release -lronedb_c -o example
LD_LIBRARY_PATH=target/release ./example
```

If you link the static library, add `-lpthread -ldl -lm` on Linux.

## Calling it from other languages

| Language | Mechanism |
|---|---|
| Go | cgo |
| Java, Kotlin | JNI, JNA or Panama |
| C#, .NET | P/Invoke |
| Node.js | N-API |
| Python | ctypes or cffi |
| PHP, Ruby, Lua | built-in FFI |

Each one loads the library and declares the functions from the header.

## Behaviour

* Each `ronedb_put` and `ronedb_delete` is its own transaction and is committed before it returns.
* A table is created the first time it is written to.
* A value returned by `ronedb_get` is a copy, released with `ronedb_free`.
* Panics never reach the caller. They are returned as `RONEDB_PANIC`.
* A database file can be open in one process at a time.

## Test

```sh
cargo test -p ronedb-c
```
