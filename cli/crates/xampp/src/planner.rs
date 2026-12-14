//! Build planner — the heart of the "simulate + drive" behavior.
//!
//! Mirrors `buildTarball` (stacks.tcl:1075-1119) / `build`
//! (`program.build`) / `findTarball` (common.tcl:1418-1443): for every
//! component in `componentsToBuild()` order it produces
//!   1. the tarball lookup (candidates × extensions × search dirs),
//!   2. the extraction step,
//!   3. the per-component recipe (configure/make/install),
//! and exposes the plan both for printing (dry-run) and execution (driver).

use crate::component::Component;
use crate::env::BuildEnvironment;
use crate::recipes;
use crate::CoreResult;
use std::path::PathBuf;

/// Extensions tried by findTarball, in the original order.
pub const TARBALL_EXTENSIONS: &[&str] = &[
    ".tar.gz",
    ".tgz",
    ".tar.bz2",
    ".tar.Z",
    ".tzr.gz",
    ".zip",
    ".gem",
    ".src.rock",
    ".msi",
    ".py",
    ".exe",
    ".egg",
    ".rpm",
    ".vmx.tar.gz",
    "{.7z}",
    ".tar.xz",
    ".whl",
    "",
];

#[derive(Debug, Clone)]
pub struct ComponentPlan {
    pub component: Component,
    /// Found tarball path (empty when no tarball exists / component ships none).
    pub tarball: PathBuf,
    /// Extraction destination inside the src dir.
    pub srcdir: PathBuf,
    pub recipe: recipes::Recipe,
}

#[derive(Debug, Clone, Default)]
pub struct BuildPlan {
    pub build_type: String,
    pub steps: Vec<ComponentPlan>,
}

impl BuildPlan {
    /// Human-readable summary of the plan.
    pub fn describe(&self) -> String {
        let mut out = String::new();
        for (i, step) in self.steps.iter().enumerate() {
            let c = &step.component;
            out.push_str(&format!(
                "{:>3}. {:<24} {:<10} kind={:<15} tarball={}\n",
                i + 1,
                c.class_name,
                c.version,
                format!("{:?}", c.kind).to_lowercase(),
                if step.tarball.as_os_str().is_empty() {
                    "(none)".to_string()
                } else {
                    step.tarball.display().to_string()
                }
            ));
            for s in &step.recipe.steps {
                out.push_str(&format!("      [{}] {}\n", s.label, s.command));
            }
            out.push('\n');
        }
        out
    }
}

/// `findTarball` parity: try every (candidate × extension) against every
/// search dir, in the original loop order (extensions outer, dirs inner).
pub fn find_tarball(be: &BuildEnvironment, component: &Component) -> Option<PathBuf> {
    if component.no_tarball {
        return None;
    }
    let dirs = be.tarball_search_dirs();
    for ext in TARBALL_EXTENSIONS {
        for dir in &dirs {
            for name in component.tarball_candidates() {
                let f = dir.join(format!("{name}{ext}"));
                if f.is_file() {
                    return Some(f);
                }
            }
        }
    }
    None
}

/// Error message parity with `tarballNotFoundError`.
pub fn tarball_not_found_message(component: &Component) -> String {
    let candidates = component.tarball_candidates().join(" ");
    format!(
        "Not found tarball for {} {} - looking for {}. Check if there are two tarballs with the same name in S3.",
        component.name, component.version, candidates
    )
}

/// Build the plan for a stack's component list.
///
/// * `build_type` — `fromTarball` | `fromSource` | `fromSourceComplete` | `continueAt`
/// * `continue_at` — component name for `continueAt` builds (parity with the
///   `lsearch -exact` + `lrange` logic in buildTarball)
pub fn plan_build(
    be: &BuildEnvironment,
    components: &[Component],
    build_type: &str,
    continue_at: &str,
    fail_on_missing_tarball: bool,
) -> CoreResult<BuildPlan> {
    let mut list: Vec<Component> = components.to_vec();
    if build_type == "continueAt" && !continue_at.is_empty() {
        crate::message::info(format!("Info: Continues compiling at {continue_at}"));
        let pos = list.iter().position(|c| c.class_name == continue_at);
        match pos {
            Some(p) => {
                list = list[p..].to_vec();
            }
            None => {
                let names: Vec<&str> = list.iter().map(|c| c.class_name.as_str()).collect();
                return crate::fatal(format!(
                    "Component '{}' not found in '{}'",
                    continue_at,
                    names.join(" ")
                ));
            }
        }
    }

    let mut plan = BuildPlan {
        build_type: build_type.to_string(),
        steps: Vec::new(),
    };
    for c in &list {
        let srcdir = be.src.join(c.default_srcdir_name());
        let tarball = find_tarball(be, c);
        let (tarball, missing) = match tarball {
            Some(t) => (t, false),
            None => {
                if c.no_tarball {
                    (PathBuf::new(), false)
                } else if fail_on_missing_tarball {
                    // single print: main() prints the fatal message (parity
                    // with the Tcl `message error` + `exit 1` pair)
                    return crate::fatal(tarball_not_found_message(c));
                } else {
                    (PathBuf::new(), true)
                }
            }
        };
        let recipe = recipes::recipe_for(c, &be.output, &srcdir.display().to_string());
        plan.steps.push(ComponentPlan {
            component: c.clone(),
            tarball,
            srcdir,
            recipe,
        });
        let _ = missing;
    }
    Ok(plan)
}
