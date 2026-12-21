# ronedb

Python bindings for [ronedb](https://github.com/cberner/redb), a simple, portable, high-performance,
ACID, embedded key-value store.

The bindings use the same file format as the Rust crate, so a database can be read and written
from both languages.

```bash
pip install ronedb
```

Requires Python 3.12 or later.

```python
import ronedb

TABLE = ronedb.TableDefinition("my_data", ronedb.str, ronedb.u64)

with ronedb.Database.create("my_db.ronedb") as db:
    with db.begin_write() as txn:
        table = txn.open_table(TABLE)
        table["my_key"] = 123

    read_txn = db.begin_read()
    table = read_txn.open_table(TABLE)
    assert table["my_key"] == 123
```

Leaving the `with` block closes the database, as `close()` does. Close every database you open
rather than leaving it to the garbage collector: a process can exit without collecting it, for
example through `os._exit()`, as `multiprocessing` workers started with `fork` do, or while a
daemon thread still uses it. The file is then left needing a repair. The next writer to open it
repairs it, and until then `ronedb.open_read_only()` raises `ronedb.RepairAborted`.

## Features
* Tables support `table[key]`, `table[key] = value`, `del table[key]`, `key in table` and
  `len(table)` as a `dict` does, along with `get()`, `range()`, `first()`, `last()`,
  `pop_first()`, `pop_last()` and `retain()`. Iterating a table, or a `range()` of it, yields
  `(key, value)` pairs in key order
* Fully ACID-compliant transactions. Leaving a `with db.begin_write()` block commits the
  transaction, or aborts it if an exception was raised
* Concurrent readers and a writer, in one process or in several
* Savepoints and rollbacks
* Compaction and integrity checking

## Types
Keys and values are typed. The types are `ronedb.bytes`, `ronedb.str`, `ronedb.bool`, `ronedb.u64`,
`ronedb.i64`, `ronedb.u128`, `ronedb.i128`, and `ronedb.f64`. `f64` can only be used for values, since
floats have no total order. The Python builtins `bytes`, `str`, `bool` and `float` can be used in
place of the ronedb type of the same name. Keys are sorted in ronedb's order: integers numerically,
`bytes` and `str` lexicographically.

## Multiple processes
One process can open a database for writing with `ronedb.open()` while any number of other
processes open it for reading with `ronedb.open_read_only()`. Each read transaction sees the latest
commit.

To allow more than one writer process, open the database with `concurrency=ronedb.MultiWriter` in
every process. Write transactions run one at a time, across processes as within one:
`begin_write()` waits while another is in progress. Waiting writers are not served in order, so a
writer that begins again as soon as it commits can keep the others waiting.

```python
import ronedb

db = ronedb.open("my_db.ronedb", concurrency=ronedb.MultiWriter)
```

A database, and the transactions and tables opened from it, belong to the process that opened
it. A forked child, such as a `multiprocessing` worker started with `fork`, must open the database
itself: using an inherited one raises `ronedb.UsedAfterFork`.

## Development
The bindings are built with [maturin](https://www.maturin.rs) and developed with
[uv](https://docs.astral.sh/uv/), which installs maturin and the test dependencies itself.
`just install_py` builds the bindings into `crates/ronedb-python/.venv`, `just test_py` runs the
tests, and `just fuzz_py` runs the Hypothesis-based fuzzer.

## License

Licensed under either of the Apache License, Version 2.0 or the MIT License, at your option.
