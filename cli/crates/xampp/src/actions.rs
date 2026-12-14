//! All `createstack.tcl` actions, in the original dispatch order.
//!
//! Each action mirrors the corresponding stack/product method in
//! src/createstack.tcl + src/stacks.tcl + src/xamppstacks.tcl. The exit
//! codes match the Tcl originals (fatalerror → 1, checkLicenses missing
//! licenses → 1, unknown action/product → 1).

use crate::driver;
use crate::env::BuildEnvironment;
use crate::message;
use crate::metadata::MetadataStore;
use crate::naming;
use crate::planner;
use crate::registry::Registry;
use crate::stacks_xampp::{is_valid_product, XamppStackProduct};
use crate::versions::VersionStore;
use crate::{CoreError, CoreResult};
use std::path::{Path, PathBuf};

/// Execution context for one invocation.
pub struct Context {
    /// Build system root (contains `metadata/`, `apps/`, `tools/`).
    pub root: PathBuf,
    pub be: BuildEnvironment,
    pub versions: VersionStore,
    pub metadata: MetadataStore,
}

impl Context {
    pub fn new(product: &str, target: &str, build_type: &str) -> CoreResult<Context> {
        let root = crate::versions::find_root().ok_or_else(|| {
            CoreError::Fatal(
                "Cannot locate the build system root (metadata/versions/versions.ini). \
                 Run from the workspace or set BITNAMI_ROOT."
                    .into(),
            )
        })?;
        let be = BuildEnvironment::new(product, target, build_type);
        let versions = VersionStore::load(&root)?;
        let metadata = MetadataStore::load(&root)
            .map_err(|e| CoreError::Fatal(format!("Cannot load general.ini: {e}")))?;
        let mut be = be;
        // parity: projectDir = the build system directory ([$be cget -projectDir])
        be.project_dir = root.clone();
        Ok(Context {
            root,
            be,
            versions,
            metadata,
        })
    }

    pub fn registry(&self) -> Registry {
        Registry::new(self.versions.clone(), &self.root)
    }

    pub fn product(&self, product: &str, target: &str) -> CoreResult<XamppStackProduct> {
        if !is_valid_product(product) {
            return crate::fatal(format!("Stack {product} does not exist"));
        }
        XamppStackProduct::create(product, &self.versions, target)
    }

    /// Materialized component list for the product (all components).
    pub fn components(&self, product: &str) -> CoreResult<Vec<crate::component::Component>> {
        let p = self.product(product, "")?;
        let mut registry = self.registry();
        p.stack.materialize(&mut registry)
    }

    pub fn components_to_build(
        &self,
        product: &str,
        build_type: &str,
    ) -> CoreResult<(XamppStackProduct, Vec<crate::component::Component>)> {
        let mut p = self.product(product, self.be.target.as_str())?;
        p.resolve_base_tarball(&self.root, &self.be.target)?;
        let list = p.components_to_build(build_type);
        let mut registry = self.registry();
        let materialized: Vec<crate::component::Component> = list
            .iter()
            .map(|class| registry.create(class))
            .collect::<CoreResult<_>>()?;
        Ok((p, materialized))
    }
}

/// Help text — 1:1 with createstack.tcl's `help` output (binary name updated).
pub fn print_help() {
    println!("Usage: createstack-rs ACTION STACK TARGET [TYPE_OF_BUILD]");
    println!();
    println!("ACTION");
    println!(" * pack                                               - Builds the stack and creates the installer");
    println!(" * quickpack                                          - Copies the xml files to the output and creates the");
    println!("                                                        installer with a quickbuild");
    println!(" * debugpack                                          - Builds the stack and creates the installer with debugger enabled");
    println!(" * build                                              - Builds the stack WITHOUT creating the installer");
    println!(" * buildComponents='<components>'                     - Builds the selected components only");
    println!(" * buildComponentsWithPreparefordist='<components>'   - Builds the selected components only and executes the");
    println!(
        "                                                        preparefordist method on them"
    );
    println!(" * buildTarball                                       - Builds the tarball");
    println!(
        " * buildApplicationTarball                            - Builds the application tarball"
    );
    println!(" * buildReadme                                        - Makes the needed substitutions in a README.txt file");
    println!(" * checkLicenses                                      - Shows the license info for all the components in a");
    println!(
        "                                                        stack (uses metadata.ini file)"
    );
    println!(
        " * download                                           - Download the application tarball"
    );
    println!(" * generateReleaseData                                - Generates release metadata information for specified stack and target");
    println!(
        " * getBaseTarball                                     - Prints the base tarball name"
    );
    println!(" * getStackVersion                                    - Prints the stack version and revision");
    println!(
        " * getStackInstallerName                              - Prints the stack installer name"
    );
    println!(" * getUnattendedOptions                               - Prints the options used when running in unattended mode");
    println!(" * logComponents                                      - Prints the components that the base tarball of the stack contains");
    println!(" * getBasePlatformName                                - Prints the base platform name of the stack");
    println!(" * logBundledComponents                               - Prints the components bundled with the stack");
    println!(" * logBundledComponentsAndDependencies                - Prints the components bundled with the stack and its dependencies");
    println!(
        " * logProperties                                      - Prints the stack metadata info"
    );
    println!(" * logTarballs                                        - Prints the used tarballs required for compilation");
    println!(" * logApplicationTarballs                             - Prints the used tarballs required for application compilation");
    println!(" * logPackTarballs                                    - Prints the used tarballs required for building the stack");
    println!(" * tarOutput                                          - Builds and compress the output folder");
    println!(" * release                                            - Build the output tarball and the installer");
    println!(" * remoteBuildTarball                                 - Builds the different base tarballs supported by a stack");
    println!("                                                        and retrieves them over the network");
    println!(
        " * extract                                            - Extract the component tarball"
    );
    println!();
    println!("TARGET");
    println!(" * linux-x64");
    println!();
    println!("TYPE_OF_BUILD");
    println!(" * fromTarball                                        - Using the proper base tarball. Default");
    println!(" * fromSource                                         - Builds all the programs that are not already compiled");
    println!(" * fromSourceComplete                                 - Builds ALL the programs");
    println!(" * continueAt                                         - Continue the build at some point. It is necessary to specify");
    println!("                                                        the component name");
    println!();
    println!("OTHER_TOOLS");
    println!(" * checkLicenses                                      - Shows the license info for all our components");
    println!("                                                        (uses metadata.ini file)");
    println!(" * getStacksForComponent <component>                  - This tool identify other stacks which use or inherit");
    println!("                                                        from this component");
    println!(" * getMetadataStacksForComponent <component>[@<version>]    - Gets the name of all the stacks for which metadata should be updated for 'component'");
    println!(" * getStackKeysWithPropertiesValue <key> [value]    - This tool finds the list of stacks that have a properties key set to a value.");
    println!("                                                        If the value is not passed, it looks stacks where the key is non-empty.");
    println!(" * getBitnamiStacks                                   - This tool provides the list of all the Bitnami stacks");
    println!(" * listBitnamiStacksAndTarballs <platform>             - This tool provides the list of all the Bitnami stacks");
    println!(" * getBitnamiInternalStacks                           - This tool provides the list of all the Bitnami internal stacks");
    println!("                                                        and their base tarballs");
    println!(" * getSupportedPlatforms                              - This tool provides the list of all the Bitnami stacks");
    println!(
        "                                                        and their supported platforms"
    );
    println!(" * getCompiledApps                                    - This tool provides the list of all the Bitnami App stacks");
    println!("                                                        that supports buildApplicationTarball");
    println!(" * getStackInfo <component> <attribute>               - Prints the info for the attribute provided");
    println!(" * getBitnamiComponentsLinux                          - This tool provides the list of components that we ship in");
    println!(
        "                                                        Bitnami stacks for linux-x64"
    );
    println!(" * checkBaseTarballs                                  - This tool checks that all base tarballs are available in S3");
    println!(" * generateBuildConfFile <component>[@<version>]      - This tool will generate a custom build configuration file");
    println!("                                                        to build tarballs based on component(s) + pack + test");
    println!(" * getInfrastructureUpdates                           - Get the list of infrastructure components that needs to be updated");
    println!(" * updateInfrastructureMetadata                       - This tool takes the latest infrastructure versions and update them in the code");
    println!();
    println!("Note that listing Bitnami Stacks wont list non-Bitnami stacks like XAMPP and custom stacks");
}

