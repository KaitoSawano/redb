// Copyright (c) 2026-present, Aldianokto

fn main() {
    println!("cargo:rustc-check-cfg=cfg(fuzzing)");
}
