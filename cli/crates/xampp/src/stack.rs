//! Stack model — parity with the `stack` Itcl class (src/stacks.tcl):
//! ordered component list plus `addComponents`, `removeComponents` and
//! `replaceComponent` semantics, and `componentsToBuild` (fromTarball builds
//! only the wrapper components; fromSource builds everything).

use crate::component::Component;

#[derive(Debug, Clone, Default)]
pub struct Stack {
    /// Ordered component list (Itcl class names, e.g. `php83`).
    pub components: Vec<String>,
    pub base_tarball: String,
}

impl Stack {
    pub fn new() -> Stack {
        Stack::default()
    }

    /// `addComponents a b c`
    pub fn add_components(&mut self, items: &[&str]) {
        for i in items {
            self.components.push(i.to_string());
        }
    }

    /// `removeComponents {a b}` — first exact match removed per item.
    pub fn remove_components(&mut self, items: &[&str]) {
        for i in items {
            if let Some(pos) = self.components.iter().position(|c| c == i) {
                self.components.remove(pos);
            }
        }
    }

    /// `replaceComponent old {new...}` — parity with stacks.tcl: the first
    /// exact occurrence of `old` is replaced by the new list.
    pub fn replace_component(&mut self, old: &str, new: &[&str]) {
        if let Some(pos) = self.components.iter().position(|c| c == old) {
            self.components.remove(pos);
            let mut idx = pos;
            for n in new {
                self.components.insert(idx, n.to_string());
                idx += 1;
            }
        }
    }

    /// `componentsToBuild` for `buildType == fromTarball`: only the wrapper
    /// components are rebuilt on top of the base tarball.
    /// `skeleton` is `xamppSkeleton` or `xamppSkeletonDev` depending on the
    /// stack generation.
    pub fn components_to_build_from_tarball(&self, skeleton: &str) -> Vec<String> {
        [
            "xamppUnixWorkspace",
            "unixXamppMysqlData",
            skeleton,
            "xamppHtdocsUnix",
            "nativeadapter",
            "manager",
            "phpmyadmin",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }

    /// Materialize the full component list into `Component` values in order.
    pub fn materialize(
        &self,
        registry: &mut crate::registry::Registry,
    ) -> crate::CoreResult<Vec<Component>> {
        self.components
            .iter()
            .map(|class| registry.create(class))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replace_inserts_in_order() {
        let mut s = Stack::new();
        s.add_components(&["a", "gd", "b"]);
        s.replace_component("gd", &["libltdl", "gd"]);
        assert_eq!(s.components, vec!["a", "libltdl", "gd", "b"]);
        s.remove_components(&["libltdl"]);
        assert_eq!(s.components, vec!["a", "gd", "b"]);
    }
}
