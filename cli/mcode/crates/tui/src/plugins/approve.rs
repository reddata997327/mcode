//! Ask before running a project plugin. Approval belongs to the displayed artifact, not its path alone.

use mcode_plugin::loader::approval::{Artifact, Decision};
use mcode_ui::confirm::{ConfirmProps, confirm};

use crate::prelude::*;

/// Ask about the held build of `target`; record the answer only while it still identifies the same build.
pub(super) fn ask(tui: &Tui, target: &str, back: impl Fn() + 'static) {
    let Some((held, unsaved)) = super::host::held(tui, target) else {
        return;
    };
    let artifact = match held {
        Ok(artifact) => artifact,
        Err(error) => {
            return tui
                .toasts
                .error(format!("This plugin cannot be approved: {error}"));
        }
    };
    let decide = |decision: Decision| -> Rc<dyn Fn()> {
        let (weak, target, artifact) = (tui.weak(), target.to_owned(), artifact.clone());
        Rc::new(move || {
            let Some(tui) = weak.upgrade() else { return };
            let (target, artifact) = (target.clone(), artifact.clone());
            // Wait for the off-thread approval check before reopening the list.
            tui.app.defer(bind!(tui, |tui, _| {
                super::host::decide(&tui, &target, &artifact, decision, |tui, recorded| match recorded {
                    Ok(true) => {}
                    Ok(false) => tui.toasts.show(ToastOptions::new(
                        Variant::Warning,
                        "The plugin changed while you were asked, so nothing was saved. Review the new build.",
                    )),
                    Err(error) => tui.toasts.error(format!("The decision was not saved: {error}")),
                });
            }));
        })
    };
    let props = ConfirmProps {
        title: "Run project plugin?".to_owned(),
        message: question(target, &artifact, unsaved.as_deref()),
        on_confirm: Some(decide(Decision::Approved)),
        on_cancel: Some(decide(Decision::Declined)),
        confirm_label: Some("approve".to_owned()),
        cancel_label: Some("decline".to_owned()),
        dismiss: true,
        cancel_first: true,
    };
    let back: Rc<dyn Fn()> = Rc::new(back);
    let closed: Box<dyn FnOnce()> = Box::new(bind!(tui, |tui| {
        let back = back.clone();
        tui.app.defer(move |_| back());
    }));
    let options = DialogOptions::new(DialogSize::Medium).key(super::host::APPROVAL);
    tui.dialogs
        .replace(move |cx| confirm(cx, props.clone()), Some(closed), options);
}

/// Describe the plugin directory's real path, the hash of its files, and whether the decision can be saved.
fn question(target: &str, artifact: &Artifact, unsaved: Option<&str>) -> String {
    let saved = unsaved
        .map(|reason| format!("\nYour answer lasts until mcode exits: {reason}."))
        .unwrap_or_default();
    // The real path as a user would type it: Windows' canonical form starts `\\?\` (`\\?\C:\`, `\\?\UNC\`).
    let path = mcode_util::path::strip_verbatim(&artifact.path.to_string_lossy()).into_owned();
    #[cfg(script)]
    if mcode_plugin::script::approves(artifact) {
        return format!(
            "This project wants to run a script plugin inside mcode:\n\n{target}\nPlugin directory: {path}\
             \nSHA-256 of its files: {}…\n\nIt has no direct access to your files, but it acts through mcode with \
             your permissions. Approve it only if you trust this project.{saved}",
            mcode_plugin::script::tree_of(artifact).short(),
        );
    }
    format!(
        "This project wants to run TypeScript code in mcode's JS host:\n\n{target}\nModule directory: {path}\
         \nSHA-256 of its files: {}…\n\nIt runs with your permissions. Approve it only if you trust this project.{saved}",
        artifact.short(),
    )
}
