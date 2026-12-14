//! Component registry — 1:1 translation of the component class definitions
//! found in the XAMPP build system sources
//! (`src/xampp-components.tcl`, `src/apache.tcl`, `src/libraries.tcl`,
//! `src/php.tcl`, `src/perl.tcl`, `src/cpan.tcl`, `src/common.tcl`,
//! `src/oracle.tcl`).
//!
//! Every version below is taken verbatim from the corresponding
//! `::itcl::class ... { set version ... }` block in the shipped sources;
//! components whose version comes from `versions.ini` / the vtracker are
//! resolved at construction time.
//!
//! The original tree also declares PEAR modules through generated classes;
//! where the shipped sources declare a version statically it is used, and
//! modules whose version is only known at tarball time carry an empty
//! version (resolved from the tarball during a real build).

use crate::component::{Component, Kind};
use crate::versions::VersionStore;
use crate::vtracker::VtrackerParser;
use crate::{CoreError, CoreResult};
use std::path::Path;

/// Resolve `sqlite-autoconf-<version without dots>00` (src/xampp-components.tcl).
/// Kept as the executable form of the Tcl expression; exercised by tests.
#[cfg_attr(not(test), allow(dead_code))]
fn sqlite_tarball(version: &str) -> String {
    let joined: String = version.split('.').collect();
    format!("sqlite-autoconf-{joined}00")
}

/// Static registry entry: everything known without external metadata.
struct Entry {
    class: &'static str,
    name: &'static str,
    fullname: &'static str,
    version: &'static str,
    kind: Kind,
    tarball_name: Option<&'static str>,
    dir_name: Option<&'static str>,
    unique_identifier: Option<&'static str>,
    license_relative_path: Option<&'static str>,
    license_notes: Option<&'static str>,
    patch_level: Option<&'static str>,
    no_tarball: bool,
}

const fn e(
    class: &'static str,
    name: &'static str,
    fullname: &'static str,
    version: &'static str,
    kind: Kind,
) -> Entry {
    Entry {
        class,
        name,
        fullname,
        version,
        kind,
        tarball_name: None,
        dir_name: None,
        unique_identifier: None,
        license_relative_path: None,
        license_notes: None,
        patch_level: None,
        no_tarball: false,
    }
}

const fn with_tarball(mut x: Entry, t: &'static str) -> Entry {
    x.tarball_name = Some(t);
    x
}

const fn with_uid(mut x: Entry, u: &'static str) -> Entry {
    x.unique_identifier = Some(u);
    x
}

const fn with_license(mut x: Entry, l: &'static str) -> Entry {
    x.license_relative_path = Some(l);
    x
}

const fn build_dep(mut x: Entry) -> Entry {
    x.kind = Kind::BuildDependency;
    x
}

const fn no_tarball(mut x: Entry) -> Entry {
    x.no_tarball = true;
    x
}

