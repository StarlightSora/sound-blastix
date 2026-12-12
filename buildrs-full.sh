cd rust
RUSTFLAGS="-D warnings"
cargo fmt
cargo clippy -- -Dwarnings
cargo build
cargo test
