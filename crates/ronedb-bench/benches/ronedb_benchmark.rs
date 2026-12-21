// Copyright (c) 2021 Christopher Berner
// Copyright (c) 2026-present, Aldianokto

use std::{fs, process};
use tempfile::NamedTempFile;

use ronedb_bench::benchmark_dir;

use ronedb_bench::*;

fn main() {
    let _ = env_logger::try_init();
    let tmpdir = benchmark_dir().join(".benchmark");
    fs::create_dir(&tmpdir).unwrap();

    let tmpdir2 = tmpdir.clone();
    ctrlc::set_handler(move || {
        fs::remove_dir_all(&tmpdir2).unwrap();
        process::exit(1);
    })
    .unwrap();

    let tmpfile: NamedTempFile = NamedTempFile::new_in(&tmpdir).unwrap();
    let mut db = ronedb::Database::builder()
        .set_cache_size(CACHE_SIZE)
        .create(tmpfile.path())
        .unwrap();
    let table = RonedbBenchDatabase::new(&mut db);
    let results = benchmark(table, tmpfile.path());

    print_results_table(&[("ronedb", results)]);

    fs::remove_dir_all(&tmpdir).unwrap();
}
