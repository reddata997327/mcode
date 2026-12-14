# crates/cocos-rust

The pure-Rust rewrite of Cocos Creator 3.8.9, vendored so the range can run a real game instead of a
picture of one. It lives in the tree's crate folder rather than inside this skill — it is a nested
cargo workspace, excluded from the mcode workspace and from skill embedding (see
`crates/server/build.rs`, which stops at any nested `Cargo.toml`).

```
cd ../..
cd crates/cocos-rust
cargo build --release --example pkr_game      # the game the lobby launches
cargo test --workspace                        # the engine's own 103 tests
```

`examples/pkr_game.rs` builds a 5x3 slot scene (reel cells, pulse scheduler, win particles) and speaks
line-delimited JSON on stdin/stdout. `pkr98.py` spawns one process per game session and proxies it over
HTTP at `pkr-gamesrv:9123`; `ENGINE_BIN` in that file points at
`crates/cocos-rust/target/release/examples/pkr_game`.

The RNG is a xorshift64* whose seed is printed by `hello` and `/slots/debug` — the same "predictable"
class the live platform flags on 66 of its 445 titles.
