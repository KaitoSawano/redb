// Copyright (c) 2026-present, Aldianokto

//! Tests for `#[ronedb(crate = "...")]`, which names the crate the implementations are generated
//! for when it is not reachable as `::ronedb`.

mod new {
    use ronedb_derive::{Key, Value};

    #[derive(Value, Key, Debug, PartialEq, Eq, PartialOrd, Ord)]
    #[ronedb(crate = "::ronedb")]
    pub struct NewValue {
        pub id: u32,
        pub name: String,
    }
}

use new::NewValue;
use ronedb::ReadableDatabase;
#[allow(unused_imports)]
use ronedb::ReadableTable;

fn create_tempfile() -> tempfile::NamedTempFile {
    if cfg!(target_os = "wasi") {
        tempfile::NamedTempFile::new_in("/tmp").unwrap()
    } else {
        tempfile::NamedTempFile::new().unwrap()
    }
}

const NEW_TABLE: ronedb::TableDefinition<u32, NewValue> = ronedb::TableDefinition::new("new");

#[test]
fn derives_with_crate_attribute() {
    let new_file = create_tempfile();
    let new_db = ronedb::Database::create(new_file.path()).unwrap();
    let write_txn = new_db.begin_write().unwrap();
    {
        let mut table = write_txn.open_table(NEW_TABLE).unwrap();
        let value = NewValue {
            id: 1,
            name: "new".to_string(),
        };
        table.insert(1, &value).unwrap();
    }
    write_txn.commit().unwrap();
    let read_txn = new_db.begin_read().unwrap();
    let table = read_txn.open_table(NEW_TABLE).unwrap();
    let value = table.get(1).unwrap().unwrap().value();
    assert_eq!(
        value,
        NewValue {
            id: 1,
            name: "new".to_string(),
        }
    );
}
