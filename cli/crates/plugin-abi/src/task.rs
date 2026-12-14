//! Tasks: a handler that waits for a dialog's answer or a reply in a straight line, as TS awaits them.
//!
//! [`crate::Setup::tasks`] gives the plugin a [`Tasks`] handle, and a handler starts a task with it:
//!
//! ```
//! # use mcode_plugin_abi::*;
//! # use mcode_plugin_abi::task::Cx;
//! fn setup(setup: &mut Setup) -> Result<(), String> {
//!     let tasks = setup.tasks();
//!     setup.command(Command::new("x.clear").palette(), move |host, _| tasks.spawn(host, clear));
//!     Ok(())
//! }
//!
//! async fn clear(cx: Cx) {
//!     if cx.confirm(Confirm::ask("Clear?", "Clear the list?")).await != Some(true) {
//!         return;
//!     }
//!     match cx.fetch(Fetch::new("DELETE", "/api/x")).await {
//!         Ok(_) => cx.with(|host| host.toast(Toast::new(Variant::Success, "Cleared"))),
//!         Err(error) => cx.alert(Alert::new("Clear failed", error)).await,
//!     }
//! }
//! ```
//!
//! A task is a plain [`Future`], polled on the UI thread through real wakers, so other crates' combinators work on
//! it; [`join_all`] waits for several. It runs only inside a call the host makes to the plugin: the call that spawned
//! it, the reply it waits for, the dialog's answer, or the wake of a [`Cx::blocking`] thread. That call's budget,
//! containment and blame apply to what the task does in it, as they do to any handler, and the effects the task asks
//! for between two waits are that call's. A task that waits costs no time.
//!
//! [`Cx`] is the task's handle, `Clone + 'static`, so it moves into the task. Its waits are its own methods; the reads
//! and verbs are the [`Host`] of the call that polls the task, which [`Cx::with`] lends to a closure. Used outside its
//! task's poll (kept in the plugin's state and called from a plain handler, or from a render), or after the plugin was
//! disposed, every method panics, which fails the call.
//!
//! - The waits are eager, as a TS promise is: [`Cx::fetch`] sends at once, and [`Cx::select`] shows its dialog at once.
//! - A dialog closes with no answer as `None`: escape, the backdrop, another dialog that replaced it, the plugin's own
//!   included, or the host's refusal to open it. A [`Confirm`] answers `Some(false)` on escape, as the host's confirm
//!   runs its action with `false`. An answer reaches only the dialog it answers: each dialog's answer comes through the
//!   hidden command it holds alone, `<id>.task.answer.<n>`, until its answer or its close runs.
//! - A task keeps the owner of the call that started it ([`Host::owner`]): what it asks for, before a wait and after
//!   it, is that owner's ([`Host::try_fetch`]), whichever call goes on with it ([`Host::set_owner`]). A task a mount's
//!   handler started is that mount's: its requests and timers end when the mount closes ([`CANCELLED`]), and so does
//!   an [`Tasks::every`] it is. A task [`Cx::spawn`] starts has its starter's owner.
//! - [`Cx::sleep`] waits on the host's clock and [`Tasks::every`] ticks on it, with no thread of the plugin's; a timer
//!   is a request as a fetch is, so the rules below hold for it too.
//! - A request a mount owns is cancelled when that mount closes before its reply: its wait goes on once, with the
//!   error [`CANCELLED`], and no reply comes after, also when the mount opens again.
//! - The plugin's disposal (it is disabled, fails, is replaced by a new build, or the client exits) drops every task:
//!   their destructors run, and none is polled again. A plugin has at most [`MAX_TASKS`] tasks at once; one more
//!   fails the call that spawns it.
//! - Two tasks interleave at their waits, as two TS `async` calls do.
//!
//! A plugin that never calls [`crate::Setup::tasks`] registers none of this and pays nothing.

// A task borrows the host of the call that polls it through a pointer: each `unsafe` below says why it is sound.
#![allow(unsafe_code)]

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::future::Future;
use std::ops::ControlFlow;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, Wake};
use std::thread::ThreadId;
use std::time::Duration;

use serde_json::Value;

use crate::{
    Action, Alert, Command, Confirm, Dialog, Fetch, Foreground, Host, Prompt, RequestId, Select,
    SelectOption, Setup, Spawner,
};

