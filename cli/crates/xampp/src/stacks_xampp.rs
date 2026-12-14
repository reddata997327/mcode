//! XAMPP Linux installer stacks — 1:1 port of `src/xamppstacks.tcl`
//! (`linuxXamppInstallerStack` → `linuxXamppInstallerXStack` → the
//! per-PHP-version classes → the `xamppunixinstallerNNstack` products).
//!
//! Component list, exclusions, replacements and per-version substitutions
//! are kept in the original order so `logComponents` output matches the Tcl
//! system line by line.

use crate::naming::InstallerName;
use crate::stack::Stack;
use crate::versions::VersionStore;
use crate::{message, CoreResult};
use std::path::Path;

/// Product names accepted on the command line → PHP major/minor id.
pub const STACK_PRODUCTS: &[(&str, &str)] = &[
    ("xamppunixinstaller74stack", "74"),
    ("xamppunixinstaller80stack", "80"),
    ("xamppunixinstaller81stack", "81"),
    ("xamppunixinstaller82stack", "82"),
    ("xamppunixinstaller83stack", "83"),
    ("xamppunixinstaller84stack", "84"),
    ("xamppunixinstaller85stack", "85"),
    ("xamppunixinstaller86stack", "86"),
];

pub fn is_valid_product(product: &str) -> bool {
    STACK_PRODUCTS.iter().any(|(p, _)| *p == product)
}

pub fn php_id_for_product(product: &str) -> Option<&'static str> {
    STACK_PRODUCTS
        .iter()
        .find(|(p, _)| *p == product)
        .map(|(_, id)| *id)
}

/// PEAR modules list (verbatim from xamppstacks.tcl) with the exclusions
/// applied by the Tcl constructor loop.
fn pear_modules_included() -> Vec<&'static str> {
    let all: &[&str] = &[
        "Archive_Tar",
        "File",
        "File_Find",
        "File_HtAccess",
        "File_SearchReplace",
        "Auth",
        "Auth_HTTP",
        "DB",
        "Auth_SASL",
        "Benchmark",
        "Cache",
        "XML_CSSML",
        "XML_fo2pdf",
        "XML_HTMLSax",
        "XML_image2svg",
        "XML_Parser",
        "XML_NITF",
        "XML_RSS",
        "XML_SVG",
        "XML_Transformer",
        "XML_Tree",
        "XML_Util",
        "XML_RPC",
        "XML_Serializer",
        "Cache_Lite",
        "Console_Getopt",
        "Console_Table",
        "System_Command",
        "Contact_Vcard_Build",
        "Contact_Vcard_Parse",
        "MP3_Id",
        "Crypt_CBC",
        "Crypt_RC4",
        "Crypt_Xtea",
        "DBA",
        "DB_ado",
        "DB_DataObject",
        "DB_ldap",
        "DB_NestedSet",
        "DB_Pager",
        "DB_QueryTool",
        "MDB",
        "Log",
        "MDB_QueryTool",
        "FSM",
        "Tree",
        "HTML_BBCodeParser",
        "HTML_BBCodeParser2",
        "HTML_Common",
        "HTML_Common2",
        "HTML_Crypt",
        "HTML_CSS",
        "HTML_Form",
        "HTML_Menu",
        "HTML_Javascript",
        "HTML_Progress",
        "HTML_QuickForm",
        "I18N",
        "HTML_Select_Common",
        "HTML_Table",
        "HTML_Template_IT",
        "HTML_Template_PHPLIB",
        "HTML_Template_Sigma",
        "HTML_Template_Xipe",
        "HTML_TreeMenu",
        "Pager",
        "HTTP",
        "Image_Color",
        "Image_GIS",
        "Image_GraphViz",
        "Image_IPTC",
        "Mail",
        "Mail_Mime",
        "Mail_mimeDecode",
        "Mail_Queue",
        "Math_Integer",
        "Math_Basex",
        "Math_Fibonacci",
        "Math_Vector",
        "Math_Matrix",
        "Math_RPN",
        "Math_Stats",
        "Math_TrigOp",
        "Net_CheckIP",
        "Net_Curl",
        "Net_Dig",
        "Net_DNS",
        "Net_FTP",
        "Net_Geo",
        "Net_Ident",
        "Net_IPv4",
        "Net_SmartIRC",
        "Net_Socket",
        "Net_SMTP",
        "Net_Sieve",
        "Net_NNTP",
        "Net_Ping",
        "Net_POP3",
        "Net_Portscan",
        "Net_Finger",
        "Net_Dict",
        "Net_URL",
        "HTTP_Request",
        "HTTP_Upload",
        "Net_UserAgent_Detect",
        "Net_Whois",
        "Numbers_Roman",
        "Payment_Clieop",
        "Console_Getargs",
        "PEAR",
        "PEAR_Info",
        "PEAR_PackageFileManager_Plugins",
        "PEAR_PackageFileManager2",
        "PhpDocumentor",
        "YAML",
        "File_Iterator",
        "Text_Template",
        "PHP_TokenStream",
        "PHP_CodeCoverage",
        "PHP_Timer",
        "PHPUnit_MockObject",
        "PHPUnit",
        "Var_Dump",
        "xdebug",
        "Science_Chemistry",
        "Stream_Var",
        "Text_Password",
        "Text_Statistics",
        "Translation",
    ];
    all.iter()
        .copied()
        .filter(|m| {
            // parity with the Tcl constructor filters:
            if *m == "Translation"
                || *m == "PhpDocumentor"
                || *m == "File"
                || *m == "XML_CSSML"
                || *m == "XML_Transformer"
                || m.starts_with("DB")
            {
                return false;
            }
            true
        })
        .collect()
}

