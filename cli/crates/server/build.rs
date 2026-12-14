//! Nothing to generate: skills are compiled by the `skill` crate.
//!
//! The tree is one `skill.rs` per skill (`mcode/skills/<name>/skill.rs`); that crate's `build.rs`
//! turns them into the registry, with each skill's instructions in a `GUIDE` constant. The server
//! reads that registry directly, so there is no `SKILL.md` to embed and no second mechanism to keep
//! in sync.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
}