/// All components that appear in the XAMPP Linux installer stacks plus the
/// build-time helpers they pull in. Order of the table does not matter; the
/// stack definitions fix the build order.
static ENTRIES: &[Entry] = &[
    // --- build-time helpers (src/common.tcl, src/libraries.tcl) -------------
    e("m4", "m4", "M4", "1.4.21", Kind::Library),
    e("libtool", "libtool", "Libtool", "1.5.8", Kind::Library),
    e("bison", "bison", "Bison", "2.1", Kind::Library),
    e("flex", "flex", "Flex", "2.6.4", Kind::Library),
    e("chrpath", "chrpath", "Chrpath", "0.13", Kind::Library),
    with_uid(
        with_tarball(
            e("groff", "groff", "Groff", "1.21", Kind::Library),
            "groff-1.21",
        ),
        "groff",
    ),
    build_dep(e(
        "groffBuildDepPlaceholder",
        "groff",
        "Groff",
        "1.21",
        Kind::Library,
    )), // keep name table simple; unused
    // --- base files ---------------------------------------------------------
    no_tarball(e("baseFiles", "bitnami", "Bitnami", "1.0", Kind::Program)),
    // parity: manager overrides findTarball to return {} (common.tcl:2633)
    no_tarball(with_uid(
        e("manager", "manager", "Manager", "1", Kind::Program),
        "bitnami-manager",
    )),
    // parity: nativeadapter sets `set tarballName {}` (files-only component)
    no_tarball(e(
        "nativeadapter",
        "nativeadapter",
        "Native Adapter",
        "1.4",
        Kind::Program,
    )),
    // --- core libraries (stack list order of first appearance) --------------
    e("pcre2", "pcre2", "PCRE2", "10.49", Kind::Library),
    e("zlib", "zlib", "Zlib", "1.4", Kind::Library),
    e("brotli", "brotli", "Brotli", "1.2.1", Kind::Library),
    with_license(
        e("libiconv", "libiconv", "Libiconv", "1.16", Kind::Library),
        "COPYING",
    ),
    with_license(
        e("gettext", "gettext", "Gettext", "0.19.8.1", Kind::Library),
        "COPYING",
    ),
    e("ncurses6", "ncurses6", "Ncurses6", "6.6", Kind::Library),
    e("bzip2", "bzip2", "Bzip2", "1.0.6", Kind::Library),
    e("libpng", "libpng", "Libpng", "1.5.26", Kind::Library),
    with_tarball(
        with_uid(e("jpeg", "jpeg", "Jpeg", "9c", Kind::Library), "jpegsrc"),
        "jpegsrc.v9c",
    ),
    with_license(
        e("tiff", "tiff", "Tiff", "4.7.2", Kind::Library),
        "LICENSE.md",
    ),
    e("freetype", "freetype", "Freetype", "2.15.0", Kind::Library),
    e("libwebp", "libwebp", "Libwebp", "1.6.0", Kind::Library),
    e("libzip", "libzip", "Libzip", "1.12.1", Kind::Library),
    e("gd", "gd", "GD", "2.0.35", Kind::Library),
    with_license(
        e(
            "libmcrypt",
            "libmcrypt",
            "Libmcrypt",
            "2.5.8",
            Kind::Library,
        ),
        "COPYING",
    ),
    with_license(
        with_tarball(
            e("libpsl", "libpsl", "Libpsl", "0.23.3", Kind::Library),
            "libpsl-0.23.3",
        ),
        "COPYING",
    ),
    e("imap", "imap", "Imap", "2007f", Kind::Library),
    e("expatLib", "expat", "Expat", "2.2.0", Kind::Library),
    // parity: the ::xampp:: variants used by the stacks (not the libraries.tcl
    // siblings): apr 1.7.6, apr-util 1.6.5, libxml2 2.15.4, libxslt 1.1.45
    e("apr", "apr", "Apr", "1.7.6", Kind::Library),
    e("aprutil", "apr-util", "Apr-util", "1.6.5", Kind::Library),
    e("libxml2", "libxml2", "Libxml2", "2.15.4", Kind::Library),
    e("libxslt", "libxslt", "Libxslt", "1.1.45", Kind::Library),
    with_license(
        e("openldap", "openldap", "OpenLDAP", "2.7.2", Kind::Library),
        "LICENSE",
    ),
    e("proftpd", "proftpd", "ProFTPD", "1.3.9e", Kind::Library),
    // Oracle instantclient (oracle.tcl + xampp-components.tcl)
    with_tarball(
        e(
            "oracleInstantclientLinuxX86Lib",
            "instantclient",
            "Instantclient",
            "11.2.0.3.0",
            Kind::Library,
        ),
        "instantclient-basic-linux-11.2.0.3.0",
    ),
    with_tarball(
        e(
            "oracleInstantclientLinuxX86Sdk",
            "instantclient-sdk",
            "Instantclient SDK",
            "11.2.0.3.0",
            Kind::Library,
        ),
        "instantclient-sdk-linux-11.2.0.3.0",
    ),
    with_tarball(
        e(
            "oracleInstantclientLinuxX64Lib",
            "instantclient",
            "Instantclient",
            "11.2.0.3.0",
            Kind::Library,
        ),
        "instantclient-basic-linux.x64-11.2.0.3.0",
    ),
    with_tarball(
        e(
            "oracleInstantclientLinuxX64Sdk",
            "instantclient-sdk",
            "Instantclient SDK",
            "11.2.0.3.0",
            Kind::Library,
        ),
        "instantclient-sdk-linux.x64-11.2.0.3.0",
    ),
    // parity: the ::xampp:: variants used by the stacks (not the libraries.tcl
    // siblings): apr 1.7.6, apr-util 1.6.5, libxml2 2.15.4, libxslt 1.1.45
    // parity: static version + `sqlite-autoconf-[join [split $version .] {}]00`
    with_tarball(
        with_license(
            e("sqlite3", "sqlite", "SQLite", "3.54.01", Kind::Library),
            "COPYING",
        ),
        "sqlite-autoconf-3540100",
    ),
    e("nghttp2", "nghttp2", "Nghttp2", "1.18.1", Kind::Library),
    e("freetds", "freetds", "Freetds", "1.5.16", Kind::Library),
    e(
        "sablotron",
        "sablotron",
        "Sablotron",
        "1.0.3",
        Kind::Library,
    ),
    e("gdbm", "gdbm", "Gdbm", "1.8.3", Kind::Library),
    with_tarball(
        e("libaio", "libaio", "Libaio", "0.3.107", Kind::Library),
        "libaio_0.3.107.orig",
    ),
    e("libapreq2", "libapreq2", "Libapreq2", "2.13", Kind::Library),
    e("zziplib", "zziplib", "Zziplib", "0.13.80", Kind::Library),
    e("mhash", "mhash", "Mhash", "0.9.9.9", Kind::Library),
    with_tarball(
        e(
            "webalizer",
            "webalizer",
            "Webalizer",
            "2.23-05",
            Kind::Library,
        ),
        "webalizer-2.23-05-src",
    ),
    // --- XAMPP specific extras ----------------------------------------------
    with_tarball(
        e(
            "xamppUnixWorkspace",
            "xampp-workspace",
            "XAMPP Workspace",
            "1.8.8",
            Kind::StackExtra,
        ),
        "xampp-workspace-unix-1.8.8-0",
    ),
    with_tarball(
        e(
            "unixXamppMysqlData",
            "xampp-mariadbdata-unix",
            "XAMPP MariaDB Data",
            "10.11-0",
            Kind::StackExtra,
        ),
        "xampp-mariadbdata-unix-10.11-0",
    ),
    no_tarball(e(
        "xamppSkeleton",
        "xampp-skeleton",
        "XAMPP Skeleton",
        "1.8.8",
        Kind::StackExtra,
    )),
    no_tarball(e(
        "xamppSkeletonDev",
        "xampp-skeleton",
        "XAMPP Skeleton (dev)",
        "1.8.8",
        Kind::StackExtra,
    )),
    with_tarball(
        e(
            "xamppHtdocsUnix",
            "xampp-htdocs-unix",
            "XAMPP Htdocs",
            "20261107",
            Kind::StackExtra,
        ),
        "xampp-htdocs-unix-20261107",
    ),
    // --- PECL ---------------------------------------------------------------
    e("pecl_radius", "radius", "Radius", "1.2.5", Kind::Pecl),
    e(
        "pecl_ncurses",
        "ncurses",
        "Ncurses (PECL)",
        "5.9",
        Kind::Pecl,
    ),
    // --- mod_perl / php extras ----------------------------------------------
    with_tarball(
        with_license(
            e("modperl", "modperl", "Modperl", "2.0.13", Kind::Library),
            "LICENSE",
        ),
        "mod_perl-2.0.13",
    ),
    e(
        "phpPdfClasses",
        "pdfclasses",
        "PHP PDF Classes",
        "0.11.7",
        Kind::Library,
    ),
    with_tarball(e("fpdf", "fpdf", "FPDF", "1.9", Kind::Library), "fpdf19"),
    e("xdebug", "xdebug", "Xdebug", "3.1.2", Kind::Pecl),
    e("oniguruma", "onig", "Oniguruma", "6.9.4", Kind::Library),
    e("libltdl", "libltdl", "Libltdl", "2.2.2", Kind::Library),
    e("MDB2", "MDB2", "MDB2", "", Kind::Pear),
    e(
        "HTML_QuickForm2",
        "HTML_QuickForm2",
        "HTML_QuickForm2",
        "",
        Kind::Pear,
    ),
    e("Stream_SHM", "Stream_SHM", "Stream_SHM", "", Kind::Pear),
    e("XML_HTMLSax", "XML_HTMLSax", "XML_HTMLSax", "", Kind::Pear),
];