/// The most tasks a plugin has at once.
pub const MAX_TASKS: usize = 256;

/// The error of a [`Cx::fetch`] or [`Cx::foreground`] whose mount closed before its reply came: the host cancelled the
/// request ([`crate::Setup::on_cancelled`]).
pub const CANCELLED: &str = "cancelled";

/// Starts the plugin's tasks; from [`crate::Setup::tasks`].
#[derive(Clone)]
pub struct Tasks {
    shared: Weak<Shared>,
}

impl Tasks {
    /// Starts `task` with its [`Cx`], and polls it in this call until it first waits; `task` itself runs with `host`
    /// lent to the `Cx`. Called from a task, it starts once the running task waits.
    pub fn spawn<F: Future<Output = ()> + 'static>(
        &self,
        host: &dyn Host,
        task: impl FnOnce(Cx) -> F,
    ) {
        let Some(shared) = self.shared.upgrade() else {
            return;
        };
        let cx = Cx {
            shared: self.shared.clone(),
        };
        let owner = host.owner();
        shared.enter(host, |shared| shared.spawn(Box::pin(task(cx)), owner));
    }

    /// Starts a task that runs `tick` every `period` ([`Cx::sleep`] between two), until `tick` breaks or a sleep
    /// fails: its mount closed ([`CANCELLED`]), or the host took no more timers. A tick that runs long delays the next:
    /// a late period is one tick, not one for each it missed. Started from a mount's call, it is that mount's task, so
    /// its sleeps and what its ticks ask for are the mount's, and the loop ends when the mount closes.
    pub fn every<F: Future<Output = ControlFlow<()>> + 'static>(
        &self,
        host: &dyn Host,
        period: Duration,
        tick: impl Fn(Cx) -> F + 'static,
    ) {
        self.spawn(host, move |cx| async move {
            while cx.sleep(period).await.is_ok() {
                if tick(cx.clone()).await.is_break() {
                    return;
                }
            }
        });
    }
}

/// How many answer commands the dialogs take turns on. A dialog takes a command no dialog holds, and holds it until
/// its answer or its close runs. The host runs a dialog's answer before its close, so no answer can still come for a
/// command once it is free: an answer reaches the one dialog that holds its command. A dialog that finds every command
/// held, as more dialogs wait unclosed than that, answers `None` at once.
pub const ANSWERS: usize = 64;

/// The most [`Cx::blocking`] threads a plugin runs at once.
pub const MAX_THREADS: usize = 4;

/// The host of a task: each method runs on the [`Host`] of the call that polls the task. See the [module](self).
#[derive(Clone)]
pub struct Cx {
    shared: Weak<Shared>,
}

impl Cx {
    /// Shows `select` and waits for the value of the option picked, or `None` when it closed without one. Its
    /// `action` is the task's, and it has no `key`: a keyed select stays open after a pick.
    pub fn select(&self, select: Select) -> Wait<Option<String>> {
        self.ask(|action| {
            Dialog::Select(Select {
                action,
                key: None,
                ..select
            })
        })
    }

    /// Shows `prompt` and waits for its text, or `None` when it closed without one. Its `action` is the task's.
    pub fn prompt(&self, prompt: Prompt) -> Wait<Option<String>> {
        self.ask(|action| Dialog::Prompt(Prompt { action, ..prompt }))
    }

