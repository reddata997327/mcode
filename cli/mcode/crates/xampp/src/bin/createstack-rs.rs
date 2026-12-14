//! createstack-rs — 1:1 Rust rebuild of the `createstack.tcl` entry point.
//!
//! CLI parity contract (createstack.tcl:1-157):
//!
//! ```text
//! createstack-rs ACTION STACK TARGET [TYPE_OF_BUILD] [continueAtComponent]
//! createstack-rs ACTION=<arg> STACK TARGET ...     # e.g. buildComponents=apache,php
//! createstack-rs help                              # prints the help text
//! ```
//!
//! * `getStackVersion` / `baseTarballOutputDir` run in quiet mode
//!   (BITNAMI_QUIET_MODE parity)
//! * `buildTarball` / `remoteBuildTarball` default the build type to
//!   `fromSource`, everything else to `fromTarball`
//! * `TYPE_OF_BUILD == continueAt` takes an optional 5th argument naming the
//!   component to resume from
//!
//! Exit codes follow the Tcl originals: 0 on success, 1 on any fatal error.

use std::panic::AssertUnwindSafe;
use std::process::exit;
use xampp_build_core::actions;
use xampp_build_core::message;

fn main() {
    // Pipe-safety: when stdout is closed early (`| head`), exit quietly with
    // the SIGPIPE convention instead of panicking like the Tcl SIGPIPE death.
    let result = std::panic::catch_unwind(AssertUnwindSafe(run));
    match result {
        Ok(()) => exit(0),
        Err(payload) => {
            let msg = payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            if msg.contains("Broken pipe") || msg.contains("failed printing to stdout") {
                exit(141);
            }
            std::panic::resume_unwind(payload);
        }
    }
}

fn run() {
    let argv: Vec<String> = std::env::args().skip(1).collect();

    if argv.is_empty() || argv[0] == "help" {
        actions::print_help();
        exit(0);
    }

    // ACTION[=arg]
    let (method, method_arg) = match argv[0].split_once('=') {
        Some((m, a)) => (m.to_string(), a.to_string()),
        None => (argv[0].clone(), String::new()),
    };
    // getStackInfo parity (createstack.tcl:774-782): the attribute comes from
    // argv[3] when a target was given (`getStackInfo STACK TARGET ATTRIBUTE`).
    let method_arg = if method == "getStackInfo" && method_arg.is_empty() {
        argv.get(3).cloned().unwrap_or_default()
    } else {
        method_arg
    };

    let product = argv.get(1).cloned().unwrap_or_default();
    let target = argv.get(2).cloned().unwrap_or_default();

    // commandSupportsExtraArgs parity: generateReleaseData / getStackMetadata
    // accept extra trailing arguments.
    let supports_extra_args = matches!(method.as_str(), "generateReleaseData" | "getStackMetadata");
    let extra_args: Vec<String> = if supports_extra_args {
        argv.iter().skip(3).cloned().collect()
    } else {
        Vec::new()
    };

    // quiet mode parity
    if method == "getStackVersion" || method == "baseTarballOutputDir" {
        message::enable_quiet_mode();
    }

    // buildType defaults (createstack.tcl:131-148)
    let mut build_type = "fromTarball".to_string();
    if method == "buildTarball" || method == "remoteBuildTarball" {
        build_type = "fromSource".to_string();
    }
    if argv.len() >= 4 {
        build_type = argv[3].clone();
    }
    if build_type == "fromSource" {
        // buildApplicationType parity is internal to the Tcl flow; the Rust
        // driver only distinguishes tarball-vs-source for wrapper builds.
    }

    // continueAt component (argv slot 5)
    let continue_at_component = if argv.len() == 5 && build_type == "continueAt" {
        argv[4].clone()
    } else {
        String::new()
    };

    // platform validation parity (createstack.tcl:891-897)
    if !matches!(
        method.as_str(),
        "getStacksForComponent"
            | "getMetadataStacksForComponent"
            | "getBitnamiStacks"
            | "listBitnamiStacksAndTarballs"
            | "getBitnamiInternalStacks"
            | "getSupportedPlatforms"
            | "getCompiledApps"
            | "getBitnamiComponentsLinux"
            | "checkBaseTarballs"
            | "generateBuildConfFile"
            | "getInfrastructureUpdates"
            | "updateInfrastructureMetadata"
            | "getStackInfo"
    ) && target.is_empty()
    {
        eprintln!("You must provide a platform");
        exit(1);
    }
    let valid_targets = ["linux-x64", "linux", "osx-x64", "osx-arm64", "-", "all"];
    if !matches!(
        method.as_str(),
        "getStacksForComponent"
            | "getMetadataStacksForComponent"
            | "getBitnamiStacks"
            | "listBitnamiStacksAndTarballs"
            | "getBitnamiInternalStacks"
            | "getSupportedPlatforms"
            | "getCompiledApps"
            | "getBitnamiComponentsLinux"
            | "checkBaseTarballs"
            | "generateBuildConfFile"
            | "getInfrastructureUpdates"
            | "updateInfrastructureMetadata"
    ) && !valid_targets.contains(&target.as_str())
    {
        eprintln!("Invalid platform id '{target}'");
        exit(1);
    }

    match actions::dispatch(
        &method,
        &method_arg,
        &product,
        &target,
        &build_type,
        &continue_at_component,
        &extra_args,
    ) {
        Ok(code) => exit(code),
        Err(e) => {
            // Parity with createstack.tcl:946-953 — dispatch errors go to
            // stderr via plain `puts stderr`, unaffected by quiet mode.
            match e {
                xampp_build_core::CoreError::Fatal(m) | xampp_build_core::CoreError::Error(m) => {
                    eprintln!("{m}");
                }
                xampp_build_core::CoreError::Io(io) => {
                    eprintln!("I/O error: {io}");
                }
            }
            exit(1);
        }
    }
}