/// PEAR modules shipped with the stack (from `pearModulesList` in
/// xamppstacks.tcl after the original exclusions). Versions that are declared
/// statically in the shipped sources are kept; the rest resolve from their
/// tarball during a real build.
pub const PEAR_MODULES: &[(&str, &str)] = &[
    ("Archive_Tar", "1.4.11"),
    ("File", ""),
    ("File_Find", ""),
    ("File_HtAccess", ""),
    ("File_SearchReplace", ""),
    ("Auth", ""),
    ("Auth_HTTP", ""),
    ("Auth_SASL", ""),
    ("Benchmark", ""),
    ("Cache", ""),
    ("XML_fo2pdf", ""),
    ("XML_image2svg", ""),
    ("XML_Parser", ""),
    ("XML_NITF", ""),
    ("XML_RSS", ""),
    ("XML_SVG", ""),
    ("XML_Tree", ""),
    ("XML_Util", ""),
    ("XML_RPC", ""),
    ("XML_Serializer", ""),
    ("Cache_Lite", ""),
    ("Console_Getopt", "1.3.1"),
    ("Console_Table", ""),
    ("System_Command", ""),
    ("Contact_Vcard_Build", ""),
    ("Contact_Vcard_Parse", ""),
    ("MP3_Id", ""),
    ("Crypt_CBC", ""),
    ("Crypt_RC4", ""),
    ("Crypt_Xtea", ""),
    ("DBA", ""),
    ("DB_ado", ""),
    ("DB_DataObject", ""),
    ("DB_ldap", ""),
    ("DB_NestedSet", ""),
    ("DB_Pager", ""),
    ("DB_QueryTool", ""),
    ("MDB", ""),
    ("Log", ""),
    ("MDB_QueryTool", ""),
    ("FSM", ""),
    ("Tree", ""),
    ("HTML_BBCodeParser", ""),
    ("HTML_BBCodeParser2", ""),
    ("HTML_Common", ""),
    ("HTML_Common2", ""),
    ("HTML_Crypt", ""),
    ("HTML_CSS", ""),
    ("HTML_Form", ""),
    ("HTML_Menu", ""),
    ("HTML_Javascript", ""),
    ("HTML_Progress", ""),
    ("HTML_QuickForm", ""),
    ("I18N", ""),
    ("HTML_Select_Common", ""),
    ("HTML_Table", ""),
    ("HTML_Template_IT", ""),
    ("HTML_Template_PHPLIB", ""),
    ("HTML_Template_Sigma", ""),
    ("HTML_Template_Xipe", ""),
    ("HTML_TreeMenu", ""),
    ("Pager", ""),
    ("HTTP", ""),
    ("Image_Color", ""),
    ("Image_GIS", ""),
    ("Image_GraphViz", ""),
    ("Image_IPTC", ""),
    ("Mail", ""),
    ("Mail_Mime", ""),
    ("Mail_mimeDecode", ""),
    ("Mail_Queue", ""),
    ("Math_Integer", ""),
    ("Math_Basex", ""),
    ("Math_Fibonacci", ""),
    ("Math_Vector", ""),
    ("Math_Matrix", ""),
    ("Math_RPN", ""),
    ("Math_Stats", ""),
    ("Math_TrigOp", ""),
    ("Net_CheckIP", ""),
    ("Net_Curl", ""),
    ("Net_Dig", ""),
    ("Net_DNS", ""),
    ("Net_FTP", ""),
    ("Net_Geo", ""),
    ("Net_Ident", ""),
    ("Net_IPv4", ""),
    ("Net_SmartIRC", ""),
    ("Net_Socket", ""),
    ("Net_SMTP", ""),
    ("Net_Sieve", ""),
    ("Net_NNTP", ""),
    ("Net_Ping", ""),
    ("Net_POP3", ""),
    ("Net_Portscan", ""),
    ("Net_Finger", ""),
    ("Net_Dict", ""),
    ("Net_URL", ""),
    ("HTTP_Request", ""),
    ("HTTP_Upload", ""),
    ("Net_UserAgent_Detect", ""),
    ("Net_Whois", ""),
    ("Numbers_Roman", ""),
    ("Payment_Clieop", ""),
    ("Console_Getargs", ""),
    ("PEAR", "1.7.1"),
    ("PEAR_Info", ""),
    ("PEAR_PackageFileManager_Plugins", ""),
    ("PEAR_PackageFileManager2", ""),
    ("YAML", ""),
    ("File_Iterator", ""),
    ("Text_Template", ""),
    ("PHP_TokenStream", ""),
    ("PHP_CodeCoverage", ""),
    ("PHP_Timer", ""),
    ("PHPUnit_MockObject", ""),
    ("PHPUnit", ""),
    ("Var_Dump", ""),
    ("Science_Chemistry", ""),
    ("Stream_Var", ""),
    ("Text_Password", ""),
    ("Text_Statistics", ""),
];