    /// Shows `confirm` and waits for its answer: `true` for its confirm button, `false` for its cancel button or
    /// escape, and `None` when another dialog replaced it. Its `action` is the task's.
    pub fn confirm(&self, confirm: Confirm) -> impl Future<Output = Option<bool>> + 'static {
        let answer = self.ask(|action| Dialog::Confirm(Confirm { action, ..confirm }));
        async move { answer.await.map(|value| value == "true") }
    }

    /// Shows `alert` and waits until it closes, however it closes. Its `action` does not run.
    pub fn alert(&self, alert: Alert) -> impl Future<Output = ()> + 'static {
        let closed = self.ask(|_| {
            Dialog::Alert(Alert {
                action: None,
                ..alert
            })
        });
        async move {
            closed.await;
        }
    }

    /// Sends `fetch` and waits for its reply ([`Host::try_fetch`]): its body, or the error. A fetch the host did not
    /// take is that error at once; one its mount's close cancelled is [`CANCELLED`].
    pub fn fetch(&self, fetch: Fetch) -> Wait<Result<Value, String>> {
        self.request(|host| host.try_fetch(fetch))
    }

    /// Waits `delay` on the host's clock ([`Host::try_timer`]), at least [`crate::MIN_TIMER`]: `Ok` once it passed, or
    /// why the host took no timer ([`crate::MAX_TIMERS`] wait) or cancelled it ([`CANCELLED`]).
    /// A sleep dropped before its time (the loser of a race with a fetch) lets its timer go ([`Host::cancel_timer`]),
    /// so it holds no place among [`crate::MAX_TIMERS`] and wakes nothing.
    pub fn sleep(&self, delay: Duration) -> Sleep {
        let (wait, id) = self.asked(|host| host.try_timer(delay));
        Sleep {
            wait,
            id,
            shared: self.shared.clone(),
        }
    }

    /// Gives the terminal to `program` and waits until it exits ([`Host::try_foreground`]): `{ "code": … }`, or the
    /// error.
    pub fn foreground(&self, program: Foreground) -> Wait<Result<Value, String>> {
        self.request(|host| host.try_foreground(program))
    }

    /// Runs `run` on a thread of the plugin's ([`Spawner`]) and waits for its value, as decoding a large reply off the
    /// UI thread does. At most [`MAX_THREADS`] run at once a plugin; a later `run` waits for one of them to be free,
    /// and one that has not started when the plugin is disposed never runs. A panic on it fails the plugin. On a host
    /// that offers no [`crate::Waker`], or when no thread starts and none runs, `run` runs here, at once.
    pub fn blocking<T: Send + 'static>(
        &self,
        run: impl FnOnce() -> T + Send + 'static,
    ) -> impl Future<Output = T> + 'static {
        let shared = self.shared();
        let slot = Arc::new(Mutex::new(Done {
            value: None,
            waker: None,
        }));
        if shared.queue.host.is_none() {
            lock(&slot).value = Some(run());
        } else {
            let done = slot.clone();
            shared.pool.run(
                &shared.spawner,
                Box::new(move || {
                    let value = run();
                    let waker = lock(&done).fill(value);
                    waker.into_iter().for_each(std::task::Waker::wake);
                }),
            );
        }
        std::future::poll_fn(move |cx| lock(&slot).poll(cx))
    }

    /// Starts another task, which runs once this one waits.
    pub fn spawn<F: Future<Output = ()> + 'static>(&self, task: impl FnOnce(Cx) -> F) {
        let owner = self.with(|host| host.owner());
        let future = task(self.clone());
        self.shared().spawn(Box::pin(future), owner);
    }

    fn ask(&self, dialog: impl FnOnce(Action) -> Dialog) -> Wait<Option<String>> {
        let shared = self.shared();
        let slot = Slot::new();
        let generation = shared.generation.get() + 1;
        let free = shared.answers.borrow().iter().position(Option::is_none);
        let Some(free) = free else {
            slot.fill(None);
            return Wait { slot };
        };
        let answer = Action::command(format!("{}.{free}", shared.answer));
        let dismissed = Action::command(&shared.closed).input(generation.to_string());
        self.with(|host| {
            host.dialog(Dialog::Dismissable {
                dialog: Box::new(dialog(answer)),
                dismissed,
            })
        });
        shared.generation.set(generation);
        shared.answers.borrow_mut()[free] = Some((generation, Rc::downgrade(&slot)));
        Wait { slot }
    }

    fn request(
        &self,
        send: impl FnOnce(&dyn Host) -> Result<RequestId, String>,
    ) -> Wait<Result<Value, String>> {
        self.asked(send).0
    }

    /// [`Cx::request`], and the ID the host gave it, if it took it.
    fn asked(
        &self,
        send: impl FnOnce(&dyn Host) -> Result<RequestId, String>,
    ) -> (Wait<Result<Value, String>>, Option<RequestId>) {
        let slot = Slot::new();
        let asked = self.with(send);
        match &asked {
            Ok(id) => {
                // The table holds what a wait still waits for: a wait dropped before its reply leaves no entry.
                let shared = self.shared();
                let mut replies = shared.replies.borrow_mut();
                replies.retain(|_, waiting| waiting.strong_count() > 0);
                replies.insert(*id, Rc::downgrade(&slot));
            }
            Err(error) => slot.fill(Err(error.clone())),
        }
        (Wait { slot }, asked.ok())
    }

    fn shared(&self) -> Rc<Shared> {
        self.shared
            .upgrade()
            .expect("a task's Cx was used after its plugin was disposed")
    }

    /// Runs `f` with the [`Host`] of the call that polls the task: its reads and its verbs.
    ///
    /// The host is lent to `f` alone. `f` is a plain closure, so it cannot `.await`, and the host's lifetime is `f`'s
    /// own, so neither the host nor a borrow of it can be returned, kept in the task, or held across a wait, after which
    /// another call's host is the task's. A `Cx` kept in the plugin's state and used outside a poll, or after the
    /// plugin was disposed, panics here instead.
    ///
    /// ```compile_fail,E0521
    /// # use mcode_plugin_abi::{Host, task::Cx};
    /// async fn kept(cx: Cx) {
    ///     let mut kept: Option<&dyn Host> = None;
    ///     cx.with(|host| kept = Some(host));
    /// }
    /// ```
    pub fn with<R>(&self, f: impl FnOnce(&dyn Host) -> R) -> R {
        let shared = self.shared();
        let host = shared.host.get().expect(
            "a task's Cx was used outside its task: it reaches the host only while the task is polled, not from a \
             plain handler or a render",
        );
        // SAFETY: `enter` sets the pointer to the host of the call it runs in, and clears it as it returns or unwinds,
        // before that call's host can go; the reference does not leave `f`.
        f(unsafe { &*host })
    }
}

