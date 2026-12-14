//! Notify on session completion, pending requests, and failures.

use std::cell::RefCell;
use std::collections::HashSet;

use mcode_api::generated::V2Event;
use mcode_plugin::abi::{self, Attention, Sound, SoundName, Toast, Variant, When};

pub const ID: &str = "mcode.notifications";

pub fn plugin() -> abi::Plugin {
    abi::Plugin { id: ID, setup }
}

const EVENTS: [&str; 9] = [
    "form.created",
    "form.replied",
    "form.cancelled",
    "permission.asked",
    "permission.replied",
    "session.execution.started",
    "session.execution.succeeded",
    "session.execution.interrupted",
    "session.execution.failed",
];

fn setup(setup: &mut abi::Setup) -> Result<(), String> {
    let tracker = RefCell::new(Tracker::default());
    setup.on_event(&EVENTS, move |host, event| {
        for action in tracker.borrow_mut().event(event, &Reads(host)) {
            match action {
                Action::Notify(attention) => host.attention(attention),
                Action::Toast { session, message } => {
                    host.toast(
                        Toast::new(Variant::Error, message)
                            .title("Session failed")
                            .session(session),
                    );
                }
            }
        }
    });
    Ok(())
}

trait Sessions {
    fn title(&self, id: &str) -> Option<String>;
    fn parent(&self, id: &str) -> Option<String>;
    fn running_child(&self, id: &str) -> bool;
}

struct Reads<'a>(&'a dyn abi::Read);

impl Sessions for Reads<'_> {
    fn title(&self, id: &str) -> Option<String> {
        self.0.session(id)?.info.title
    }

    fn parent(&self, id: &str) -> Option<String> {
        Some(self.0.session(id)?.info.parent_id?.0)
    }

    fn running_child(&self, id: &str) -> bool {
        // Only direct children: a grandchild reports to its own parent, so waiting on it could mean no sound at
        // all. Running shells don't count, or a session with a dev server running would never play one.
        self.0.family(id).members.iter().any(|member| {
            member.id != id
                && member.parent.as_deref() == Some(id)
                && member.status == abi::SessionStatus::Running
        })
    }
}

#[derive(Debug, PartialEq)]
enum Action {
    Notify(Attention),
    Toast { session: String, message: String },
}

#[derive(Default)]
struct Tracker {
    errored: HashSet<String>,
    terminal: HashSet<String>,
    forms: HashSet<String>,
    permissions: HashSet<String>,
}

impl Tracker {
    fn event(&mut self, event: &V2Event, sessions: &impl Sessions) -> Vec<Action> {
        let mut actions = Vec::new();
        match event {
            V2Event::FormCreated(event) => {
                let form = &event.data.form;
                if self.forms.insert(form.id.0.clone()) {
                    actions.push(request(
                        sessions,
                        Some(&form.session_id),
                        "Input needs response".to_owned(),
                        SoundName::Question,
                        Some(form.title.clone()),
                    ));
                }
            }
            V2Event::FormReplied(event) => {
                self.forms.remove(&event.data.id.0);
            }
            V2Event::FormCancelled(event) => {
                self.forms.remove(&event.data.id.0);
            }
            V2Event::PermissionAsked(event) => {
                if self.permissions.insert(event.data.id.0.clone()) {
                    actions.push(request(
                        sessions,
                        Some(&event.data.session_id.0),
                        "Permission needs input".to_owned(),
                        SoundName::Permission,
                        None,
                    ));
                }
            }
            V2Event::PermissionReplied(event) => {
                self.permissions.remove(&event.data.request_id.0);
            }
            V2Event::SessionExecutionStarted(event) => {
                let id = &event.data.session_id.0;
                self.errored.remove(id);
                self.terminal.remove(id);
            }
            V2Event::SessionExecutionSucceeded(event) => {
                // A running child wakes its parent again; wait before reporting completion.
                let id = &event.data.session_id.0;
                if sessions.parent(id).is_some() || !sessions.running_child(id) {
                    self.ended(id, sessions, &mut actions);
                }
            }
            V2Event::SessionExecutionInterrupted(event) => {
                self.ended(&event.data.session_id.0, sessions, &mut actions);
            }
            V2Event::SessionExecutionFailed(event) => {
                let id = &event.data.session_id.0;
                if self.terminal.contains(id) {
                    return actions;
                }
                if !self.errored.insert(id.clone()) {
                    self.ended(id, sessions, &mut actions);
                    return actions;
                }
                let error = &event.data.error;
                if error.r#type != "provider.free-limit" && error.r#type != "provider.go-limit" {
                    actions.push(request(
                        sessions,
                        Some(id),
                        error.message.clone(),
                        SoundName::Error,
                        None,
                    ));
                    actions.push(Action::Toast {
                        session: id.clone(),
                        message: error.message.clone(),
                    });
                }
                self.ended(id, sessions, &mut actions);
            }
            _ => {}
        }
        actions
    }

    fn ended(&mut self, id: &str, sessions: &impl Sessions, actions: &mut Vec<Action>) {
        if !self.terminal.insert(id.to_owned()) {
            return;
        }
        if self.errored.remove(id) {
            return;
        }
        let sound = if sessions.parent(id).is_some() {
            SoundName::SubagentDone
        } else {
            SoundName::Done
        };
        actions.push(request(
            sessions,
            Some(id),
            "Session done".to_owned(),
            sound,
            None,
        ));
    }
}

/// `notify`: a subagent's request plays its sound only; others notify while the terminal is blurred.
fn request(
    sessions: &impl Sessions,
    session: Option<&str>,
    message: String,
    sound: SoundName,
    title: Option<String>,
) -> Action {
    let subagent = session.and_then(|id| sessions.parent(id)).is_some();
    Action::Notify(Attention {
        title: title.or_else(|| session.and_then(|id| sessions.title(id))),
        message,
        notify: (!subagent).then_some(When::Blurred),
        sound: Some(Sound {
            name: sound,
            when: When::Always,
            volume: None,
        }),
    })
}
