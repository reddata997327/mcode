//! Serializes local operations and turns. Follow-up prompts can reach the server while a turn is running.

use std::collections::VecDeque;

use super::parts::{Delivery, RunPrompt, is_compact, is_exit, is_new};

/// What a submit asks the shell to do.
#[derive(Debug, PartialEq)]
pub enum Submitted {
    Ignored,
    Exit,
    /// Admit to the inbox once the admissions before it are done; call [`Queue::next_admission`].
    Admit,
    /// Queued here; call [`Queue::pump`]. `first` clears the first-prompt hint.
    Queued {
        first: bool,
    },
}

/// The next piece of work [`Queue::pump`] hands out.
#[derive(Debug, PartialEq)]
pub enum Work {
    New,
    Compact,
    /// A turn; an ordinary prompt has its message ID.
    Run(RunPrompt),
}

#[derive(Debug, Default)]
pub struct Queue {
    queue: VecDeque<RunPrompt>,
    /// The turn that runs, or `Some(None)` while a local operation does.
    active: Option<Option<RunPrompt>>,
    /// Admissions made while the active turn ran (`admissionVersion`).
    admissions: u32,
    /// Prompts submitted while the active turn ran, admitted one at a time in order, after the turn's own prompt
    /// (the `admissions` chain).
    follow_ups: VecDeque<(RunPrompt, Delivery)>,
    /// The active turn's own prompt is still being admitted (`state.admission`).
    first_pending: bool,
    /// A follow-up's admission is in flight.
    admitting: bool,
    closed: bool,
}

impl Queue {
    pub fn close(&mut self) {
        self.closed = true;
        self.queue.clear();
        self.follow_ups.clear();
    }

    pub fn busy(&self) -> bool {
        self.active.is_some()
    }

    pub fn submit(&mut self, prompt: RunPrompt) -> Submitted {
        if self.closed || (prompt.text.trim().is_empty() && (prompt.shell || !prompt.has_file())) {
            return Submitted::Ignored;
        }
        if !prompt.shell && is_exit(&prompt.text) {
            return Submitted::Exit;
        }
        let local = |prompt: &RunPrompt| {
            !prompt.shell && (is_new(&prompt.text) || is_compact(&prompt.text))
        };
        let ordinary_active = matches!(&self.active, Some(Some(active)) if !active.shell);
        if ordinary_active
            && !prompt.shell
            && prompt
                .command
                .as_ref()
                .and_then(|command| command.source.as_deref())
                != Some("skill")
            && !local(&prompt)
            && !self.queue.iter().any(local)
        {
            self.admissions += 1;
            let delivery = prompt.delivery.unwrap_or(Delivery::Queue);
            let sent = RunPrompt {
                message_id: Some(mcode_api::id::message()),
                ..prompt
            };
            self.follow_ups.push_back((sent, delivery));
            return Submitted::Admit;
        }
        let first = !local(&prompt);
        self.queue.push_back(prompt);
        Submitted::Queued { first }
    }

    /// The next work when nothing runs.
    pub fn pump(&mut self) -> Option<Work> {
        if self.closed || self.active.is_some() {
            return None;
        }
        let prompt = self.queue.pop_front()?;
        if !prompt.shell && is_new(&prompt.text) {
            self.active = Some(None);
            return Some(Work::New);
        }
        if !prompt.shell && is_compact(&prompt.text) {
            self.active = Some(None);
            return Some(Work::Compact);
        }
        let sent = if prompt.shell {
            prompt
        } else {
            RunPrompt {
                message_id: prompt
                    .message_id
                    .clone()
                    .or_else(|| Some(mcode_api::id::message())),
                ..prompt
            }
        };
        self.admissions = 0;
        self.first_pending = !sent.shell;
        self.active = Some(Some(sent.clone()));
        Some(Work::Run(sent))
    }

    /// The active turn's own prompt was admitted, or failed: the follow-ups may go.
    pub fn first_admitted(&mut self) {
        self.first_pending = false;
    }

    /// The next follow-up to admit, once the turn's prompt and the follow-up before it are done.
    pub fn next_admission(&mut self) -> Option<(RunPrompt, Delivery)> {
        if self.closed || self.first_pending || self.admitting {
            return None;
        }
        let next = self.follow_ups.pop_front()?;
        self.admitting = true;
        Some(next)
    }

    /// A follow-up's admission ended, admitted or not; the next one may go.
    pub fn admission_done(&mut self) {
        self.admitting = false;
    }

    /// Whether every follow-up was admitted (`await admissions`).
    pub fn admissions_idle(&self) -> bool {
        !self.admitting && self.follow_ups.is_empty()
    }

    /// Whether prompts were admitted while the active turn ran, so it settles once more before it ends.
    pub fn take_admissions(&mut self) -> bool {
        std::mem::take(&mut self.admissions) > 0
    }

    /// The active work finished. Returns whether more waits.
    pub fn done(&mut self) -> bool {
        self.active = None;
        !self.queue.is_empty() && !self.closed
    }
}