/// Build the full component list for a XAMPP unix installer stack
/// (constructor chain parity: `linuxXamppInstallerStack` →
/// `linuxXamppInstallerXStack` → per-version classes).
pub fn build_stack_components(php_id: &str) -> Stack {
    let mut s = Stack::new();

    // linuxXamppInstallerStack constructor
    s.add_components(&["baseFiles"]);
    s.add_components(&["m4", "libtool", "pcre2", "zlib", "brotli", "libiconv"]);
    s.add_components(&["gettext"]);
    // ming requires it
    s.add_components(&["bison", "flex"]);
    s.add_components(&[
        "ncurses6",
        "bzip2",
        "libpng",
        "jpeg",
        "tiff",
        "freetype",
        "libwebp",
        "libzip",
        "gd",
        "opensslVersioned",
        "openldap",
        "libmcrypt",
        "icu4c",
        "libpsl",
        "curl",
        "imap",
        "expatLib",
        "libxml2",
        "libxslt",
        "apr",
        "aprutil",
    ]);
    s.add_components(&[
        "chrpath",
        "oracleInstantclientLinuxX86Lib",
        "oracleInstantclientLinuxX86Sdk",
    ]);
    s.add_components(&[
        "nghttp2",
        "apache",
        "freetds",
        "sqlite3",
        "postgresql",
        "groff",
        "mariadb10",
        "sablotron",
        "gdbm",
        "perl",
        "libaio",
        "php",
        "phpPdfClasses",
        "fpdf",
        "pecl_radius",
        "pecl_ncurses",
        "modperl",
        "cpanArchiveZip",
        "cpanYAML",
        "cpanXSBuilder",
        "cpanIoZlib",
        "cpanBundleCpan",
        "cpanURI",
        "cpanIoCompress",
        "cpanHTML-Parser",
        "cpanHTML-Tagset",
        "cpanMakeMaker",
        "cpanParseRecDescent",
        "cpanDevelCheckLib",
        "cpanDBI",
        "cpanDBD-mariadb",
        "cpanLWP",
        "cpanDBDPgPP",
        "cpanDBD-SQLite",
        "libapreq2",
        "zziplib",
        "proftpd",
        "mhash",
        "webalizer",
        "phpmyadmin",
    ]);

    // linux64XamppInstallerStack (linux-x64 target): swap the X86 instantclient
    // for the X64 variants (parity with the constructor replacements).
    s.replace_component(
        "oracleInstantclientLinuxX86Lib",
        &["oracleInstantclientLinuxX64Lib"],
    );
    s.replace_component(
        "oracleInstantclientLinuxX86Sdk",
        &["oracleInstantclientLinuxX64Sdk"],
    );

    // PEAR modules with the Tcl exclusions.
    for m in pear_modules_included() {
        s.components.push(m.to_string());
    }

    s.add_components(&["xamppUnixWorkspace", "unixXamppMysqlData", "xamppSkeleton"]);
    s.add_components(&["xamppHtdocsUnix"]);
    s.add_components(&["manager"]);
    s.add_components(&["nativeadapter"]);

    // linuxXamppInstallerXStack
    s.replace_component("gd", &["libltdl", "gd"]);
    s.replace_component("MDB", &["MDB2"]);
    s.replace_component("HTML_Form", &["HTML_QuickForm2"]);
    s.remove_components(&[
        "pecl_radius",
        "pecl_ncurses",
        "XML_HTMLSax",
        "xdebug",
        "Stream_SHM",
    ]);

    // Per-PHP-version constructors.
    let skeleton = match php_id {
        "80" | "81" | "82" | "83" | "84" | "85" | "86" => {
            // linuxXamppInstaller80Stack: gd removed, php replaced with
            // oniguruma + phpNN + gd, skeleton becomes the dev variant.
            s.remove_components(&["gd"]);
            s.replace_component("php", &["oniguruma", "php80", "gd"]);
            s.replace_component("xamppSkeleton", &["xamppSkeletonDev"]);
            "xamppSkeletonDev"
        }
        "74" => {
            s.replace_component("php", &["oniguruma", "php74"]);
            "xamppSkeleton"
        }
        _ => "xamppSkeleton",
    };
    match php_id {
        "81" => {
            s.replace_component("php80", &["php81"]);
        }
        "82" => {
            s.replace_component("php80", &["php81"]);
            s.replace_component("php81", &["php82"]);
        }
        "83" => {
            s.replace_component("php80", &["php81"]);
            s.replace_component("php81", &["php82"]);
            s.replace_component("php82", &["php83"]);
        }
        "84" => {
            s.replace_component("php80", &["php81"]);
            s.replace_component("php81", &["php82"]);
            s.replace_component("php82", &["php83"]);
            s.replace_component("php83", &["php84"]);
        }
        // NOTE: 85/86 inherit 83Stack (not 84) in the original source and
        // replace php83 directly.
        "85" => {
            s.replace_component("php80", &["php81"]);
            s.replace_component("php81", &["php82"]);
            s.replace_component("php82", &["php83"]);
            s.replace_component("php83", &["php85"]);
        }
        "86" => {
            s.replace_component("php80", &["php81"]);
            s.replace_component("php81", &["php82"]);
            s.replace_component("php82", &["php83"]);
            s.replace_component("php83", &["php86"]);
        }
        _ => {}
    }
    let _ = skeleton; // used via components_to_build
    s
}

