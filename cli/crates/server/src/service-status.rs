//! Rust counterpart of the TypeScript module `mcode/packages/server/src/service-status.ts`.
//! Ref-held lifecycle state machine: starting -> ready | failed, -> stopping.

#![allow(dead_code)]

use std::sync::Mutex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Starting,
    Ready,
    Stopping,
    Failed,
}

pub struct Status {
    state: Mutex<State>,
}

impl Status {
    /// `make({initial?})` — initial default `starting`.
    pub fn make() -> Status {
        Status {
            state: Mutex::new(State::Starting),
        }
    }

    pub fn make_with(initial: State) -> Status {
        Status {
            state: Mutex::new(initial),
        }
    }

    /// `ready()`: starting -> ready only.
    pub fn ready(&self) {
        let mut s = self.state.lock().unwrap();
        if *s == State::Starting {
            *s = State::Ready;
        }
    }

    /// `fail()`: starting -> failed only.
    pub fn fail(&self) {
        let mut s = self.state.lock().unwrap();
        if *s == State::Starting {
            *s = State::Failed;
        }
    }

    /// `beginStopping()`: always -> stopping (unless already stopping).
    pub fn begin_stopping(&self) {
        let mut s = self.state.lock().unwrap();
        if *s != State::Stopping {
            *s = State::Stopping;
        }
    }

    /// `current()`.
    pub fn current(&self) -> State {
        self.state.lock().unwrap().clone()
    }

    pub fn type_name(&self) -> &'static str {
        match self.current() {
            State::Starting => "starting",
            State::Ready => "ready",
            State::Stopping => "stopping",
            State::Failed => "failed",
        }
    }
}
