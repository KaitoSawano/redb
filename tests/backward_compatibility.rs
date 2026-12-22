// Copyright (c) 2026-present, Aldianokto

// A user-defined value type whose type name deliberately collides with the built-in `u32` and
// whose width and encoding match it. It implements the `Value` trait.
#[derive(Debug)]
#[allow(dead_code)]
struct CollidingUserType;

impl ronedb::Value for CollidingUserType {
    type SelfType<'a> = u32;
    type AsBytes<'a> = [u8; 4];

    fn fixed_width() -> Option<usize> {
        Some(4)
    }

    fn from_bytes<'a>(data: &'a [u8]) -> u32
    where
        Self: 'a,
    {
        u32::from_le_bytes(data.try_into().unwrap())
    }

    fn as_bytes<'a, 'b: 'a>(value: &'a u32) -> [u8; 4]
    where
        Self: 'b,
    {
        value.to_le_bytes()
    }

    fn type_name() -> ronedb::TypeName {
        ronedb::TypeName::new("u32")
    }
}

fn create_tempfile() -> tempfile::NamedTempFile {
    if cfg!(target_os = "wasi") {
        tempfile::NamedTempFile::new_in("/tmp").unwrap()
    } else {
        tempfile::NamedTempFile::new().unwrap()
    }
}

// The bug this guards against: a composite of a user-defined type must never silently alias the
// built-in composite with the same name string. Opening an `Option<user "u32">` table under the
// built-in `Option<u32>` must now fail with a type mismatch rather than misinterpreting the data.
#[test]
fn composite_of_user_type_does_not_alias_builtin() {
    let tmpfile = create_tempfile();
    let db = ronedb::Database::create(tmpfile.path()).unwrap();
    {
        let def: ronedb::TableDefinition<u64, Option<CollidingUserType>> =
            ronedb::TableDefinition::new("table");
        let txn = db.begin_write().unwrap();
        {
            let mut table = txn.open_table(def).unwrap();
            table.insert(&1u64, &Some(7u32)).unwrap();
        }
        txn.commit().unwrap();
    }

    let builtin_def: ronedb::TableDefinition<u64, Option<u32>> = ronedb::TableDefinition::new("table");
    let txn = db.begin_write().unwrap();
    assert!(matches!(
        txn.open_table(builtin_def),
        Err(ronedb::TableError::TableTypeMismatch { .. })
    ));
    txn.abort().unwrap();
}

// Built-in composites use the new Internal3 classification, so the legacy compatibility rule for
// a user composite must not allow it to open a newly created built-in composite in reverse.
#[test]
fn builtin_composite_does_not_alias_user_type() {
    let tmpfile = create_tempfile();
    let db = ronedb::Database::create(tmpfile.path()).unwrap();
    {
        let def: ronedb::TableDefinition<u64, Option<u32>> = ronedb::TableDefinition::new("table");
        let txn = db.begin_write().unwrap();
        {
            let mut table = txn.open_table(def).unwrap();
            table.insert(&1u64, &Some(7u32)).unwrap();
        }
        txn.commit().unwrap();
    }

    let user_def: ronedb::TableDefinition<u64, Option<CollidingUserType>> =
        ronedb::TableDefinition::new("table");
    let txn = db.begin_write().unwrap();
    assert!(matches!(
        txn.open_table(user_def),
        Err(ronedb::TableError::TableTypeMismatch { .. })
    ));
    txn.abort().unwrap();
}