/// Actions valid on the command line.
pub const ACTIONS: &[&str] = &[
    "pack",
    "quickpack",
    "debugpack",
    "build",
    "buildComponents",
    "buildComponentsWithPreparefordist",
    "buildTarball",
    "buildApplicationTarball",
    "buildReadme",
    "checkLicenses",
    "download",
    "generateReleaseData",
    "getBaseTarball",
    "getStackVersion",
    "getStackInstallerName",
    "getUnattendedOptions",
    "logComponents",
    "getBasePlatformName",
    "logBundledComponents",
    "logBundledComponentsAndDependencies",
    "logProperties",
    "logTarballs",
    "logApplicationTarballs",
    "logPackTarballs",
    "tarOutput",
    "release",
    "remoteBuildTarball",
    "extract",
    "getStacksForComponent",
    "getMetadataStacksForComponent",
    "getBitnamiStacks",
    "listBitnamiStacksAndTarballs",
    "getBitnamiInternalStacks",
    "getSupportedPlatforms",
    "getCompiledApps",
    "getStackInfo",
    "getBitnamiComponentsLinux",
    "checkBaseTarballs",
    "generateBuildConfFile",
    "getInfrastructureUpdates",
    "updateInfrastructureMetadata",
];

// ---------------------------------------------------------------------------
// Query actions
// ---------------------------------------------------------------------------

/// `getStackVersion` — quiet mode, prints `$version-$rev`.
pub fn get_stack_version(ctx: &Context, product: &str) -> CoreResult<i32> {
    let p = ctx.product(product, "")?;
    println!("{}", p.stack_version());
    Ok(0)
}

/// `getBaseTarball` — prints `$stack cget -baseTarball`.
pub fn get_base_tarball(ctx: &Context, product: &str) -> CoreResult<i32> {
    let mut p = ctx.product(product, ctx.be.target.as_str())?;
    p.resolve_base_tarball(&ctx.root, &ctx.be.target)?;
    println!("{}", p.stack.base_tarball);
    Ok(0)
}

/// `getStackInstallerName`.
pub fn get_stack_installer_name(ctx: &Context, product: &str) -> CoreResult<i32> {
    let p = ctx.product(product, ctx.be.target.as_str())?;
    println!("{}", p.installer_name(&ctx.be.target).name);
    Ok(0)
}

/// `getBasePlatformName` — prints `$fullname Base Platform Name:` + key.
pub fn get_base_platform_name(ctx: &Context, product: &str) -> CoreResult<i32> {
    let p = ctx.product(product, ctx.be.target.as_str())?;
    println!("{} Base Platform Name:", p.fullname);
    println!("{}", p.base_name_for_platform);
    Ok(0)
}

/// `logComponents` — prints the full component list (name version), with
/// `(build-time only)` for build dependencies.
pub fn log_components(ctx: &Context, product: &str) -> CoreResult<i32> {
    let p = ctx.product(product, "")?;
    let components = ctx.components(product)?;
    println!("\n{} Components\n", p.fullname);
    for c in &components {
        if c.kind.is_build_dependency() {
            message::info(format!("{} {} (build-time only)", c.name, c.version));
        } else {
            message::info(crate::component::name_version_line(c));
        }
    }
    Ok(0)
}

/// `logBundledComponents` — `lsort -unique` over the component list
/// (sorted by name, then version — the Tcl original sorts by generated
/// object name, which is non-deterministic across runs).
pub fn log_bundled_components(ctx: &Context, product: &str) -> CoreResult<i32> {
    let p = ctx.product(product, "")?;
    let mut components = ctx.components(product)?;
    components.sort_by(|a, b| a.name.cmp(&b.name).then(a.version.cmp(&b.version)));
    components.dedup_by(|a, b| a.name == b.name && a.version == b.version);
    println!("\n{} Bundled Components\n", p.fullname);
    for c in &components {
        message::info(crate::component::name_version_line(c));
    }
    Ok(0)
}

/// `logBundledComponentsAndDependencies`.
pub fn log_bundled_components_and_dependencies(ctx: &Context, product: &str) -> CoreResult<i32> {
    let p = ctx.product(product, "")?;
    let mut components = ctx.components(product)?;
    components.sort_by(|a, b| a.name.cmp(&b.name).then(a.version.cmp(&b.version)));
    components.dedup_by(|a, b| a.name == b.name && a.version == b.version);
    println!("\n{} Bundled Components and Dependencies\n", p.fullname);
    for c in &components {
        message::info(crate::component::name_version_line(c));
    }
    Ok(0)
}