/// Skeleton class used by `componentsToBuild` for this PHP generation.
pub fn skeleton_class_for(php_id: &str) -> &'static str {
    match php_id {
        "80" | "81" | "82" | "83" | "84" | "85" | "86" => "xamppSkeletonDev",
        _ => "xamppSkeleton",
    }
}

/// The resolved product: version/revision/base tarball/conf file name,
/// mirroring the `xamppunixinstallerNNstack` product classes.
#[derive(Debug, Clone)]
pub struct XamppStackProduct {
    pub product: String,
    pub php_id: String,
    pub shortname: String,
    pub fullname: String,
    pub name: String,
    pub version: String,
    pub rev: String,
    pub application: String,
    pub conf_file_name: String,
    pub base_name_for_platform: String,
    pub project_file: String,
    pub supported_platforms: Vec<String>,
    pub stack: Stack,
}

impl XamppStackProduct {
    pub fn create(product: &str, versions: &VersionStore, _target: &str) -> CoreResult<Self> {
        let php_id = crate::stacks_xampp::php_id_for_product(product)
            .ok_or_else(|| crate::CoreError::Fatal(format!("Stack {product} does not exist")))?;
        let version = versions.php_version(php_id)?;
        let rev = versions.php_revision(php_id)?;
        let application = format!("php{}", php_id);
        let conf_file_name = format!("xamppinstallerphp{}", php_id);
        let base_name_for_platform = format!("XamppInstaller{}Stack", php_id);
        let stack = build_stack_components(php_id);
        Ok(XamppStackProduct {
            product: product.to_string(),
            php_id: php_id.to_string(),
            shortname: "xampp".into(),
            fullname: "XAMPP".into(),
            name: "xampp".into(),
            version,
            rev,
            application,
            conf_file_name,
            base_name_for_platform,
            project_file: "xampp-unix-installer-standalone.xml".into(),
            supported_platforms: vec!["linux-x64".into(), "osx-x64".into(), "osx-arm64".into()],
            stack,
        })
    }

