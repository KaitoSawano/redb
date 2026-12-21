build: pre
    ./scripts/podman-sandbox.sh 'cargo build --frozen --all-targets --all-features'
    ./scripts/podman-sandbox.sh 'cargo doc --frozen'

build_all: pre_all
    ./scripts/podman-sandbox.sh 'cargo build --frozen --all --all-targets --all-features'
    ./scripts/podman-sandbox.sh 'cargo doc --frozen --all --no-deps'

pre: _audit _checks

pre_no_sandbox: _audit _checks_no_sandbox

_audit:
    cargo deny --workspace --all-features check licenses advisories
    cargo fmt --all -- --check

_checks:
    ./scripts/podman-sandbox.sh 'just _checks_no_sandbox'

_checks_no_sandbox:
    cargo clippy --all-targets --all-features

pre_all: _audit _checks_all

pre_all_no_sandbox: _audit _checks_all_no_sandbox

_checks_all:
    ./scripts/podman-sandbox.sh 'just _checks_all_no_sandbox'

_checks_all_no_sandbox:
    cargo clippy --all --all-targets --all-features

flamegraph:
    cargo flamegraph -p ronedb-bench --bench ronedb_benchmark
    firefox ./flamegraph.svg

# uv builds the Python extension through maturin; a debug build, as `maturin develop` makes
export MATURIN_PEP517_ARGS := "--profile dev"

test_py: install_py
    uv run --project ./crates/ronedb-python pytest ./crates/ronedb-python/test

# Builds the bindings and the test dependencies into ./crates/ronedb-python/.venv
install_py: pre_no_sandbox
    uv sync --project ./crates/ronedb-python --reinstall-package ronedb

# Runs the Python model-based fuzzer for the given number of seconds
fuzz_py seconds='600': install_py
    uv run --project ./crates/ronedb-python python ./crates/ronedb-python/test/fuzz.py --seconds {{seconds}}

test: pre
    ./scripts/podman-sandbox.sh 'RUST_BACKTRACE=1 cargo test --frozen --all-features'

test_all: build_all
    ./scripts/podman-sandbox.sh 'RUST_BACKTRACE=1 cargo test --frozen --all --all-features'

test_all_no_sandbox: pre_all_no_sandbox
    cargo build --frozen --all --all-targets --all-features
    cargo doc --frozen --all --no-deps
    RUST_BACKTRACE=1 cargo test --frozen --all --all-features

clear_podman_cache:
    podman volume rm --force ronedb-sandbox-target

build_no_std:
    rustup target add thumbv7em-none-eabihf
    # cargo pkgid below needs a lockfile, which a fresh checkout of a library does not have. Only
    # created when missing, so that running this does not re-resolve an existing one.
    [ -f Cargo.lock ] || cargo generate-lockfile
    # Uses cargo pkgid because "ronedb" is ambiguous with the test dependency on an old version of ronedb
    cargo check -p $(cargo pkgid) --target thumbv7em-none-eabihf --no-default-features
    RUSTDOCFLAGS="--deny warnings" cargo doc -p $(cargo pkgid) --no-deps --target thumbv7em-none-eabihf --no-default-features

test_wasi:
    rustup install nightly-2025-07-26 --target wasm32-wasip1-threads
    # cargo pkgid below needs a lockfile, which a fresh checkout of a library does not have. Only
    # created when missing, so that running this does not re-resolve an existing one.
    [ -f Cargo.lock ] || cargo generate-lockfile
    # Uses cargo pkgid because "ronedb" is ambiguous with the test dependency on an old version of ronedb
    cargo +nightly-2025-07-26 test -p $(cargo pkgid) --target=wasm32-wasip1-threads -- --nocapture
    cargo +nightly-2025-07-26 test -p ronedb-derive --target=wasm32-wasip1-threads -- --nocapture

coverage:
    #!/usr/bin/env bash
    set -euxo pipefail
    cargo install --locked cargo-llvm-cov
    rustup component add llvm-tools-preview
    RUST_BACKTRACE=1 cargo llvm-cov --all-features

bench bench='ronedb_benchmark': pre
    ./scripts/podman-sandbox.sh 'RONEDB_BENCHMARK_DIR=/scratch cargo bench --frozen -p ronedb-bench -p ronedb-bench-compare --bench {{bench}}'

build_bench_container:
    docker build -t ronedb-bench:latest -f Dockerfile.bench .

bench_containerized bench='lmdb_benchmark': build_bench_container
    # Exec the binary directly, because at low memory limits there may not be enough to invoke cargo & rustc
    docker run --rm -it --memory=4g ronedb-bench:latest bash -c "cd /code/ronedb && ./target/release/deps/{{bench}}-*"

watch +args='test':
    cargo watch --clear --exec "{{args}}"

fuzz: pre
    cargo fuzz run --sanitizer=none fuzz_ronedb -- -max_len=10000

fuzz_corruption: pre
    cargo fuzz run --sanitizer=none fuzz_corruption -- -max_len=64 -rss_limit_mb=2048

fuzz_cmin:
    cargo fuzz cmin --sanitizer=none fuzz_ronedb -- -max_len=10000

fuzz_ci: pre_all_no_sandbox
    cargo fuzz run --sanitizer=none fuzz_ronedb -- -max_len=10000 -max_total_time=60
    cargo fuzz run --sanitizer=none fuzz_corruption -- -max_len=64 -rss_limit_mb=2048 -max_total_time=60

fuzz_coverage: pre
    #!/usr/bin/env bash
    set -euxo pipefail
    rustup component add llvm-tools-preview
    RUST_SYSROOT=`cargo rustc -- --print sysroot 2>/dev/null`
    LLVM_COV=`find $RUST_SYSROOT -name llvm-cov`
    echo $LLVM_COV
    cargo fuzz coverage --sanitizer=none fuzz_ronedb
    $LLVM_COV show target/*/coverage/*/release/fuzz_ronedb --format html \
          -instr-profile=fuzz/coverage/fuzz_ronedb/coverage.profdata \
          -ignore-filename-regex='.*(cargo/registry|ronedb/fuzz|rustc).*' > fuzz/coverage/coverage_report.html
    $LLVM_COV report target/*/coverage/*/release/fuzz_ronedb \
          -instr-profile=fuzz/coverage/fuzz_ronedb/coverage.profdata \
          -ignore-filename-regex='.*(cargo/registry|ronedb/fuzz|rustc).*'
    firefox ./fuzz/coverage/coverage_report.html