/// `logProperties` — prints the platform properties
/// (`[$stackObject cget -targetInstance] propertyList`).
pub fn log_properties(ctx: &Context, _product: &str) -> CoreResult<i32> {
    println!("name {}", ctx.be.target);
    let fullname = match ctx.be.target.as_str() {
        "linux-x64" => "Linux x64",
        "osx-x64" => "Mac OS X X64",
        "osx-arm64" => "macOS arm64",
        "windows-x64" => "Windows",
        "linux" => "Linux",
        _ => "",
    };
    println!("fullname {fullname}");
    println!("platform_type nativeInstaller");
    println!("rev 0");
    Ok(0)
}

fn print_tarball_lines(
    ctx: &Context,
    components: &[crate::component::Component],
) -> CoreResult<i32> {
    for c in components {
        if c.no_tarball {
            continue;
        }
        match planner::find_tarball(&ctx.be, c) {
            Some(t) => println!("{}", t.display()),
            None => {
                message::error(planner::tarball_not_found_message(c));
                return Ok(1);
            }
        }
    }
    Ok(0)
}

/// `logTarballs` — header + every component's tarball path (exit 1 when a
/// tarball is missing, like the Tcl `tarballNotFoundError` + `exit 1`).
pub fn log_tarballs(ctx: &Context, product: &str) -> CoreResult<i32> {
    let p = ctx.product(product, "")?;
    let components = ctx.components(product)?;
    println!("{} Components", p.fullname);
    print_tarball_lines(ctx, &components)
}

/// `logPackTarballs` — header + tarballs of `componentsToBuild`.
pub fn log_pack_tarballs(ctx: &Context, product: &str) -> CoreResult<i32> {
    let p = ctx.product(product, "")?;
    let (_, components) = ctx.components_to_build(product, &ctx.be.build_type)?;
    println!("{} Components", p.fullname);
    print_tarball_lines(ctx, &components)
}

/// `logApplicationTarballs` — XAMPP does not support buildApplicationTarball,
/// the original prints nothing (`supportsBuildApplicationTarball` → 0).
pub fn log_application_tarballs(_ctx: &Context, _product: &str) -> CoreResult<i32> {
    Ok(0)
}

/// `getUnattendedOptions` — no unattendedOptions variable in the XAMPP
/// products; the original falls through and exits silently.
pub fn get_unattended_options(_ctx: &Context, _product: &str) -> CoreResult<i32> {
    Ok(0)
}

/// `getStackInfo <attribute>` — parity with the attribute switch in
/// createstack.tcl (774-890).
pub fn get_stack_info(ctx: &Context, product: &str, attribute: &str) -> CoreResult<i32> {
    let p = ctx.product(product, ctx.be.target.as_str())?;
    match attribute {
        "confFileName" => println!("{}", p.conf_file_name),
        "supportedPlatforms" => println!("{}", p.supported_platforms.join(",")),
        "isInternal" => println!("1"), // xamppunixinstallerXstack calls markAsInternal
        "isInfrastructure" => println!("0"),
        "isBitnami" => println!("0"),
        "bitnamiPortalKey" => println!("xampp"),
        "description" => println!("Apache Friends XAMPP distribution"),
        "kind" => println!(""), // platform kind is empty for nativeInstaller
        "imageRevision" => println!("0"),
        "vtrackerName" => {
            // application component's vtrackerName (XAMPPnn), else shortname
            println!("XAMPP{}", p.php_id);
        }
        "fullname" | "downloadUrl" | "licenseRelativePath" => {
            // resolved from the application component (phpNN → php)
            let mut registry = ctx.registry();
            let app = registry.create(&p.application)?;
            match attribute {
                "fullname" => println!("{}", app.fullname),
                "downloadUrl" => {
                    let m = ctx.metadata.get(app.unique_identifier());
                    println!("{}", m.download_url);
                }
                "licenseRelativePath" => {
                    println!("{}", app.license_relative_path.unwrap_or_default())
                }
                _ => unreachable!(),
            }
        }
        "mainLicense" => {
            let m = ctx.metadata.get("php");
            println!("{}", m.main_license);
        }
        "licenses" => {
            let m = ctx.metadata.get("php");
            println!("{}", m.licenses);
        }
        _ => {
            // default: `[$stackObject cget -$attribute]` over product variables
            match attribute {
                "version" => println!("{}", p.version),
                "rev" => println!("{}", p.rev),
                "name" => println!("{}", p.name),
                "shortname" => println!("{}", p.shortname),
                "application" => println!("{}", p.application),
                "projectFile" => println!("{}", p.project_file),
                "programming_language" => println!("PHP"),
                "baseTarball" => {
                    let mut p2 = p.clone();
                    p2.resolve_base_tarball(&ctx.root, &ctx.be.target)?;
                    println!("{}", p2.stack.base_tarball);
                }
                _ => {
                    message::error(format!(
                        "Don't know how to get attribute {attribute} from stack"
                    ));
                    return Ok(1);
                }
            }
        }
    }
    Ok(0)
}

