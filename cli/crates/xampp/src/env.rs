//! Build environment — parity with `buildEnvironment` (src/common.tcl) plus
//! `setCompilationVariables` from `linux64XamppInstallerStack`
//! (src/xamppstacks.tcl).
//!
//! Directory defaults (src/common.tcl:818-826 and createstack.tcl:687-710):
//!   tarballs         /tmp/tarballs
//!   compiledTarballs /tmp/compiled-tarballs
//!   betaTarballs     /tmp
//!   baseTarballs     /tmp/base-tarballs
//!   clientFilesDir   /opt/client-files
//!   tmpDir           /tmp
//!   output           /bitnami/<product>-<target>/output  (or $BITNAMI_BUILD_DIRECTORY/output)
//!   src              /bitnami/<product>-<target>/src
//!   builddep         /bitnami/<product>-<target>/builddep
//!   tarOutputDir     /bitnami/<product>/tarOutput
//!   licensesDirectory <output>/licenses
//!   binaries         /opt/bitnami-stacks/builds

use crate::CoreResult;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct BuildEnvironment {
    pub product: String,
    pub target: String,
    pub build_type: String,
    pub tarballs: PathBuf,
    pub beta_tarballs: PathBuf,
    pub base_tarballs: PathBuf,
    pub compiled_tarballs: PathBuf,
    pub client_files_dir: PathBuf,
    pub tmp_dir: PathBuf,
    pub output: PathBuf,
    pub src: PathBuf,
    pub builddep: PathBuf,
    pub tar_output_dir: PathBuf,
    pub licenses_directory: PathBuf,
    pub binaries: PathBuf,
    pub project_dir: PathBuf,
    pub continue_at_component: String,
    /// baseTarballOutputDir override (`$be configure -baseTarballOutputDir`).
    pub base_tarball_output_dir_override: String,
}

fn env_path(var: &str, default: PathBuf) -> PathBuf {
    std::env::var_os(var).map(PathBuf::from).unwrap_or(default)
}

impl BuildEnvironment {
    pub fn new(product: &str, target: &str, build_type: &str) -> BuildEnvironment {
        // createstack.tcl:689-707
        let (output, src, builddep) =
            if let Some(base) = std::env::var_os("BITNAMI_BUILD_DIRECTORY") {
                let base = PathBuf::from(base);
                (base.join("output"), base.join("src"), base.join("builddep"))
            } else {
                (
                    PathBuf::from(format!("/bitnami/{product}-{target}/output")),
                    PathBuf::from(format!("/bitnami/{product}-{target}/src")),
                    PathBuf::from(format!("/bitnami/{product}-{target}/builddep")),
                )
            };
        let output = env_path("BITNAMI_OUTPUT_DIR", output.clone());
        let src = env_path("BITNAMI_SRC_DIR", src);
        let builddep = env_path("BITNAMI_BUILDDEP_DIR", builddep);
        BuildEnvironment {
            product: product.to_string(),
            target: target.to_string(),
            build_type: build_type.to_string(),
            tarballs: env_path("BITNAMI_TARBALLS", PathBuf::from("/tmp/tarballs")),
            beta_tarballs: PathBuf::from("/tmp"),
            base_tarballs: PathBuf::from("/tmp/base-tarballs"),
            compiled_tarballs: PathBuf::from("/tmp/compiled-tarballs"),
            client_files_dir: PathBuf::from("/opt/client-files"),
            tmp_dir: PathBuf::from("/tmp"),
            output: output.clone(),
            src,
            builddep,
            tar_output_dir: PathBuf::from(format!("/bitnami/{product}/tarOutput")),
            licenses_directory: output.join("licenses"),
            binaries: env_path(
                "BITNAMI_BINARIES_DIRECTORY",
                PathBuf::from("/opt/bitnami-stacks/builds"),
            ),
            project_dir: env_path("BITNAMI_PROJECT_DIR", PathBuf::from(".")),
            continue_at_component: String::new(),
            base_tarball_output_dir_override: String::new(),
        }
    }

    /// `$be setupEnvironment` — the base flags set by common.tcl before the
    /// stack-specific `setCompilationVariables` run.
    pub fn setup_environment_vars(&self) -> BTreeMap<String, String> {
        let mut vars = BTreeMap::new();
        let output = self.output.display().to_string();
        vars.insert("CC".into(), "gcc".into());
        vars.insert(
            "CFLAGS".into(),
            format!("-I{output}/common/include -fPIC -m64"),
        );
        vars.insert("CPPFLAGS".into(), format!("-I{output}/common/include"));
        vars.insert("LDFLAGS".into(), format!("-L{output}/common/lib"));
        vars.insert("LD_LIBRARY_PATH".into(), format!("{output}/common/lib"));
        vars
    }