/// Waits for several futures and gives their outputs in their order, once all are done.
pub fn join_all<F: Future>(futures: impl IntoIterator<Item = F>) -> JoinAll<F> {
    let futures: Vec<_> = futures
        .into_iter()
        .map(|future| Some(Box::pin(future)))
        .collect();
    let outputs = futures.iter().map(|_| None).collect();
    JoinAll { futures, outputs }
}

/// The future of [`join_all`].
pub struct JoinAll<F: Future> {
    futures: Vec<Option<Pin<Box<F>>>>,
    outputs: Vec<Option<F::Output>>,
}

// The futures are boxed and the outputs are never pinned.
impl<F: Future> Unpin for JoinAll<F> {}

impl<F: Future> Future for JoinAll<F> {
    type Output = Vec<F::Output>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        for (future, output) in this.futures.iter_mut().zip(&mut this.outputs) {
            if let Some(running) = future
                && let Poll::Ready(value) = running.as_mut().poll(cx)
            {
                *output = Some(value);
                *future = None;
            }
        }
        if this.futures.iter().any(Option::is_some) {
            return Poll::Pending;
        }
        Poll::Ready(
            this.outputs
                .iter_mut()
                .map(|output| output.take().expect("a joined output"))
                .collect(),
        )
    }
}

/// A wait of [`Cx`]: a dialog's answer or a request's reply.
pub struct Wait<T> {
    slot: Rc<Slot<T>>,
}

impl<T> Future for Wait<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        self.slot.0.borrow_mut().poll(cx)
    }
}

/// The future of [`Cx::sleep`].
pub struct Sleep {
    wait: Wait<Result<Value, String>>,
    /// The timer, until its reply came.
    id: Option<RequestId>,
    shared: Weak<Shared>,
}

impl Future for Sleep {
    type Output = Result<(), String>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let slept = Pin::new(&mut self.wait).poll(cx);
        if slept.is_ready() {
            self.id = None;
        }
        slept.map(|slept| slept.map(drop))
    }
}

impl Drop for Sleep {
    /// A sleep dropped before its reply lets its timer go, through the host of the call that polls (the drop of a task
    /// at the plugin's disposal has none, and needs none: the disposal ends every timer).
    fn drop(&mut self) {
        let Some(id) = self.id else { return };
        let Some(shared) = self.shared.upgrade() else {
            return;
        };
        if let Some(host) = shared.host.get() {
            // SAFETY: as in `Cx::with`: the pointer is set only while the call that lent it polls.
            unsafe { &*host }.cancel_timer(id);
        }
    }
}

/// Where an answer waits for its task, on the UI thread.
struct Slot<T>(RefCell<Done<T>>);

struct Done<T> {
    value: Option<T>,
    waker: Option<std::task::Waker>,
}

impl<T> Slot<T> {
    fn new() -> Rc<Self> {
        Rc::new(Self(RefCell::new(Done {
            value: None,
            waker: None,
        })))
    }

