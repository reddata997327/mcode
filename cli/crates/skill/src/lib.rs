//! The Rust half of a skill.
//!
//! Every skill is exactly one file:
//!
//! ```text
//! skills/<name>/skill.rs   `pub fn skill() -> Skill` (the operations) + `pub const GUIDE`
//! ```
//!
//! `GUIDE` is the instructions the model reads — the same text that used to live in `skill.md`,
//! now compiled in beside the code that implements it. Supporting scripts and references stay on
//! disk next to the file.
//!
//! `build.rs` walks `<repo>/skills/*/skill.rs`, includes each one as a module and emits the
//! registry, so adding a skill means adding a folder: no registry to edit, no list to keep in
//! sync. The server exposes the registry as the `skill_run` tool; the `skill` binary exposes the
//! same registry on the command line (`skill list`, `skill ops <name>`, `skill run <name> <op>`).

extern crate self as skill;

pub mod abi;

pub use abi::*;

/// One operation a skill can perform. `run` is a plain fn so the registry stays `'static`.
pub struct Op {
    pub name: &'static str,
    pub summary: &'static str,
    pub usage: &'static str,
    pub run: fn(&Args) -> Result<String, String>,
}

/// A skill's machine half: a name, a one-line summary, and its operations.
pub struct Skill {
    pub name: &'static str,
    pub summary: &'static str,
    /// The folder, relative to the repo root (`mcode/skills/pentest`).
    pub dir: &'static str,
    pub ops: &'static [Op],
}

include!(concat!(env!("OUT_DIR"), "/registry.rs"));

/// Every skill, sorted by name.
pub fn all() -> Vec<Skill> {
    let mut skills = registry();
    skills.sort_by_key(|skill| skill.name);
    skills
}

/// Look a skill up by name, ignoring case and `-`/`_`.
/// Look a skill up by name. The imported collection can carry a folder whose declared display name
/// collides with a curated skill (`dev` vs `dev-2`), so an exact folder match wins, then the first
/// name match.
pub fn find(name: &str) -> Option<Skill> {
    let want = normalise(name);
    let matches: Vec<Skill> = all().into_iter().filter(|skill| normalise(skill.name) == want).collect();
    let folder = |skill: &Skill| skill.dir.rsplit('/').next().unwrap_or("").to_string();
    let position = matches.iter().position(|skill| normalise(&folder(skill)) == want).unwrap_or(0);
    matches.into_iter().nth(position)
}

/// Look an operation up on a skill.
pub fn op(skill: &Skill, name: &str) -> Option<&'static Op> {
    let want = normalise(name);
    skill.ops.iter().find(|op| normalise(op.name) == want)
}

/// The embedded instructions for a skill (the former `skill.md`). An exact folder match wins, then
/// the first name match, mirroring `find`.
pub fn guide(name: &str) -> Option<&'static str> {
    let want = normalise(name);
    let entries: Vec<(&'static str, &'static str, &'static str, bool)> =
        guides().into_iter().filter(|(skill, _, _, _)| normalise(skill) == want).collect();
    let folder = |dir: &str| dir.rsplit('/').next().unwrap_or("").to_string();
    entries
        .iter()
        .find(|(_, dir, _, _)| normalise(&folder(dir)) == want)
        .or_else(|| entries.first())
        .map(|(_, _, guide, _)| *guide)
        .filter(|guide| !guide.is_empty())
}

/// Run one operation. `directory` is the session directory: the skill folder is resolved against
/// the repo root that this crate was built from, so scripts and assets are found from any cwd.
pub fn run(skill: &str, op_name: &str, args: Vec<String>, directory: &str) -> Result<String, String> {
    let skill = find(skill).ok_or_else(|| {
        let names: Vec<&str> = all().iter().map(|s| s.name).collect();
        format!("unknown skill {skill:?}; available: {}", names.join(", "))
    })?;
    let Some(op) = op(&skill, op_name) else {
        // Every skill answers `guide` from its compiled instructions, even the ones that do not list
        // a dedicated op for it.
        if normalise(op_name) == "guide" {
            if let Some(text) = guide(&skill.name) {
                return Ok(text.to_string());
            }
        }
        let names: Vec<&str> = skill.ops.iter().map(|o| o.name).collect();
        return Err(format!("unknown op {op_name:?} on {}; available: {}, guide", skill.name, names.join(", ")));
    };
    let args = Args::new(args, skill.dir, directory);
    (op.run)(&args).map_err(|err| format!("{} {}: {err}", skill.name, op.name))
}

fn normalise(name: &str) -> String {
    name.chars()
        .filter(|c| *c != '-' && *c != '_')
        .flat_map(char::to_lowercase)
        .collect()
}