    /// `linux64XamppInstallerStack setCompilationVariables` (linux-x64
    /// variant with `-fPIC`); these are the values the XAMPP stacks set on
    /// top of `setupEnvironment`.
    pub fn set_compilation_variables(&self) -> BTreeMap<String, String> {
        let output = self.output.display().to_string();
        let mut vars = BTreeMap::new();
        vars.insert(
            "SHARED_LDFLAGS".into(),
            format!("-Wl,--rpath -Wl,{output}/lib -L{output}/lib"),
        );
        vars.insert(
            "LDFLAGS".into(),
            format!("-Wl,--rpath -Wl,{output}/lib -L{output}/lib -I{output}/include"),
        );
        vars.insert("LD_RUN_PATH".into(), format!("{output}/lib"));
        vars.insert(
            "CPPFLAGS".into(),
            format!("-O3 -fPIC -L{output}/lib -I{output}/include -I{output}/include/ncurses"),
        );
        vars.insert(
            "CFLAGS".into(),
            format!("-O3 -fPIC -L{output}/lib -I{output}/include -I{output}/include/ncurses"),
        );
        vars.insert(
            "CXXFLAGS".into(),
            format!("-O3 -L{output}/lib -I{output}/include"),
        );
        vars.insert("LD_LIBRARY_PATH".into(), "/opt/lampp/lib".into());
        // PATH parity: prepend /opt/lampp/bin unless already there.
        let path = std::env::var("PATH").unwrap_or_default();
        let lampp_bin = "/opt/lampp/bin";
        if !path.starts_with(&format!("{lampp_bin}:")) {
            vars.insert("PATH".into(), format!("{lampp_bin}:{path}"));
        } else {
            vars.insert("PATH".into(), path);
        }
        vars
    }

    /// `tarballPath` parity: betaTarballs + tarballs (+subdirs) +
    /// clientFilesDir (+subdirs) + compiledTarballs (+subdirs) + baseTarballs.
    pub fn tarball_search_dirs(&self) -> Vec<PathBuf> {
        let mut dirs = vec![self.beta_tarballs.clone()];
        dirs.extend(walk_dirs(&self.tarballs, 8));
        dirs.extend(walk_dirs(&self.client_files_dir, 4));
        dirs.extend(walk_dirs(&self.compiled_tarballs, 8));
        dirs.push(self.base_tarballs.clone());
        dirs
    }

    /// `getOutputSuffix` is used by the installer name; kept in naming.rs.

    /// `setupDirectories` parity: output, licensesDirectory, src are created.
    pub fn setup_directories(&self) -> CoreResult<()> {
        for dir in [&self.output, &self.licenses_directory, &self.src] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }
}

/// Bounded, symlink-safe recursive directory walk
/// (parity with `recursiveGlobDir`).
fn walk_dirs(root: &std::path::Path, max_depth: usize) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if !root.is_dir() {
        return out;
    }
    out.push(root.to_path_buf());
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if depth >= max_depth {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            // Skip CVS/VCS directories (parity with the Tcl glob filters).
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name == "CVS" || name == ".svn" || name == ".git" {
                continue;
            }
            if path.is_dir() {
                out.push(path.clone());
                stack.push((path, depth + 1));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directory_defaults_match_createstack_tcl() {
        std::env::remove_var("BITNAMI_BUILD_DIRECTORY");
        std::env::remove_var("BITNAMI_OUTPUT_DIR");
        std::env::remove_var("BITNAMI_SRC_DIR");
        std::env::remove_var("BITNAMI_BUILDDEP_DIR");
        let be = BuildEnvironment::new("xamppunixinstaller85stack", "linux-x64", "fromSource");
        assert_eq!(be.tarballs, PathBuf::from("/tmp/tarballs"));
        assert_eq!(
            be.compiled_tarballs,
            PathBuf::from("/tmp/compiled-tarballs")
        );
        assert_eq!(be.base_tarballs, PathBuf::from("/tmp/base-tarballs"));
        assert_eq!(
            be.output,
            PathBuf::from("/bitnami/xamppunixinstaller85stack-linux-x64/output")
        );
        assert_eq!(
            be.tar_output_dir,
            PathBuf::from("/bitnami/xamppunixinstaller85stack/tarOutput")
        );
        assert_eq!(
            be.licenses_directory,
            PathBuf::from("/bitnami/xamppunixinstaller85stack-linux-x64/output/licenses")
        );
    }

    #[test]
    fn compilation_variables_match_linux64_stack() {
        let be = BuildEnvironment::new("p", "linux-x64", "fromSource");
        let vars = be.set_compilation_variables();
        let out = be.output.display().to_string();
        assert_eq!(
            vars.get("CFLAGS").unwrap(),
            &format!("-O3 -fPIC -L{out}/lib -I{out}/include -I{out}/include/ncurses")
        );
        assert_eq!(vars.get("LD_LIBRARY_PATH").unwrap(), "/opt/lampp/lib");
    }
}
