//! Component model — the Rust equivalent of the Itcl component classes
//! (`library`, `program`, `xamppLibrary`, `pearprogram`, `cpanLibrary`, …).
//!
//! A component carries exactly the attributes the Tcl classes set that the
//! build system actually consumes: name, fullname, version, tarball name
//! override, srcdir override, license file and its kind.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `library` / `xamppLibrary` — autotools/CMake library or server.
    Library,
    /// `program` / `bitnamiProgram` — shipped program component.
    Program,
    /// `pearprogram` — PEAR PHP module.
    Pear,
    /// `cpanLibrary` / `declareCpanLibrary` — CPAN Perl module.
    Cpan,
    /// `pecl_extension` — PECL PHP extension.
    Pecl,
    /// `builddependency` — used only at build time, not bundled.
    BuildDependency,
    /// Stack workspace / skeleton / data / htdocs / manager / native adapter
    /// pieces (versioned by their own tarballs).
    StackExtra,
}

impl Kind {
    pub fn is_build_dependency(self) -> bool {
        self == Kind::BuildDependency
    }
}

#[derive(Debug, Clone)]
pub struct Component {
    /// Itcl class name in the original (`::xampp::php83` → `php83`).
    pub class_name: String,
    /// `set name` (used for tarball lookup and metadata keys).
    pub name: String,
    /// `set fullname` (human readable, used in log headers).
    pub fullname: String,
    /// `set version` (already resolved from versions.ini / static value).
    pub version: String,
    /// Component revision when the class sets one (`set rev`).
    pub rev: String,
    pub kind: Kind,
    /// `set tarballName` override, without extension (e.g. `httpd-2.4.71`).
    pub tarball_name: Option<String>,
    /// `set dirName` override (installation directory inside the output).
    pub dir_name: Option<String>,
    /// `set uniqueIdentifier` override (metadata key in general.ini).
    pub unique_identifier: Option<String>,
    /// `set licenseRelativePath`.
    pub license_relative_path: Option<String>,
    /// `set licenseNotes`.
    pub license_notes: Option<String>,
    /// `set patchLevel` (used by httpd-derived components).
    pub patch_level: Option<String>,
    /// Component classes that ship no tarball at all (baseFiles, manager…).
    pub no_tarball: bool,
}

impl Component {
    /// `getUniqueIdentifier` parity (common.tcl:643-651): explicit override,
    /// else the component name, else the class name.
    pub fn unique_identifier(&self) -> &str {
        match &self.unique_identifier {
            Some(u) if !u.is_empty() => u,
            _ => {
                if !self.name.is_empty() {
                    &self.name
                } else {
                    &self.class_name
                }
            }
        }
    }

    /// Tarball base names tried by `findTarball` (before adding extensions).
    ///
    /// Parity with the candidate list built in `common.tcl::findTarball`:
    /// `name-version name_version nameversion name.version` plus the
    /// python-wheel style variants; the explicit `tarballName` override takes
    /// precedence when the class sets one.
    pub fn tarball_candidates(&self) -> Vec<String> {
        if let Some(t) = &self.tarball_name {
            return vec![t.clone()];
        }
        if self.no_tarball {
            return Vec::new();
        }
        let n = &self.name;
        let v = &self.version;
        vec![
            format!("{n}-{v}"),
            format!("{n}_{v}"),
            format!("{n}{v}"),
            format!("{n}.{v}"),
        ]
    }

    /// The directory the tarball extracts into (`srcdir` default:
    /// `<src>/<name>-<version>` unless the class overrides it).
    pub fn default_srcdir_name(&self) -> String {
        if let Some(t) = &self.tarball_name {
            return t.clone();
        }
        format!("{}-{}", self.name, self.version)
    }
}

/// Pretty pair used by the log actions: `name version` (with trailing space
/// when the version is dynamic, exactly like the Tcl `puts` output).
pub fn name_version_line(c: &Component) -> String {
    format!("{} {}", c.name, c.version)
}