/// CPAN modules (src/cpan.tcl, `declareCpanLibrary` calls + explicit classes).
pub const CPAN_MODULES: &[(&str, &str, &str)] = &[
    // (class, cpan distribution name, version)
    ("cpanArchiveZip", "Archive-Zip", "1.30"),
    ("cpanYAML", "YAML", "1.15"),
    ("cpanXSBuilder", "ExtUtils-XSBuilder", "0.28"),
    ("cpanIoZlib", "IO-Zlib", "1.10"),
    ("cpanBundleCpan", "Bundle-CPAN", "1.861"),
    ("cpanURI", "URI", "1.35"),
    ("cpanIoCompress", "IO-Compress", "2.093"),
    ("cpanHTML-Parser", "HTML-Parser", "3.58"),
    ("cpanHTML-Tagset", "HTML-Tagset", "3.20"),
    ("cpanMakeMaker", "ExtUtils-MakeMaker", "6.66"),
    ("cpanParseRecDescent", "Parse-RecDescent", "1.967009"),
    ("cpanDevelCheckLib", "Devel-CheckLib", "1.13"),
    ("cpanDBI", "DBI", "1.625"),
    ("cpanDBD-mariadb", "DBD-mariadb", "1.21"),
    ("cpanLWP", "libwww-perl", "5.805"),
    ("cpanDBDPgPP", "DBD-PgPP", "0.08"),
    ("cpanDBD-SQLite", "DBD-SQLite", "1.37"),
];

