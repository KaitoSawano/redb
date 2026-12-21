// Copyright (c) 2021 Christopher Berner
// Copyright (c) 2026-present, Aldianokto

// This package depends on ronedb only under the name `renamed_ronedb`, so the derives work only
// through `#[ronedb(crate = "...")]`, and any stray `ronedb` path in the generated code fails to
// compile here.
use ronedb_derive::{Key, Value};

#[derive(Key, Value, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[ronedb(crate = "renamed_ronedb")]
struct Composite {
    a: u32,
    b: String,
}

#[test]
fn derive_with_renamed_ronedb_dependency() {
    let original = Composite {
        a: 7,
        b: "hello".to_string(),
    };
    let bytes = <Composite as renamed_ronedb::Value>::as_bytes(&original);
    let decoded = <Composite as renamed_ronedb::Value>::from_bytes(&bytes);
    assert_eq!(decoded, original);
    assert_eq!(
        <Composite as renamed_ronedb::Value>::type_name().name(),
        "Composite {a: u32, b: String}"
    );

    let small = <Composite as renamed_ronedb::Value>::as_bytes(&Composite {
        a: 1,
        b: "x".to_string(),
    });
    let large = <Composite as renamed_ronedb::Value>::as_bytes(&Composite {
        a: 2,
        b: "x".to_string(),
    });
    assert_eq!(
        <Composite as renamed_ronedb::Key>::compare(&small, &large),
        std::cmp::Ordering::Less
    );
}