    fn fill(&self, value: T) {
        let waker = self.0.borrow_mut().fill(value);
        waker.into_iter().for_each(std::task::Waker::wake);
    }
}

impl<T> Done<T> {
    // Wake only after releasing the guard; the waker may poll this slot.
    fn fill(&mut self, value: T) -> Option<std::task::Waker> {
        self.value = Some(value);
        self.waker.take()
    }

    fn poll(&mut self, cx: &mut Context<'_>) -> Poll<T> {
        match self.value.take() {
            Some(value) => Poll::Ready(value),
            None => {
                self.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Select {
    /// A select of `options` titled `title`, for [`Cx::select`], which gives it its action.
    pub fn ask(title: impl Into<String>, options: Vec<SelectOption>) -> Self {
        Self::new(title, options, Action::command(""))
    }
}

impl Prompt {
    /// A text field under `title`, for [`Cx::prompt`], which gives it its action.
    pub fn ask(title: impl Into<String>) -> Self {
        Self::new(title, Action::command(""))
    }
}

impl Confirm {
    /// A question, for [`Cx::confirm`], which gives it its action.
    pub fn ask(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(title, message, Action::command(""))
    }
}

/// The plugin's tasks and what they wait for, which the handlers [`register`] holds.
pub(crate) struct Shared {
    /// The hidden commands a task's dialog runs: with its answer, the one of [`ANSWERS`] it holds (`<answer>.<n>`), and
    /// as it closes, with its generation.
    answer: String,
    closed: String,
    tasks: RefCell<BTreeMap<u64, Task>>,
    next: Cell<u64>,
    /// The tasks spawned and not done, the one being polled included.
    live: Cell<usize>,
    queue: Arc<Queue>,
    /// The host of the call that polls, while it does.
    host: Cell<Option<*const (dyn Host + 'static)>>,
    /// A command stays reserved until its answer or close, even if the task drops its wait first.
    answers: RefCell<Vec<Option<DialogWait>>>,
    generation: Cell<u64>,
    replies: RefCell<HashMap<RequestId, Weak<Slot<Reply>>>>,
    spawner: Spawner,
    pool: Arc<Pool>,
    disposed: Cell<bool>,
}

/// A job of [`Cx::blocking`].
type Job = Box<dyn FnOnce() + Send>;

/// The plugin's [`Cx::blocking`] threads: at most [`MAX_THREADS`], each running the jobs that wait, in order, until
/// none waits.
#[derive(Default)]
struct Pool {
    state: Mutex<Jobs>,
    /// The plugin's tasks were dropped: the jobs that wait never run.
    closed: AtomicBool,
}

#[derive(Default)]
struct Jobs {
    waiting: VecDeque<Job>,
    threads: usize,
}

impl Pool {
    /// Runs `job` on a thread of the pool: a new one while fewer than [`MAX_THREADS`] run, else the next one free.
    /// When no thread starts and none runs, the jobs that wait run here.
    fn run(self: &Arc<Self>, spawner: &Spawner, job: Job) {
        let start = {
            let mut jobs = lock(&self.state);
            jobs.waiting.push_back(job);
            let start = jobs.threads < MAX_THREADS;
            jobs.threads += usize::from(start);
            start
        };
        let pool = self.clone();
        if !start || spawner.spawn("blocking", move |_| pool.work()).is_ok() {
            return;
        }
        let stranded = {
            let mut jobs = lock(&self.state);
            jobs.threads -= 1;
            if jobs.threads == 0 {
                std::mem::take(&mut jobs.waiting)
            } else {
                VecDeque::new()
            }
        };
        stranded.into_iter().for_each(|job| job());
    }

    /// A thread's loop: the next job that waits, until none does, or the plugin's tasks were dropped.
    fn work(&self) {
        loop {
            let job = {
                let mut jobs = lock(&self.state);
                if self.closed.load(Ordering::SeqCst) {
                    jobs.waiting.clear();
                }
                match jobs.waiting.pop_front() {
                    Some(job) => job,
                    None => {
                        jobs.threads -= 1;
                        return;
                    }
                }
            };
            job();
        }
    }
}

/// A dialog's answer: what it was given, or `None` when it closed without one.
type Answer = Option<String>;
type DialogWait = (u64, Weak<Slot<Answer>>);
/// A request's reply.
type Reply = Result<Value, String>;

struct Task {
    future: Pin<Box<dyn Future<Output = ()>>>,
    wake: Arc<TaskWake>,
    /// The owner of the call that started it ([`Host::owner`]), under which every poll of it runs.
    owner: u64,
}

/// The tasks that are ready, which a waker on any thread adds to.
struct Queue {
    ready: Mutex<VecDeque<u64>>,
    /// The thread that polls, while one does: a wake on it is seen by that poll.
    polling: Mutex<Option<ThreadId>>,
    /// Wakes the host from elsewhere, so that its wake polls the task.
    host: Option<crate::Waker>,
}

struct TaskWake {
    id: u64,
    queued: AtomicBool,
    queue: Arc<Queue>,
}

impl Wake for TaskWake {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        if self.queued.swap(true, Ordering::SeqCst) {
            return;
        }
        lock(&self.queue.ready).push_back(self.id);
        let seen = *lock(&self.queue.polling) == Some(std::thread::current().id());
        if !seen && let Some(host) = &self.queue.host {
            host.wake();
        }
    }
}

/// Registers the plugin's tasks on `setup`: the hidden commands, a reply and a cancel handler, a wake handler and a
/// dispose callback.
pub(crate) fn register(setup: &mut Setup) -> Rc<Shared> {
    let id = setup.id().to_owned();
    let queue = Queue {
        ready: Mutex::new(VecDeque::new()),
        polling: Mutex::new(None),
        host: setup.waker(),
    };
    let shared = Rc::new(Shared {
        answer: format!("{id}.task.answer"),
        closed: format!("{id}.task.closed"),
        tasks: RefCell::new(BTreeMap::new()),
        next: Cell::new(0),
        live: Cell::new(0),
        queue: Arc::new(queue),
        host: Cell::new(None),
        answers: RefCell::new(vec![None; ANSWERS]),
        generation: Cell::new(0),
        replies: RefCell::new(HashMap::new()),
        spawner: setup.spawner(),
        pool: Arc::default(),
        disposed: Cell::new(false),
    });
    // An answer reaches the one dialog that holds its command, which it frees.
    for at in 0..ANSWERS {
        let answered = shared.clone();
        setup.command(
            Command::new(format!("{}.{at}", shared.answer)),
            move |host, input| {
                answered.enter(host, |shared| {
                    shared.finish_dialog(at, || Some(input.unwrap_or_default().to_owned()));
                });
            },
        );
    }
    // A close names its dialog's generation: it is a close with no answer only while that dialog still waits. The host
    // runs it for a dialog another replaced too, which is how that dialog's task goes on.
    let closed = shared.clone();
    setup.command(Command::new(shared.closed.clone()), move |host, input| {
        closed.enter(host, |shared| {
            let Some(generation) = input.and_then(|s| s.parse::<u64>().ok()) else {
                return;
            };
            let at = shared
                .answers
                .borrow()
                .iter()
                .position(|held| held.as_ref().is_some_and(|(id, _)| *id == generation));
            if let Some(at) = at {
                shared.finish_dialog(at, || None);
            }
        });
    });
    let replied = shared.clone();
    setup.on_reply(move |host, id, reply| {
        replied.enter(host, |shared| {
            let slot = shared
                .replies
                .borrow_mut()
                .remove(&id)
                .and_then(|slot| slot.upgrade());
            if let Some(slot) = slot {
                slot.fill(reply);
            }
        });
    });
    // A request its mount's close cancelled gets no reply: its wait gets [`CANCELLED`] in its place, once.
    let cancelled = shared.clone();
    setup.on_cancelled(move |host, id| {
        cancelled.enter(host, |shared| {
            let slot = shared
                .replies
                .borrow_mut()
                .remove(&id)
                .and_then(|slot| slot.upgrade());
            if let Some(slot) = slot {
                slot.fill(Err(CANCELLED.to_owned()));
            }
        });
    });
    let woken = shared.clone();
    setup.on_wake(move |host| woken.enter(host, |_| {}));
    let disposed = shared.clone();
    setup.on_dispose(move |host| disposed.dispose(host));
    shared
}

/// The handle of [`crate::Setup::tasks`].
pub(crate) fn tasks(shared: &Rc<Shared>) -> Tasks {
    Tasks {
        shared: Rc::downgrade(shared),
    }
}

impl Shared {
    fn finish_dialog(&self, at: usize, answer: impl FnOnce() -> Answer) {
        let held = self.answers.borrow_mut()[at].take();
        if let Some(slot) = held.and_then(|(_, slot)| slot.upgrade()) {
            slot.fill(answer());
        }
    }

    fn spawn(&self, future: Pin<Box<dyn Future<Output = ()>>>, owner: u64) {
        if self.disposed.get() {
            return;
        }
        if self.live.get() >= MAX_TASKS {
            panic!("a plugin has at most {MAX_TASKS} tasks at once: one more was spawned");
        }
        let id = self.next.get();
        self.next.set(id + 1);
        self.live.set(self.live.get() + 1);
        let wake = Arc::new(TaskWake {
            id,
            queued: AtomicBool::new(true),
            queue: self.queue.clone(),
        });
        self.tasks.borrow_mut().insert(
            id,
            Task {
                future,
                wake,
                owner,
            },
        );
        lock(&self.queue.ready).push_back(id);
    }

    /// Runs `deliver` and polls the tasks that are ready until none is, with `host` as their host, each under its own
    /// owner ([`Host::set_owner`]): what a task asks for is its starting call's owner's, whichever call goes on with
    /// it. Inside a poll (a task that spawns), it only delivers: the poll that runs goes on with what is ready.
    fn enter(&self, host: &dyn Host, deliver: impl FnOnce(&Self)) {
        if self.host.get().is_some() {
            return deliver(self);
        }
        let _polling = Polling::new(self, host);
        deliver(self);
        let mut call = None;
        while !self.disposed.get() {
            let Some(id) = lock(&self.queue.ready).pop_front() else {
                break;
            };
            let Some(mut task) = self.tasks.borrow_mut().remove(&id) else {
                continue;
            };
            task.wake.queued.store(false, Ordering::SeqCst);
            let waker = std::task::Waker::from(task.wake.clone());
            let other = *call.get_or_insert_with(|| host.owner()) != task.owner;
            if other {
                host.set_owner(Some(task.owner));
            }
            let polled = task.future.as_mut().poll(&mut Context::from_waker(&waker));
            if other {
                host.set_owner(None);
            }
            match polled {
                Poll::Ready(()) => self.live.set(self.live.get() - 1),
                Poll::Pending => drop(self.tasks.borrow_mut().insert(id, task)),
            }
        }
    }

    /// Drops every task, with `host` as the host of their destructors, and takes no more.
    fn dispose(&self, host: &dyn Host) {
        let _polling = Polling::new(self, host);
        self.abandon();
    }

    /// Drops every task and takes no more. Each task drops on its own inside a catch, so a destructor that panics, such
    /// as one that uses its `Cx` with no host lent (a failed plugin's teardown), leaves the others to drop and never
    /// unwinds into the host.
    pub(crate) fn abandon(&self) {
        self.disposed.set(true);
        self.pool.closed.store(true, Ordering::SeqCst);
        let tasks = std::mem::take(&mut *self.tasks.borrow_mut());
        for task in tasks.into_values() {
            let _ = catch_unwind(AssertUnwindSafe(|| drop(task)));
        }
        self.replies.borrow_mut().clear();
        self.answers.borrow_mut().fill(None);
        self.live.set(0);
    }
}

impl Drop for Shared {
    /// The plugin's registrations went without a dispose or an abandon: its tasks drop as [`Shared::abandon`] drops
    /// them.
    fn drop(&mut self) {
        self.abandon();
    }
}

/// Lends the call's host to the tasks it polls, until it drops, also on a panic.
struct Polling<'a> {
    shared: &'a Shared,
}

impl<'a> Polling<'a> {
    fn new(shared: &'a Shared, host: &dyn Host) -> Self {
        // SAFETY: only the lifetime is erased. The pointer is read only by `Cx::with`, while this guard lives, inside
        // the call that lent `host`; the guard clears it as it drops.
        let host = unsafe {
            std::mem::transmute::<*const (dyn Host + '_), *const (dyn Host + 'static)>(host)
        };
        shared.host.set(Some(host));
        *lock(&shared.queue.polling) = Some(std::thread::current().id());
        Self { shared }
    }
}

impl Drop for Polling<'_> {
    fn drop(&mut self) {
        self.shared.host.set(None);
        *lock(&self.shared.queue.polling) = None;
    }
}
