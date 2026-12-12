cd rust
RUSTFLAGS="-D warnings"
cargo clippy --verbose -- -Dwarnings
cargo build --verbose --locked
cargo test --verbose --locked