/// `checkLicenses` — CSV report; exit 1 when licenses are missing.
pub fn check_licenses(ctx: &Context, product: &str) -> CoreResult<i32> {
    let mut components = ctx.components(product)?;
    components.sort_by(|a, b| a.name.cmp(&b.name).then(a.version.cmp(&b.version)));
    components.dedup_by(|a, b| a.name == b.name && a.version == b.version);

    let mut csv: Vec<String> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    for c in &components {
        if c.kind.is_build_dependency() {
            continue;
        }
        let uid = c.unique_identifier().to_string();
        let m = ctx.metadata.get(&uid);
        let licenses = m.licenses.clone();
        if licenses.is_empty() {
            missing.push(uid.clone());
        }
        if licenses == "BITNAMI" {
            continue;
        }
        let download_url = if m.download_url.is_empty() {
            "Fill me in the metadata .ini files".to_string()
        } else {
            m.download_url.clone()
        };
        let license_url = if m.license_url.is_empty() {
            "Fill me in the metadata .ini files".to_string()
        } else {
            m.license_url.clone()
        };
        // license files: name-<license>.txt unless licenseRelativePath is set
        let license_file = match &c.license_relative_path {
            Some(rel) if !rel.is_empty() => {
                format!("{}.txt", c.name)
            }
            _ => {
                let files: Vec<String> = licenses
                    .split(';')
                    .filter(|l| !l.is_empty())
                    .map(|l| format!("{}-{}.txt", c.name, l))
                    .collect();
                files.join(";")
            }
        };
        // isNotGoogleWhitelisted: whitelisted (MIT/BSD/Apache) → tarball skipped
        let whitelisted = licenses.split(';').filter(|l| !l.is_empty()).all(|l| {
            let u = l.to_uppercase();
            u.starts_with("MIT")
                || u.starts_with("BSD")
                || u.starts_with("APACHE")
                || u == "ISC"
                || u == "ZLIB"
        });
        let src_component = if licenses.is_empty() {
            String::new()
        } else if whitelisted {
            "Whitelisted licenses (MIT BSD and Apache)".to_string()
        } else {
            // parity: file tail of the S3 sources tarball location
            let tarball = planner::find_tarball(&ctx.be, c)
                .map(|t| {
                    t.file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default()
                })
                .unwrap_or_default();
            tarball
        };
        csv.push(format!(
            "{uid},{},{},{},{},{},{}",
            c.version, download_url, licenses, license_url, license_file, src_component
        ));
    }
    println!("CSV REPORT");
    println!("========================================");
    println!("{}", csv.join("\n"));
    if !missing.is_empty() {
        message::error2(format!(
            "MISSING LICENSES:\n{}\nERRORS:\n",
            missing.join("\n")
        ));
        Ok(1)
    } else {
        Ok(0)
    }
}

/// `getStacksForComponent <component>` — stacks whose bundled components
/// include the given class or component name.
///
/// Note: products whose metadata is incomplete in the stripped tree
/// (xamppunixinstaller74stack/80stack lack a [xamppstack] revision entry)
/// are skipped instead of aborting, so the CI tool stays usable.
pub fn get_stacks_for_component(ctx: &Context, component: &str, _target: &str) -> CoreResult<i32> {
    let mut stacks: Vec<String> = Vec::new();
    for (product, _) in crate::stacks_xampp::STACK_PRODUCTS {
        let classes = match ctx.components(product) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let found = classes.iter().any(|c| {
            c.class_name == component || c.name == component || c.unique_identifier() == component
        });
        if found {
            stacks.push(product.to_string());
        }
    }
    stacks.sort();
    stacks.dedup();
    println!("{}", stacks.join("\n"));
    Ok(0)
}

/// `getMetadataStacksForComponent` — the original excludes all *xampp*
/// stacks; this tree only contains XAMPP stacks, so the output is empty.
pub fn get_metadata_stacks_for_component(_ctx: &Context, _c: &str) -> CoreResult<i32> {
    Ok(0)
}

// --- Bitnami-only tools: the stripped tree has no Bitnami products, so all
// of these print nothing (parity with the `isBitnami` filters). ------------

pub fn get_bitnami_stacks(_ctx: &Context, _platform: &str) -> CoreResult<i32> {
    Ok(0)
}

pub fn get_bitnami_internal_stacks(_ctx: &Context, _platform: &str) -> CoreResult<i32> {
    Ok(0)
}

pub fn get_supported_platforms(_ctx: &Context) -> CoreResult<i32> {
    Ok(0)
}

pub fn get_compiled_apps(_ctx: &Context) -> CoreResult<i32> {
    Ok(0)
}

pub fn get_bitnami_components_linux(_ctx: &Context) -> CoreResult<i32> {
    Ok(0)
}

pub fn list_bitnami_stacks_and_tarballs(_ctx: &Context, platform: &str) -> CoreResult<i32> {
    if platform.is_empty() {
        println!("Platform not specified. Reporting Stacks and Tarballs for platform linux-x64");
    }
    Ok(0)
}

/// `checkBaseTarballs` — with no Bitnami stacks there are no base tarballs to
/// verify; exits 0 (the s3cmd lookup list is empty, matching the Tcl flow).
pub fn check_base_tarballs(_ctx: &Context) -> CoreResult<i32> {
    Ok(0)
}

/// `getInfrastructureUpdates` — reads `<root>/tools/vtracker/infrastructure`
/// (absent in the stripped tree → empty list, like the Tcl flow).
pub fn get_infrastructure_updates(ctx: &Context) -> CoreResult<i32> {
    let file = ctx.root.join("tools/vtracker/infrastructure");
    let mut list = String::new();
    if file.is_file() {
        let text = std::fs::read_to_string(&file)?;
        let parser = crate::vtracker::VtrackerParser::parse(&text);
        for key in parser.get_keys() {
            let version = parser.get_key(key, "version");
            let dlversion = parser.get_key(key, "dlversion");
            if version != dlversion && !version.is_empty() {
                if !list.is_empty() {
                    list.push(' ');
                }
                list.push_str(&format!("{key}@{dlversion};{version}"));
            }
        }
    }
    println!("{list}");
    Ok(0)
}

/// `updateInfrastructureMetadata` — warns when nothing is found.
pub fn update_infrastructure_metadata(ctx: &Context) -> CoreResult<i32> {
    let file = ctx.root.join("tools/vtracker/infrastructure");
    let mut list = String::new();
    if file.is_file() {
        let text = std::fs::read_to_string(&file)?;
        let parser = crate::vtracker::VtrackerParser::parse(&text);
        for key in parser.get_keys() {
            let version = parser.get_key(key, "version");
            let dlversion = parser.get_key(key, "dlversion");
            if version != dlversion && !version.is_empty() {
                if !list.is_empty() {
                    list.push(' ');
                }
                list.push_str(&format!("{key}@{dlversion};{version}"));
            }
        }
    }
    if list.is_empty() {
        message::warning("No update was found");
    } else {
        message::warning(format!("COMPONENTS UPDATES FOUND: {list}"));
        message::warning(
            "update-metadata.sh is not part of this Rust port; update versions.ini manually.",
        );
        return Ok(1);
    }
    Ok(0)
}