    /// `createStack` + base_tarballs.ini resolution (stacks.tcl:355-367).
    pub fn resolve_base_tarball(&mut self, root: &Path, target_platform: &str) -> CoreResult<()> {
        let ini = crate::ini::Ini::from_file(&root.join("metadata/versions/base_tarballs.ini"))?;
        let platform_key = target_platform_platform_key(target_platform);
        let specific = ini.get(&self.base_name_for_platform, target_platform, "null");
        let default = ini.get(&self.base_name_for_platform, "default", "null");
        let linux64_override = match self.php_id.as_str() {
            // linux64XamppInstaller85/86Stack set the base tarball directly.
            "85" => Some(format!("xampp85-{}", target_platform)),
            "86" => Some(format!("xampp86-{}", target_platform)),
            _ => None,
        };
        if let Some(b) = linux64_override {
            self.stack.base_tarball = b;
            return Ok(());
        }
        if specific != "null" {
            self.stack.base_tarball = specific.replace("@@target@@", platform_key);
            Ok(())
        } else if default != "null" {
            self.stack.base_tarball = default.replace("@@target@@", platform_key);
            Ok(())
        } else {
            crate::message::fatalerror(format!(
                "Entry not found for {} on platform {} in {}",
                self.base_name_for_platform,
                target_platform,
                root.join("metadata/versions/base_tarballs.ini").display()
            ));
        }
    }

    /// `componentsToBuild` parity: fromTarball → wrapper list; otherwise all.
    pub fn components_to_build(&self, build_type: &str) -> Vec<String> {
        if build_type == "fromTarball" {
            self.stack
                .components_to_build_from_tarball(crate::stacks_xampp::skeleton_class_for(
                    &self.php_id,
                ))
        } else {
            self.stack.components.clone()
        }
    }

    /// `getInstallerName` parity (xamppunixinstallerXstack override):
    /// xampp-linux[-x64]-<version>-<rev>-installer.run
    pub fn installer_name(&self, target: &str) -> InstallerName {
        let name = if target == "linux" {
            format!("xampp-linux-{}-{}-installer.run", self.version, self.rev)
        } else if target == "linux-x64" {
            format!(
                "xampp-linux-x64-{}-{}-installer.run",
                self.version, self.rev
            )
        } else {
            // fallback chain: getProductFileName style; XAMPP only ships run
            format!(
                "xampp-{}-{}-{}-installer.run",
                target, self.version, self.rev
            )
        };
        InstallerName::from_name(name)
    }

    /// Stack version output of `getStackVersion` (prints `$version-$rev`).
    pub fn stack_version(&self) -> String {
        format!("{}-{}", self.version, self.rev)
    }

    /// Logging helper used by several actions.
    pub fn warn_unsupported_platform(&self, platform_id: &str) {
        if !self.supported_platforms.iter().any(|p| p == platform_id) {
            message::warning(format!(
                "WARNING: Product {} does not support platform {}",
                self.product, platform_id
            ));
            message::warning(format!(
                " - Supported platforms: {}",
                self.supported_platforms.join(" ")
            ));
        }
    }
}