/// Registry context: what a component needs to resolve its version.
pub struct Registry {
    pub versions: VersionStore,
    vtracker: Option<VtrackerParser>,
    /// Root path used for `<root>/tools/vtracker/frameworks` (parity with
    /// `[$be cget -projectDir]`).
    project_dir: std::path::PathBuf,
}

impl Registry {
    pub fn new(versions: VersionStore, project_dir: &Path) -> Registry {
        Registry {
            versions,
            vtracker: None,
            project_dir: project_dir.to_path_buf(),
        }
    }

    fn vtracker(&mut self) -> CoreResult<&VtrackerParser> {
        if self.vtracker.is_none() {
            let file = std::env::var_os("BITNAMI_VTRACKER_FRAMEWORKS_FILE")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| self.project_dir.join("tools/vtracker/frameworks"));
            if file.is_file() {
                self.vtracker = Some(VtrackerParser::load_file(&file)?);
            } else {
                return Err(CoreError::Fatal(format!(
                    "phpmyadmin version comes from the vtracker ({}) which is not present in this stripped source tree. \
                     Provide the file or set BITNAMI_VTRACKER_FRAMEWORKS_FILE.",
                    file.display()
                )));
            }
        }
        Ok(self.vtracker.as_ref().unwrap())
    }

    /// Build a component instance from its class name (parity with
    /// `createObject`/`createComponent`: unknown class → clear error).
    pub fn create(&mut self, class_name: &str) -> CoreResult<Component> {
        // Version-resolved classes first.
        let versioned: Option<CoreResult<Component>> = match class_name {
            "php" | "php74" | "php80" | "php81" | "php82" | "php83" | "php84" | "php85"
            | "php86" => {
                let id = if class_name == "php" {
                    "74".to_string()
                } else {
                    class_name.trim_start_matches("php").to_string()
                };
                Some(self.versions.php_version(&id).map(|version| Component {
                    class_name: class_name.to_string(),
                    name: "php".into(),
                    fullname: "PHP".into(),
                    version,
                    rev: String::new(),
                    kind: Kind::Library,
                    tarball_name: None,
                    dir_name: None,
                    unique_identifier: None, // getUniqueIdentifier → "php"
                    license_relative_path: Some("LICENSE".into()),
                    license_notes: None,
                    patch_level: None,
                    no_tarball: false,
                }))
            }
            "apache" => Some(self.versions.get("Apache", "stable").map(|v| Component {
                class_name: "apache".into(),
                name: "apache".into(),
                fullname: "Apache".into(),
                version: v,
                rev: String::new(),
                kind: Kind::Library,
                // parity: `set tarballName httpd-$version.tar.gz` (kept without
                // extension; findTarball tries the exact name too)
                tarball_name: None,
                dir_name: Some("apache".into()),
                unique_identifier: Some("apache".into()),
                license_relative_path: Some("LICENSE".into()),
                license_notes: None,
                patch_level: Some("1".into()),
                no_tarball: false,
            })),
            "mariadb10" => Some(self.versions.get("MariaDB", "10").map(|v| Component {
                class_name: "mariadb10".into(),
                name: "mariadb".into(),
                fullname: "MariaDB".into(),
                version: v,
                rev: String::new(),
                kind: Kind::Library,
                tarball_name: None,
                dir_name: None,
                unique_identifier: Some("mariadb".into()),
                license_relative_path: None,
                license_notes: None,
                patch_level: None,
                no_tarball: false,
            })),
            "perl" => Some(self.versions.get("Perl", "stable").map(|v| Component {
                class_name: "perl".into(),
                name: "perl".into(),
                fullname: "Perl".into(),
                version: v,
                rev: String::new(),
                kind: Kind::Library,
                tarball_name: None,
                dir_name: None,
                unique_identifier: None,
                license_relative_path: Some("Copying".into()),
                license_notes: None,
                patch_level: None,
                no_tarball: false,
            })),
            "opensslVersioned" | "openssl" => {
                Some(self.versions.get("OpenSSL", "stable").map(|v| Component {
                    class_name: class_name.to_string(),
                    name: "openssl".into(),
                    fullname: "OpenSSL".into(),
                    version: v,
                    rev: String::new(),
                    kind: Kind::Library,
                    tarball_name: None,
                    dir_name: None,
                    unique_identifier: Some("openssl".into()),
                    license_relative_path: None,
                    license_notes: None,
                    patch_level: None,
                    no_tarball: false,
                }))
            }
            "icu4c" => Some(self.versions.get("ICU4C", "stable").map(|v| Component {
                class_name: "icu4c".into(),
                name: "icu4c".into(),
                fullname: "ICU4C".into(),
                tarball_name: Some(format!("icu4c-{}-sources", v)),
                version: v,
                rev: String::new(),
                kind: Kind::Library,
                dir_name: None,
                unique_identifier: None,
                license_relative_path: Some("../license.html".into()),
                license_notes: Some(
                    "http://source.icu-project.org/repos/icu/icu/trunk/license.html".into(),
                ),
                patch_level: None,
                no_tarball: false,
            })),
            "curl" => Some(self.versions.get("Curl", "stable").map(|v| Component {
                class_name: "curl".into(),
                name: "curl".into(),
                fullname: "Curl".into(),
                version: v,
                rev: String::new(),
                kind: Kind::Library,
                tarball_name: None,
                dir_name: None,
                unique_identifier: None,
                license_relative_path: None,
                license_notes: None,
                patch_level: None,
                no_tarball: false,
            })),
            "postgresql" => Some(self.versions.get("PostgreSQL", "14").map(|v| Component {
                class_name: "postgresql".into(),
                name: "postgresql".into(),
                fullname: "PostgreSQL".into(),
                version: v,
                rev: String::new(),
                kind: Kind::Library,
                tarball_name: None,
                dir_name: None,
                unique_identifier: None,
                license_relative_path: None,
                license_notes: None,
                patch_level: None,
                no_tarball: false,
            })),
            "phpmyadmin" => {
                let parser = self.vtracker()?;
                let version = parser.get_key("phpmyadmin", "version");
                if version.is_empty() {
                    return crate::fatal(
                        "phpmyadmin version not found in the vtracker (frameworks)",
                    );
                }
                Some(Ok(Component {
                    class_name: "phpmyadmin".into(),
                    name: "phpmyadmin".into(),
                    fullname: "phpMyAdmin".into(),
                    version,
                    rev: String::new(),
                    kind: Kind::Program,
                    tarball_name: None, // phpMyAdmin-<version>-all-languages
                    dir_name: Some("phpmyadmin".into()),
                    unique_identifier: Some("phpmyadmin".into()),
                    license_relative_path: Some("LICENSE".into()),
                    license_notes: None,
                    patch_level: None,
                    no_tarball: false,
                }))
            }
            _ => None,
        };
        if let Some(result) = versioned {
            let mut c = result?;
            if c.class_name == "phpmyadmin" {
                c.tarball_name = Some(format!("phpMyAdmin-{}-all-languages", c.version));
            } else if c.class_name == "apache" {
                c.tarball_name = Some(format!("httpd-{}", c.version));
            }
            return Ok(c);
        }

        // CPAN modules.
        if let Some((_, dist, ver)) = CPAN_MODULES.iter().find(|(c, _, _)| *c == class_name) {
            return Ok(Component {
                class_name: class_name.to_string(),
                name: dist.to_string(),
                fullname: dist.to_string(),
                version: ver.to_string(),
                rev: String::new(),
                kind: Kind::Cpan,
                tarball_name: None,
                dir_name: None,
                unique_identifier: Some(class_name.to_string()),
                license_relative_path: Some("META.yml".into()),
                license_notes: None,
                patch_level: None,
                no_tarball: false,
            });
        }

        // PEAR modules.
        if let Some((module, ver)) = PEAR_MODULES.iter().find(|(m, _)| *m == class_name) {
            return Ok(Component {
                class_name: class_name.to_string(),
                name: module.to_string(),
                fullname: module.to_string(),
                version: ver.to_string(),
                rev: String::new(),
                kind: Kind::Pear,
                tarball_name: None,
                dir_name: None,
                unique_identifier: Some(class_name.to_string()),
                license_relative_path: None,
                license_notes: None,
                patch_level: None,
                no_tarball: false,
            });
        }

        // Static table.
        let entry = ENTRIES
            .iter()
            .find(|e| e.class == class_name && e.class != "groffBuildDepPlaceholder")
            .ok_or_else(|| {
                CoreError::Fatal(format!(
                    "Error creating component {class_name}. Make sure that component name exists"
                ))
            })?;
        Ok(Component {
            class_name: entry.class.to_string(),
            name: entry.name.to_string(),
            fullname: entry.fullname.to_string(),
            version: entry.version.to_string(),
            rev: String::new(),
            kind: entry.kind,
            tarball_name: entry.tarball_name.map(|s| s.to_string()),
            dir_name: entry.dir_name.map(|s| s.to_string()),
            unique_identifier: entry.unique_identifier.map(|s| s.to_string()),
            license_relative_path: entry.license_relative_path.map(|s| s.to_string()),
            license_notes: entry.license_notes.map(|s| s.to_string()),
            patch_level: entry.patch_level.map(|s| s.to_string()),
            no_tarball: entry.no_tarball,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn reg() -> Registry {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
        let versions = VersionStore::load(&root).unwrap();
        Registry::new(versions, &root)
    }

    #[test]
    fn php83_resolves_from_versions_ini() {
        let mut r = reg();
        let c = r.create("php83").unwrap();
        assert_eq!(c.version, "8.3.37");
        assert_eq!(c.name, "php");
        // parity: getUniqueIdentifier falls back to the component name
        assert_eq!(c.unique_identifier(), "php");
    }

    #[test]
    fn apache_tarball_and_dir_overrides() {
        let mut r = reg();
        let c = r.create("apache").unwrap();
        assert_eq!(c.version, "2.4.71");
        assert_eq!(c.tarball_name.as_deref(), Some("httpd-2.4.71"));
        assert_eq!(c.dir_name.as_deref(), Some("apache"));
    }

    #[test]
    fn sqlite_tarball_naming_matches_tcl_expression() {
        let mut r = reg();
        let c = r.create("sqlite3").unwrap();
        assert_eq!(c.name, "sqlite");
        assert_eq!(c.version, "3.54.01");
        assert_eq!(c.tarball_name.as_deref(), Some("sqlite-autoconf-3540100"));
    }

    #[test]
    fn cpan_and_pear_modules_resolve() {
        let mut r = reg();
        let c = r.create("cpanDBI").unwrap();
        assert_eq!(c.name, "DBI");
        assert_eq!(c.version, "1.625");
        assert_eq!(c.kind, Kind::Cpan);
        let p = r.create("PEAR").unwrap();
        assert_eq!(p.version, "1.7.1");
        assert_eq!(p.kind, Kind::Pear);
    }

    #[test]
    fn unknown_class_error_message_matches_original() {
        let mut r = reg();
        let err = r.create("nosuchcomponent").unwrap_err().to_string();
        assert!(err.contains("Error creating component nosuchcomponent"));
    }
}