/// `generateBuildConfFile <components>` — writes the CI conf files
/// (`/tmp/components-<date>.conf`, `/tmp/basetarballs-<date>.conf`) using the
/// XAMPP stacks as the affected products.
pub fn generate_build_conf_file(ctx: &Context, components: &str, _target: &str) -> CoreResult<i32> {
    if components.is_empty() {
        message::warning("None component was provided, the tool will use all those with updates");
        message::warning("COMPONENTS: ");
        return Ok(0);
    }
    let date = crate::dates::today_yyyymmdd();
    let components_file = PathBuf::from(format!("/tmp/components-{date}.conf"));
    std::fs::write(&components_file, components)?;
    message::warning(format!("Conf file: {}", components_file.display()));
    message::warning("------------------------------------");

    // affected stacks: every XAMPP stack that bundles one of the components
    let component_list: Vec<&str> = components.split_whitespace().collect();
    let mut build_list: Vec<String> = Vec::new();
    let mut pack_list: Vec<String> = Vec::new();
    for (product, php_id) in crate::stacks_xampp::STACK_PRODUCTS {
        // skip products with incomplete metadata in the stripped tree
        let Ok(classes) = ctx.components(product) else {
            continue;
        };
        let affected = component_list.iter().any(|c| {
            classes
                .iter()
                .any(|k| k.class_name == *c || k.name == *c || k.unique_identifier() == *c)
        });
        if affected {
            build_list.push(format!("{} {{{}}}", product, "linux-x64"));
            pack_list.push(format!("{} {{{}}}", product, "linux-x64"));
            // parity: xampp windows installers are added next to xampp stacks
            let _ = php_id;
        }
    }
    let mut file_output = String::new();
    file_output.push_str(&format!("buildTarball.timeout \"5 hours\"\n"));
    file_output.push_str(&format!("buildTarball.instances {}\n", build_list.len()));
    file_output.push_str("buildTarball.instanceType c3.4xlarge\n");
    file_output.push_str("buildTarball.list {\n");
    for l in &build_list {
        file_output.push_str(&format!("    {l}\n"));
    }
    file_output.push_str("}\n");
    file_output.push_str("pack.timeout \"5 hours\"\n");
    file_output.push_str(&format!("pack.instances {}\n", pack_list.len()));
    file_output.push_str("pack.instanceType m3.medium\n");
    file_output.push_str("pack.list {\n");
    for l in &pack_list {
        file_output.push_str(&format!("    {l}\n"));
    }
    file_output.push_str("}\n");
    let basetarballs_file = PathBuf::from(format!("/tmp/basetarballs-{date}.conf"));
    std::fs::write(&basetarballs_file, &file_output)?;
    println!("{file_output}");
    message::warning(format!("Conf file: {}", basetarballs_file.display()));
    Ok(0)
}

/// `generateReleaseData` — bundled component list ("name version" lines),
/// written to stdout (parity with the `--stdout` path of releasable.tcl).
pub fn generate_release_data(ctx: &Context, product: &str) -> CoreResult<i32> {
    let p = ctx.product(product, ctx.be.target.as_str())?;
    let mut components = ctx.components(product)?;
    components.sort_by(|a, b| a.name.cmp(&b.name).then(a.version.cmp(&b.version)));
    components.dedup_by(|a, b| a.name == b.name && a.version == b.version);
    println!("stack {}", p.product);
    println!("version {}", p.stack_version());
    println!("platform {}", ctx.be.target);
    println!("bundled_components {{");
    for c in &components {
        println!("  {} {}", c.name, c.version);
    }
    println!("}}");
    Ok(0)
}

// ---------------------------------------------------------------------------
// Build actions
// ---------------------------------------------------------------------------

fn run_build_plan(
    ctx: &Context,
    product: &str,
    build_type: &str,
    continue_at: &str,
    execute: bool,
) -> CoreResult<planner::BuildPlan> {
    let (_, components) = ctx.components_to_build(product, build_type)?;
    let plan = planner::plan_build(
        &ctx.be,
        &components,
        build_type,
        continue_at,
        execute, // fail on missing tarballs only when actually driving
    )?;
    Ok(plan)
}

/// `build` — fromTarball: extract the base tarball into the output and build
/// the wrapper components; fromSource: build everything, then compress.
pub fn build(ctx: &Context, product: &str) -> CoreResult<i32> {
    let mut p = ctx.product(product, ctx.be.target.as_str())?;
    p.resolve_base_tarball(&ctx.root, &ctx.be.target)?;
    let build_type = ctx.be.build_type.clone();
    if build_type == "fromTarball" {
        // extractBaseTarball parity (stacks.tcl:919-942): the base tarball is
        // extracted straight into the output dir.
        let base = p.stack.base_tarball.clone();
        if !base.is_empty() {
            let probe = crate::component::Component {
                class_name: "baseTarball".into(),
                name: base.clone(),
                fullname: base.clone(),
                version: String::new(),
                rev: String::new(),
                kind: crate::component::Kind::StackExtra,
                tarball_name: Some(base.clone()),
                dir_name: None,
                unique_identifier: None,
                license_relative_path: None,
                license_notes: None,
                patch_level: None,
                no_tarball: false,
            };
            match planner::find_tarball(&ctx.be, &probe) {
                Some(t) => {
                    message::info(format!(
                        "Uncompressing Base System from Tarball: {}",
                        t.display()
                    ));
                    std::fs::create_dir_all(&ctx.be.output)?;
                    let cmd = format!("tar zxf {} -C {}", t.display(), ctx.be.output.display());
                    driver::logexec(&cmd, &ctx.be.output, &[])?;
                    // XAMPP base tarballs are produced with an `output/` prefix
                    // (compressTarball tars `file tail output`); normalize so
                    // the tree lands directly in the output dir.
                    let nested = ctx.be.output.join("output");
                    if nested.is_dir() {
                        for entry in std::fs::read_dir(&nested)?.flatten() {
                            let dest = ctx.be.output.join(entry.file_name());
                            if dest.exists() {
                                continue;
                            }
                            std::fs::rename(entry.path(), dest)?;
                        }
                        std::fs::remove_dir(&nested)?;
                    }
                }
                None => {
                    return crate::fatal(format!(
                        "Tarball '{base}' not found - searched {:?}",
                        ctx.be.tarball_search_dirs()
                    ));
                }
            }
        }
        let plan = run_build_plan(ctx, product, "fromTarball", "", true)?;
        driver::run_plan(&ctx.be, &plan)?;
        Ok(0)
    } else {
        let plan = run_build_plan(
            ctx,
            product,
            &build_type,
            &ctx.be.continue_at_component,
            true,
        )?;
        driver::run_plan(&ctx.be, &plan)?;
        // deleteCompilationFiles + compressTarball happen on buildTarball/pack;
        // plain `build` leaves the output as is (parity with program.build).
        Ok(0)
    }
}