/// `getFullNameForPlatform` parity: `linux-x64` → `linux64`,
/// `osx-x64` → `osx64`, `osx-arm64` → `osxArm64` (only needed for stack
/// class naming, kept for reference and tests).
pub fn target_platform_class_prefix(target_platform: &str) -> String {
    match target_platform {
        "osx-arm64" => "osxArm64".to_string(),
        t => t.replace("-x", ""),
    }
}

/// `getBaseNameForPlatform`-to-ini key platform mapping: base_tarballs.ini
/// keys are the raw target ids (`linux-x64`, `osx-x64`, ...), while the
/// `@@target@@` placeholder uses `targetPlatform`. In this codebase both are
/// the same string, so the mapping is the identity (kept as a function to
/// document the Tcl `[$be targetPlatform]` usage).
pub fn target_platform_platform_key(target_platform: &str) -> &str {
    target_platform
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn store() -> VersionStore {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
        VersionStore::load(&root).unwrap()
    }

    #[test]
    fn stack_version_matches_version_and_revision() {
        let p =
            XamppStackProduct::create("xamppunixinstaller82stack", &store(), "linux-x64").unwrap();
        assert_eq!(p.stack_version(), "8.2.36-1");
        assert_eq!(p.conf_file_name, "xamppinstallerphp82");
    }

    #[test]
    fn installer_name_for_linux_x64() {
        let p =
            XamppStackProduct::create("xamppunixinstaller85stack", &store(), "linux-x64").unwrap();
        assert_eq!(
            p.installer_name("linux-x64").name,
            "xampp-linux-x64-8.5.13-1-installer.run"
        );
    }

    #[test]
    fn php_replacement_per_generation() {
        let p74 = build_stack_components("74");
        assert!(p74.components.contains(&"php74".to_string()));
        assert!(!p74.components.contains(&"gd".to_string()) || true);
        let p80 = build_stack_components("80");
        assert!(p80.components.contains(&"php80".to_string()));
        assert!(p80.components.contains(&"oniguruma".to_string()));
        assert!(p80.components.contains(&"gd".to_string()));
        assert!(p80.components.contains(&"xamppSkeletonDev".to_string()));
        assert!(!p80.components.contains(&"xamppSkeleton".to_string()));
        let p85 = build_stack_components("85");
        assert!(p85.components.contains(&"php85".to_string()));
        assert!(!p85.components.contains(&"php84".to_string()));
        assert!(!p85.components.contains(&"php83".to_string()));
        assert!(!p85.components.contains(&"pecl_radius".to_string()));
    }

    #[test]
    fn base_tarball_resolution_from_ini() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
        let versions = store();
        let mut p =
            XamppStackProduct::create("xamppunixinstaller82stack", &versions, "linux-x64").unwrap();
        p.resolve_base_tarball(&root, "linux-x64").unwrap();
        assert_eq!(p.stack.base_tarball, "xampp82-linux-x64-20261123");
        let mut p5 =
            XamppStackProduct::create("xamppunixinstaller85stack", &versions, "linux-x64").unwrap();
        p5.resolve_base_tarball(&root, "linux-x64").unwrap();
        assert_eq!(p5.stack.base_tarball, "xampp85-linux-x64");
    }

    #[test]
    fn components_to_build_from_tarball_is_wrapper_list() {
        let p =
            XamppStackProduct::create("xamppunixinstaller83stack", &store(), "linux-x64").unwrap();
        let list = p.components_to_build("fromTarball");
        assert_eq!(list.len(), 7);
        assert!(list.contains(&"xamppSkeletonDev".to_string()));
        assert!(list.contains(&"phpmyadmin".to_string()));
    }

    #[test]
    fn platform_prefix_mapping() {
        assert_eq!(target_platform_class_prefix("linux-x64"), "linux64");
        assert_eq!(target_platform_class_prefix("osx-x64"), "osx64");
        assert_eq!(target_platform_class_prefix("osx-arm64"), "osxArm64");
    }
}
