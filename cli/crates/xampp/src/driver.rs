//! Driver — executes a build plan with real processes, replacing the Tcl
//! `logexec` / `extract` / `patch` / `build` / `install` chain.
//!
//! Every command is echoed before execution (like `logexec`), failures print
//! the original-style error message and exit non-zero. Shell command lines
//! run through `sh -c` so recipes can express pipes and env prefixes, exactly
//! like the Tcl `eval logexec ...` did.

use crate::env::BuildEnvironment;
use crate::planner::BuildPlan;
use crate::{message, CoreResult};
use std::path::Path;
use std::process::Command;

/// `logexec` parity: print the command, run it, fail loudly.
///
/// Agent mode (`BITNAMI_STDERR_MESSAGES=1`, set by xampp-agent): the command's
/// stdout is piped line-by-line into the message stream (stderr) so the
/// process stdout stays a clean JSON channel; the Tcl/CLI behavior (children
/// inherit stdout) is unchanged otherwise.
pub fn logexec(command: &str, workdir: &Path, env: &[(String, String)]) -> CoreResult<()> {
    let mut display_dir = workdir.display().to_string();
    if display_dir.is_empty() {
        display_dir = ".".into();
    }
    message::info2(format!("Executing (in {display_dir}): {command}"));
    let mut cmd = Command::new("sh");
    cmd.arg("-c").arg(command).current_dir(workdir);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let status = if std::env::var_os("BITNAMI_STDERR_MESSAGES").is_some() {
        use std::io::BufRead;
        cmd.stdout(std::process::Stdio::piped());
        let mut child = cmd.spawn()?;
        let waiter = if let Some(out) = child.stdout.take() {
            let reader = std::thread::spawn(move || {
                let buf = std::io::BufReader::new(out);
                for line in buf.lines().map_while(Result::ok) {
                    message::info2(line);
                }
            });
            Some(reader)
        } else {
            None
        };
        let st = child.wait()?;
        if let Some(handle) = waiter {
            let _ = handle.join();
        }
        st
    } else {
        cmd.status()?
    };
    if !status.success() {
        return crate::fatal(format!(
            "Command failed (exit {}): {command}",
            status.code().unwrap_or(-1)
        ));
    }
    Ok(())
}

/// Extract a tarball into the src directory (parity with the generic
/// `extract` method: `tar xf <tarball> -C <srcdir>`).
pub fn extract_tarball(be: &BuildEnvironment, tarball: &Path) -> CoreResult<()> {
    std::fs::create_dir_all(&be.src)?;
    let tarball = tarball.display().to_string();
    let src = be.src.display().to_string();
    // The Tcl system tries tar/gzip/bunzip2/unzip depending on the extension;
    // GNU tar auto-detects compression, zip needs unzip.
    let command = if tarball.ends_with(".zip") {
        format!("unzip -o {tarball} -d {src}")
    } else {
        format!("tar xf {tarball} -C {src}")
    };
    logexec(&command, &be.src, &[])
}

/// Run the full plan: extract + build + install per component.
pub fn run_plan(be: &BuildEnvironment, plan: &BuildPlan) -> CoreResult<()> {
    be.setup_directories()?;
    let env_vars: Vec<(String, String)> = be.set_compilation_variables().into_iter().collect();
    for step in &plan.steps {
        let c = &step.component;
        message::info(format!(
            "Building {} {} ({})",
            c.name, c.version, c.class_name
        ));
        if step.tarball.as_os_str().is_empty() {
            if c.no_tarball {
                // parity: needsToBeBuilt == 0 / findTarball {} components
                // (skeleton, manager, nativeadapter...) are skipped entirely
                message::info2(format!("{} ships no tarball, skipping", c.class_name));
                continue;
            } else {
                message::info2(format!(
                    "No tarball found for {} {} — running recipe anyway (source may already be in the src dir)",
                    c.name, c.version
                ));
            }
        } else {
            if !step.srcdir.exists() {
                extract_tarball(be, &step.tarball)?;
            } else {
                message::info2(format!(
                    "Reusing extracted sources at {}",
                    step.srcdir.display()
                ));
            }
        }
        for rs in &step.recipe.steps {
            let workdir = if rs.workdir == "source" {
                // icu4c builds inside <srcdir>/source
                step.srcdir.join("source")
            } else {
                step.srcdir.clone()
            };
            let dir = if workdir.exists() {
                workdir
            } else {
                be.src.clone()
            };
            logexec(&rs.command, &dir, &env_vars)?;
        }
        // touch .buildcomplete (parity with the incremental-build marker)
        let marker = step.srcdir.join(".buildcomplete");
        if step.srcdir.exists() {
            let _ = std::fs::write(&marker, "");
        }
    }
    Ok(())
}

/// `compressTarball` parity (xamppunixinstallerXStack variant): tar the
/// parent of the output dir and gzip it into the (baseTarballOutputDir or)
/// output dir.
pub fn compress_tarball(be: &BuildEnvironment, base_tarball: &str) -> CoreResult<String> {
    let timestamp = crate::dates::today_yyyymmdd();
    let new_name = crate::naming::compress_tarball_name(base_tarball, &timestamp);
    let tmp = be.tmp_dir.join(format!("{new_name}.tar"));
    let output_parent = be.output.parent().unwrap_or_else(|| Path::new("/bitnami"));
    let out_dir_name = be
        .output
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let gzip_target = format!("{}.gz", tmp.display());
    let dest = if !be.base_tarball_output_dir_override.is_empty() {
        std::path::PathBuf::from(&be.base_tarball_output_dir_override)
    } else {
        be.output.clone()
    };
    std::fs::create_dir_all(&dest)?;
    logexec(
        &format!("tar cf {} {}", tmp.display(), out_dir_name),
        output_parent,
        &[],
    )?;
    logexec(&format!("gzip -f {}", tmp.display()), output_parent, &[])?;
    std::fs::rename(&gzip_target, dest.join(format!("{new_name}.tar.gz")))?;
    message::info(format!(
        "Tarball location: {}",
        dest.join(format!("{new_name}.tar.gz")).display()
    ));
    Ok(dest
        .join(format!("{new_name}.tar.gz"))
        .display()
        .to_string())
}