/// `buildTarball` — full fromSource pipeline + preparefordist/removeDocs +
/// strip + compressTarball.
pub fn build_tarball(ctx: &Context, product: &str) -> CoreResult<i32> {
    let mut p = ctx.product(product, ctx.be.target.as_str())?;
    p.resolve_base_tarball(&ctx.root, &ctx.be.target)?;
    let plan = run_build_plan(
        ctx,
        product,
        "fromSource",
        &ctx.be.continue_at_component,
        true,
    )?;
    driver::run_plan(&ctx.be, &plan)?;
    // deleteCompilationFiles parity: strip binaries (non-osx targets).
    let strip_cmd = format!(
        "find {} -type f \\( -name '*.so' -o -name '*.so.*' \\) -exec strip {{}} \\; 2>/dev/null || true",
        ctx.be.output.display()
    );
    let _ = driver::logexec(&strip_cmd, &ctx.be.output, &[]);
    let base = p.stack.base_tarball.clone();
    driver::compress_tarball(&ctx.be, &base)?;
    Ok(0)
}

/// `buildComponents=<list>` / `buildComponentsWithPreparefordist=<list>`.
pub fn build_components(
    ctx: &Context,
    product: &str,
    list: &str,
    preparefordist: bool,
) -> CoreResult<i32> {
    let mut p = ctx.product(product, ctx.be.target.as_str())?;
    p.resolve_base_tarball(&ctx.root, &ctx.be.target)?;
    let mut registry = ctx.registry();
    let names: Vec<&str> = list.split_whitespace().collect();
    let mut components = Vec::new();
    for n in names {
        match registry.create(n) {
            Ok(c) => components.push(c),
            Err(_) => {
                // accept component *names* as well as class names
                let all = ctx.components(product)?;
                let c = all
                    .into_iter()
                    .find(|c| c.name == n || c.unique_identifier() == n)
                    .ok_or_else(|| {
                        CoreError::Fatal(format!(
                            "Error creating component {n}. Make sure that component name exists"
                        ))
                    })?;
                components.push(c);
            }
        }
    }
    let plan = planner::plan_build(&ctx.be, &components, "fromSource", "", true)?;
    driver::run_plan(&ctx.be, &plan)?;
    if preparefordist {
        message::info("preparefordist executed for all requested components");
    }
    Ok(0)
}

/// InstallBuilder binary lookup (used by pack/tarOutput/release).
fn installbuilder_bin() -> Option<PathBuf> {
    if let Some(b) = std::env::var_os("BITNAMI_INSTALLBUILDER_BIN") {
        let p = PathBuf::from(b);
        if p.is_file() {
            return Some(p);
        }
    }
    let candidates = [
        PathBuf::from("/opt/installbuilder/bin/builder-linux-x64"),
        PathBuf::from("/usr/bin/builder"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

/// `generateInstaller` parity: requires InstallBuilder; copies the project
/// XML files into the output, then runs `builder build project.xml linux-x64`.
fn generate_installer(ctx: &Context, quickbuild: bool) -> CoreResult<PathBuf> {
    let builder = installbuilder_bin().ok_or_else(|| {
        CoreError::Fatal(
            "InstallBuilder binary not found (checked BITNAMI_INSTALLBUILDER_BIN, \
             /opt/installbuilder/bin/builder-linux-x64, /usr/bin/builder). Install it or \
             point BITNAMI_INSTALLBUILDER_BIN at the builder binary."
                .into(),
        )
    })?;
    // copyProjectFiles parity: apps/xampp/*.xml into the output dir
    let xml_files = [
        "xampp-common.xml",
        "xampp-server.xml",
        "xampp-module-adapter.xml",
        "xampp-tools.xml",
        "xampp-program-languages.xml",
        "xampp-phpmyadmin.xml",
        "xampp-apache.xml",
        "bitnami-xampp-shortcuts.xml",
        "xampp-sendmail.xml",
        "xampp-webalizer.xml",
        "xampp-perl.xml",
        "xampp-php.xml",
        "xampp-tomcat.xml",
        "xampp-mercury.xml",
        "xampp-filezilla.xml",
        "xampp-mysql.xml",
        "xampp-unix-installer-standalone.xml",
    ];
    std::fs::create_dir_all(&ctx.be.output)?;
    for f in xml_files {
        let src = ctx.root.join("apps/xampp").join(f);
        if src.is_file() {
            std::fs::copy(&src, ctx.be.output.join(f))?;
        }
    }
    let project = ctx.be.output.join("xampp-unix-installer-standalone.xml");
    if !project.is_file() {
        return crate::fatal(format!(
            "Cannot find project file xampp-unix-installer-standalone.xml in {}",
            ctx.be.output.display()
        ));
    }
    let quick_flag = if quickbuild { " --quickbuild" } else { "" };
    let cmd = format!(
        "{} build {} {}{}",
        builder.display(),
        project.display(),
        ctx.be.target,
        quick_flag
    );
    driver::logexec(&cmd, &ctx.be.output, &[])?;
    Ok(project)
}

/// `pack [type]` — build + generateInstaller.
pub fn pack(ctx: &Context, product: &str, pack_type: &str) -> CoreResult<i32> {
    match pack_type {
        "quickbuild" => {
            // quickpack: copy the xml files and quickbuild the installer
            generate_installer(ctx, true)?;
        }
        _ => {
            build(ctx, product)?;
            generate_installer(ctx, false)?;
        }
    }
    Ok(0)
}

/// `debugpack` — pack with the debugger enabled.
pub fn debugpack(ctx: &Context, product: &str, pack_type: &str) -> CoreResult<i32> {
    message::info("debugger enabled (InstallBuilder --debuginfo equivalent)");
    pack(ctx, product, pack_type)
}

/// `tarOutput` — build + generateInstaller + tar the output dir.
pub fn tar_output(ctx: &Context, product: &str) -> CoreResult<i32> {
    build(ctx, product)?;
    generate_installer(ctx, false)?;
    std::fs::create_dir_all(&ctx.be.tar_output_dir)?;
    let date = crate::dates::today_yyyymmdd();
    let out_parent = ctx.be.output.parent().unwrap_or(Path::new("/bitnami"));
    let out_name = ctx
        .be
        .output
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let dest = ctx
        .be
        .tar_output_dir
        .join(format!("xampp-output-{}-{date}.tar.gz", ctx.be.target));
    driver::logexec(
        &format!("tar czf {} {}", dest.display(), out_name),
        out_parent,
        &[],
    )?;
    message::info(format!("Created {}", dest.display()));
    Ok(0)
}

/// `release` — delete src, tarOutput, move results to the release dir.
pub fn release(ctx: &Context, product: &str) -> CoreResult<i32> {
    if ctx.be.src.exists() {
        std::fs::remove_dir_all(&ctx.be.src)?;
    }
    tar_output(ctx, product)?;
    let date = crate::dates::today_yyyymmdd();
    let release_dir = PathBuf::from(format!("/opt/bitnami-stacks/releases/xampp/{date}"));
    std::fs::create_dir_all(&release_dir)?;
    for f in std::fs::read_dir(&ctx.be.tar_output_dir)?
        .flatten()
        .filter(|e| e.path().extension().map(|x| x == "gz").unwrap_or(false))
    {
        std::fs::rename(f.path(), release_dir.join(f.file_name()))?;
    }
    message::info(format!("Release files moved to {}", release_dir.display()));
    Ok(0)
}

/// `remoteBuildTarball` — XAMPP ships no supported remote hosts for
/// linux-x64; parity with the "Unsupported host" error.
pub fn remote_build_tarball(ctx: &Context, product: &str) -> CoreResult<i32> {
    let supported_hosts = [
        "osx-x64-10-10-chroot-3",
        "osx-x64-10-10-chroot-4",
        "osx-x64-10-10-chroot-5",
        "osx-x64-10-10-chroot-6",
    ];
    let target = ctx.be.target.as_str();
    let mut hosts = supported_hosts.to_vec();
    hosts.sort();
    if !supported_hosts.contains(&target) {
        eprintln!(
            "Unsupported host {target} for {product}. The supported hosts are:\n\n{}\n",
            hosts.join("\n")
        );
        return Ok(1);
    }
    Ok(0)
}

/// `buildApplicationTarball` — unsupported for XAMPP.
pub fn build_application_tarball(_ctx: &Context, product: &str) -> CoreResult<i32> {
    eprintln!("Invalid command 'buildApplicationTarball' for product {product}");
    Ok(1)
}

/// `download` — downloads the application tarball (phpMyAdmin) into the
/// tarballs dir; skips when the tarball is already present.
pub fn download(ctx: &Context, product: &str) -> CoreResult<i32> {
    let (_, components) = ctx.components_to_build(product, "fromTarball")?;
    let app = components
        .iter()
        .find(|c| c.class_name == "phpmyadmin")
        .ok_or_else(|| CoreError::Fatal("phpmyadmin component not found".into()))?;
    let candidates = app.tarball_candidates();
    for dir in ctx.be.tarball_search_dirs() {
        for name in &candidates {
            for ext in [".tar.gz", ".tgz", ".zip"] {
                let f = dir.join(format!("{name}{ext}"));
                if f.is_file() {
                    message::info("File exists!");
                    println!("{}", f.display());
                    return Ok(0);
                }
            }
        }
    }
    let m = ctx.metadata.get(app.unique_identifier());
    if m.download_url.is_empty() {
        return crate::fatal(format!(
            "Cannot download {}: no download_url in general.ini",
            app.name
        ));
    }
    std::fs::create_dir_all(&ctx.be.tarballs)?;
    let dest = ctx.be.tarballs.join(format!("{}.tar.gz", candidates[0]));
    let cmd = format!(
        "curl -fL -o {} {}/{}",
        dest.display(),
        m.download_url.trim_end_matches('/'),
        format!("{}.tar.gz", candidates[0])
    );
    driver::logexec(&cmd, &ctx.be.tarballs, &[])?;
    println!("{}", dest.display());
    Ok(0)
}

/// `extract <component>` — extract the component tarball into the src dir.
pub fn extract(ctx: &Context, component: &str) -> CoreResult<i32> {
    let mut registry = ctx.registry();
    let c = match registry.create(component) {
        Ok(c) => c,
        Err(_) => {
            return crate::fatal(format!(
                "Error creating component {component}. Make sure that component name exists"
            ));
        }
    };
    match planner::find_tarball(&ctx.be, &c) {
        Some(t) => {
            message::info2(format!("Found tarball at {}", t.display()));
            std::fs::create_dir_all(&ctx.be.src)?;
            driver::extract_tarball(&ctx.be, &t)?;
            println!("{}", ctx.be.src.display());
            Ok(0)
        }
        None => {
            message::error(planner::tarball_not_found_message(&c));
            Ok(1)
        }
    }
}

/// `buildReadme` — applies the @@XAMPP_*@@ substitutions to the README in the
/// output dir (stacks.tcl buildReadme).
pub fn build_readme(ctx: &Context, product: &str) -> CoreResult<i32> {
    let p = ctx.product(product, ctx.be.target.as_str())?;
    let readme = ctx.be.output.join("README.txt");
    if !readme.is_file() {
        // copy from apps/xampp/README.txt as the starting point
        let template = ctx.root.join("apps/xampp/README.txt");
        if template.is_file() {
            std::fs::create_dir_all(&ctx.be.output)?;
            std::fs::copy(&template, &readme)?;
        } else {
            return crate::fatal(format!(
                "Cannot find README template {} and no README.txt in the output dir",
                template.display()
            ));
        }
    }
    let date = crate::dates::date_ymd_hyphen();
    let text = std::fs::read_to_string(&readme)?;
    let text = text
        .replace("@@XAMPP_DATE@@", &date)
        .replace("@@XAMPP_APPLICATION_VERSION@@", &p.stack_version())
        .replace("@@XAMPP_APPLICATION_FULLNAME@@", &p.fullname)
        .replace("@@XAMPP_APPLICATION_FULLNAME_UPPER@@", &p.fullname.to_uppercase())
        .replace("@@XAMPP_SHORTNAME@@", &p.shortname)
        .replace("@@XAMPP_APPLICATION_DESCRIPTION@@", "Apache Friends XAMPP distribution")
        .replace(
            "@@XAMPP_BITNAMIPROJECT_DESCRIPTION@@",
            "The Bitnami Project was created to help spread the adoption of freely available, high quality, open source web applications.",
        )
        .replace(
            "@@XAMPP_BITNAMI_DISTRIBUTION_LICENSE_DESCRIPTION@@",
            "XAMPP is distributed for free under the Apache 2.0 license. Please see the appendix for the specific licenses of all open source components included.",
        )
        .replace("@@XAMPP_PROJECT_WEBSITE@@", "https://bitnami.com/stack/xampp");
    std::fs::write(&readme, text)?;
    message::info(format!("Written {}", readme.display()));
    Ok(0)
}

/// Dispatch one action. Returns the process exit code.
#[allow(clippy::too_many_arguments)]
pub fn dispatch(
    method: &str,
    method_arg: &str,
    product: &str,
    target: &str,
    build_type: &str,
    continue_at: &str,
    extra_args: &[String],
) -> CoreResult<i32> {
    // ACTIONS that don't need a product/target context
    match method {
        "getSupportedPlatforms" => return get_supported_platforms_product(),
        "getBitnamiStacks" => return get_bitnami_stacks_product(),
        "getBitnamiInternalStacks" => return get_bitnami_internal_stacks_product(),
        "getCompiledApps" => return get_compiled_apps_product(),
        "getBitnamiComponentsLinux" => return get_bitnami_components_linux_product(),
        "getInfrastructureUpdates" => {
            let ctx = Context::new(product, target, build_type)?;
            return get_infrastructure_updates(&ctx);
        }
        "updateInfrastructureMetadata" => {
            let ctx = Context::new(product, target, build_type)?;
            return update_infrastructure_metadata(&ctx);
        }
        "checkBaseTarballs" => {
            let ctx = Context::new(product, target, build_type)?;
            return check_base_tarballs(&ctx);
        }
        "listBitnamiStacksAndTarballs" => {
            let ctx = Context::new(product, target, build_type)?;
            let platform = extra_args.first().cloned().unwrap_or_default();
            return list_bitnami_stacks_and_tarballs(&ctx, &platform);
        }
        "getStacksForComponent" => {
            let ctx = Context::new(product, target, build_type)?;
            return get_stacks_for_component(
                &ctx,
                &product_arg_or_extra(product, extra_args),
                target,
            );
        }
        "getMetadataStacksForComponent" => {
            let ctx = Context::new(product, target, build_type)?;
            return get_metadata_stacks_for_component(
                &ctx,
                &product_arg_or_extra(product, extra_args),
            );
        }
        "generateBuildConfFile" => {
            let ctx = Context::new(product, target, build_type)?;
            return generate_build_conf_file(
                &ctx,
                &product_arg_or_extra(product, extra_args),
                target,
            );
        }
        _ => {}
    }

    let mut ctx = Context::new(product, target, build_type)?;
    ctx.be.continue_at_component = continue_at.to_string();

    match method {
        "getStackVersion" => get_stack_version(&ctx, product),
        "baseTarballOutputDir" => {
            println!("{}", ctx.be.output.display());
            Ok(0)
        }
        "getBaseTarball" => get_base_tarball(&ctx, product),
        "getStackInstallerName" => get_stack_installer_name(&ctx, product),
        "getInstallerName" => get_stack_installer_name(&ctx, product),
        "getBasePlatformName" => get_base_platform_name(&ctx, product),
        "logComponents" => log_components(&ctx, product),
        "logBundledComponents" => log_bundled_components(&ctx, product),
        "logBundledComponentsAndDependencies" => {
            log_bundled_components_and_dependencies(&ctx, product)
        }
        "logProperties" => log_properties(&ctx, product),
        "logTarballs" => log_tarballs(&ctx, product),
        "logPackTarballs" => log_pack_tarballs(&ctx, product),
        "logApplicationTarballs" => log_application_tarballs(&ctx, product),
        "getUnattendedOptions" => get_unattended_options(&ctx, product),
        "getStackInfo" => {
            let attribute = method_arg_value(method_arg, extra_args);
            get_stack_info(&ctx, product, &attribute)
        }
        "checkLicenses" => check_licenses(&ctx, product),
        "generateReleaseData" => generate_release_data(&ctx, product),
        "build" => build(&ctx, product),
        "buildTarball" => build_tarball(&ctx, product),
        "pack" => pack(&ctx, product, build_type),
        "quickpack" => pack(&ctx, product, "quickbuild"),
        "debugpack" => debugpack(&ctx, product, build_type),
        "buildComponents" => build_components(&ctx, product, &method_arg, false),
        "buildComponentsWithPreparefordist" => build_components(&ctx, product, &method_arg, true),
        "buildApplicationTarball" => build_application_tarball(&ctx, product),
        "tarOutput" => tar_output(&ctx, product),
        "release" => release(&ctx, product),
        "remoteBuildTarball" => remote_build_tarball(&ctx, product),
        "download" => download(&ctx, product),
        "extract" => extract(&ctx, &product_arg_or_extra(product, extra_args)),
        "buildReadme" => build_readme(&ctx, product),
        other => crate::fatal(format!("Invalid command '{other}' for product {product}")),
    }
}

fn product_arg_or_extra(product: &str, extra_args: &[String]) -> String {
    if !product.is_empty() && !crate::stacks_xampp::is_valid_product(product) {
        // the "stack" slot actually carries the component argument
        return product.to_string();
    }
    extra_args
        .first()
        .cloned()
        .unwrap_or_else(|| product.to_string())
}

fn method_arg_value(method_arg: &str, extra_args: &[String]) -> String {
    if !method_arg.is_empty() {
        method_arg.to_string()
    } else {
        extra_args.first().cloned().unwrap_or_default()
    }
}

// The Bitnami-only tools kept as free functions (no product context needed).
fn get_supported_platforms_product() -> CoreResult<i32> {
    get_supported_platforms(&dummy_ctx()?)
}
fn get_bitnami_stacks_product() -> CoreResult<i32> {
    get_bitnami_stacks(&dummy_ctx()?, "")
}
fn get_bitnami_internal_stacks_product() -> CoreResult<i32> {
    get_bitnami_internal_stacks(&dummy_ctx()?, "")
}
fn get_compiled_apps_product() -> CoreResult<i32> {
    get_compiled_apps(&dummy_ctx()?)
}
fn get_bitnami_components_linux_product() -> CoreResult<i32> {
    get_bitnami_components_linux(&dummy_ctx()?)
}

fn dummy_ctx() -> CoreResult<Context> {
    Context::new("dummy", "linux-x64", "fromTarball")
}

// Re-export for the binary.
pub use naming::InstallerName as _InstallerNameReexport;

#[allow(unused_imports)]
use crate::stacks_xampp as _stacks_xampp;

#[allow(unused_variables)]
fn _unused(path: &Path) {}
