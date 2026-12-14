//! The JS host as a child process, supervised: the UI thread never touches a pipe. The protocol runs both ways on the
//! child's standard input, one connection ([`channel`], js-stdio): a writer thread drains a bounded queue into it; a
//! reader thread reads and decodes frames from it into a bounded inbox and wakes the UI thread; a watch thread names
//! the JS host hung when the oldest event it has not acknowledged is over the limit, and over its memory budget when
//! its resident set is. Standard output and standard error are the plugins' own: what a plugin writes to the
//! descriptor itself (`fs.writeSync(1, …)`, which no JS-level redirect reaches) and its prints are logged, and neither
//! can break the protocol.
//!
//! What bounds what (S2):
//!
//! - host to child: the queued bytes ([`Limits::queued`]); a send over them waits in the host's overflow, up to
//!   [`Limits::inbox`] bytes, and past that is refused, but for what settles the JS host's work, which waits in a
//!   reserve as large again; past the reserve the host ends the JS host rather than block or drop it;
//! - child to host, ordered messages: their count and bytes unread by the UI thread ([`Limits::ordered`],
//!   [`Limits::inbox`]); over either, the JS host broke the contract (a flood of effects) and is ended;
//! - child to host, trees: after [`Limits::trees`] unread ones the reader stops reading, so the child blocks on its own
//!   pipe: a flood of trees costs neither memory nor the UI thread's time.
//!
//! The child dies with the host, and takes what it started with it: when its input ends (a rule of the protocol), when
//! a thread of its own sees its parent gone, and on Linux on the parent-death signal, it kills its descendants and its
//! process group, itself last (`host.ts` `killAll`). On Linux it is a child subreaper, so a descendant whose parent
//! exited stays its own, also one that left the group; elsewhere the group alone. The host kills the group whole when it
//! ends the child. On Windows a job holds the child and everything it starts, and the system closes it with the host.

#![allow(unsafe_code)]

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::process::{ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::proto::{MAGIC, Revision, Up, VERSION};
use super::wire;

/// The bounds of one JS host. Starting values, as the other limits of 4.2 and 4.4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Bytes queued for the child.
    pub queued: usize,
    /// Ordered messages from the child the UI thread has not taken: 512, as a setup that watches the 128 reads a
    /// plugin may sends one message a watch, beside its others, while the UI thread may be busy (the lab's 140 watches
    /// flooded 256 under load). The bytes bound below holds their memory.
    pub ordered: usize,
    /// Bytes of them.
    pub inbox: usize,
    /// Trees from the child the UI thread has not taken, before the reader stops reading (S2: 8).
    pub trees: usize,
    /// How long the oldest event may wait for its acknowledgement.
    pub ack: Duration,
    /// Handshake, load and setup timeout. These events may import modules before acknowledging.
    pub setup: Duration,
    /// The JS host's resident set (S2: a minimal Bun is 20 to 26 MiB; 58 MB a loaded one).
    pub memory: u64,
    /// How often the resident set is read.
    pub poll: Duration,
    /// How long a dropped child may take to end after its input closes before its process group is killed.
    pub grace: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            queued: 1 << 20,
            ordered: 512,
            inbox: 8 << 20,
            trees: 8,
            ack: Duration::from_secs(1),
            setup: Duration::from_secs(10),
            memory: 512 << 20,
            poll: Duration::from_millis(500),
            grace: Duration::from_millis(500),
        }
    }
}

/// What the UI thread takes from the child.
#[derive(Debug)]
pub enum Event {
    Up(Box<Up>),
    Tree(Box<Revision>),
    /// The JS host ended or broke the protocol; why, and the plugin whose messages flooded the host, if that was it.
    /// Nothing follows.
    Gone(String, Option<String>),
    /// Event `seq` was not acknowledged within the limit.
    Hung {
        seq: u64,
    },
    /// The resident set, over the budget.
    Memory(u64),
}

/// What an event waits for before the JS host owes nothing for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    /// Its acknowledgement.
    Ack,
    /// Its answer: a handler returned and its views were sent, a view was sent, a ping was answered. An acknowledgement
    /// is not progress.
    Answer,
    /// A load's answer, whose setup may run up to [`Limits::setup`] once it started.
    Setup,
}

/// A send the queue refused.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// The queue holds too much: the child does not read.
    Full,
    /// The frame alone is over what the queue holds.
    TooLarge(usize),
}

/// What the JS host owes: the events it has not acknowledged or answered, and when it last sent anything.
struct Owed {
    /// Each event, what it waits for, and whether the JS host said it started it.
    events: VecDeque<(u64, Wait, bool)>,
    progress: Instant,
}

struct Out {
    /// A send was refused for the queue's bound: the writer wakes the UI thread once it takes a frame, so the host's
    /// overflow moves on, whether or not the child answers what it reads (overflow-flake).
    wants_room: bool,
    frames: VecDeque<Vec<u8>>,
    bytes: usize,
    closed: bool,
}

#[derive(Default)]
struct Inbox {
    events: VecDeque<Event>,
    ordered: usize,
    bytes: usize,
    trees: usize,
    /// The unread messages of each plugin's own: every one that names it ([`owner`]), such as its effects, its watches
    /// and the start of its code that ran for an answer. The end of that code names no plugin; with the start counted,
    /// the plugin's own are still most of a flood of its effects and their answers.
    effects: std::collections::HashMap<String, usize>,
    /// The unread bytes of each plugin's own messages, which name it for a flood of bytes.
    sizes: std::collections::HashMap<String, usize>,
    /// A `Gone` was queued: nothing more is.
    ended: bool,
}

struct Shared {
    limits: Limits,
    out: Mutex<Out>,
    out_ready: Condvar,
    inbox: Mutex<Inbox>,
    room: Condvar,
    /// What the JS host owes. It is hung when it owes something and sent nothing for the limit: a queue that moves is
    /// not a hang, however long, and one handler that runs past the limit is.
    sent: Mutex<Owed>,
    watch: Condvar,
    /// The last acknowledged sequence.
    acked: AtomicU64,
    /// The JS host said the protocol's hello: it started.
    hello: AtomicBool,
    /// The reader waits for the host to take its trees: what the JS host sent after them is not read, so its silence
    /// is the host's, not the JS host's.
    held: AtomicBool,
    /// A test holds the frames the host sends the child, as one that reads nothing does: its queue stays full, so the
    /// host's overflow does not drain behind the test ([`Child::hold_input`]).
    input_held: AtomicBool,
    /// Bytes read from the child, and of them in trees.
    read: AtomicU64,
    read_trees: AtomicU64,
    closed: AtomicBool,
    /// A wake waits for the UI thread.
    pending: AtomicBool,
    wake: Box<dyn Fn() + Send + Sync>,
    /// The last lines of standard error, for the report of a death.
    stderr: Mutex<VecDeque<String>>,
    /// The last records of what plugins wrote to standard output ([`stray`]).
    stray: Mutex<VecDeque<String>>,
    process: Mutex<Option<std::process::Child>>,
    pid: u32,
    /// The job that holds the child and what it starts; closing it ends them all. It goes when the child is killed,
    /// not when the `Child` drops, so a drop's grace period stands.
    #[cfg(windows)]
    job: Mutex<Option<mcode_util::win::KillOnCloseJob>>,
}

/// A running JS host. Dropping it closes its input, which ends it; one that does not end within 500 ms is killed, off
/// the UI thread.
pub struct Child {
    shared: Arc<Shared>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Child {
    /// Starts `command` with the protocol's channel as its standard input, and its standard output and error piped to
    /// the log. `wake` runs on another thread, once per batch, when the UI thread has something to take.
    pub fn spawn(
        mut command: Command,
        limits: Limits,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> std::io::Result<Self> {
        let (reader, writer, theirs) = channel::open()?;
        command
            .stdin(theirs)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        contain(&mut command);
        let mut process = command.spawn()?;
        // The child's end goes with the command: the reader sees the end of the stream once the child's copies close.
        drop(command);
        // Without its job the child would outlive a client that dies: it is not run then.
        #[cfg(windows)]
        let job = match mcode_util::win::KillOnCloseJob::new()
            .and_then(|job| job.assign(&process).map(|()| job))
        {
            Ok(job) => job,
            Err(error) => {
                let _ = process.kill();
                let _ = process.wait();
                return Err(error);
            }
        };
        let (stdout, stderr) = (process.stdout.take(), process.stderr.take());
        let pid = process.id();
        let shared = Arc::new(Shared {
            limits,
            out: Mutex::new(Out {
                frames: VecDeque::new(),
                bytes: 0,
                closed: false,
                wants_room: false,
            }),
            out_ready: Condvar::new(),
            inbox: Mutex::default(),
            room: Condvar::new(),
            sent: Mutex::new(Owed {
                events: VecDeque::new(),
                progress: Instant::now(),
            }),
            watch: Condvar::new(),
            acked: AtomicU64::new(0),
            hello: AtomicBool::new(false),
            held: AtomicBool::new(false),
            input_held: AtomicBool::new(false),
            read: AtomicU64::new(0),
            read_trees: AtomicU64::new(0),
            closed: AtomicBool::new(false),
            pending: AtomicBool::new(false),
            wake: Box::new(wake),
            stderr: Mutex::default(),
            stray: Mutex::default(),
            process: Mutex::new(Some(process)),
            pid,
            #[cfg(windows)]
            job: Mutex::new(Some(job)),
        });
        let child = Self {
            shared: shared.clone(),
        };
        let named = |name: &str| std::thread::Builder::new().name(format!("js-host-{name}"));
        {
            let shared = shared.clone();
            named("writer").spawn(move || write(&shared, writer))?;
        }
        {
            let shared = shared.clone();
            named("reader").spawn(move || read(&shared, reader))?;
        }
        if let Some(stdout) = stdout {
            let shared = shared.clone();
            named("stdout").spawn(move || stray(&shared, stdout))?;
        }
        if let Some(stderr) = stderr {
            let shared = shared.clone();
            named("stderr").spawn(move || errors(&shared, stderr))?;
        }
        named("watch").spawn(move || watch(&shared))?;
        Ok(child)
    }

    pub fn pid(&self) -> u32 {
        self.shared.pid
    }

    /// Queues one frame; `seq` is the event it carries, whose acknowledgement or answer the watch waits for as `wait`
    /// says. Refused when the queue has no room, or the child ended.
    /// Queues the head of the stream, the host's hello, whatever the bound of the queued bytes ([`Limits::queued`]):
    /// without it the JS host follows nothing after it, so a fresh child takes it first. Only a closed child refuses
    /// it.
    pub fn send_head(&self, kind: u8, payload: &[u8]) -> Result<(), Refused> {
        let frame = wire::encode(kind, payload);
        let mut out = lock(&self.shared.out);
        if out.closed {
            return Err(Refused::Full);
        }
        out.bytes += frame.len();
        out.frames.push_back(frame);
        drop(out);
        self.shared.out_ready.notify_all();
        Ok(())
    }

    pub fn send(
        &self,
        kind: u8,
        payload: &[u8],
        seq: Option<u64>,
        wait: Wait,
    ) -> Result<(), Refused> {
        let frame = wire::encode(kind, payload);
        if frame.len() > self.shared.limits.queued {
            return Err(Refused::TooLarge(frame.len()));
        }
        {
            let mut out = lock(&self.shared.out);
            if out.closed || out.bytes + frame.len() > self.shared.limits.queued {
                out.wants_room = !out.closed;
                return Err(Refused::Full);
            }
            out.bytes += frame.len();
            out.frames.push_back(frame);
        }
        if let Some(seq) = seq {
            let mut owed = lock(&self.shared.sent);
            // The clock starts when something is owed, not at the JS host's last word before it.
            if owed.events.is_empty() {
                owed.progress = Instant::now();
            }
            owed.events.push_back((seq, wait, false));
            drop(owed);
            self.shared.watch.notify_all();
        }
        self.shared.out_ready.notify_all();
        Ok(())
    }

    /// What the child sent since the last take, in order.
    pub fn take(&self) -> Vec<Event> {
        self.shared.pending.store(false, Ordering::Release);
        let mut inbox = lock(&self.shared.inbox);
        let events: Vec<Event> = inbox.events.drain(..).collect();
        (inbox.ordered, inbox.bytes, inbox.trees) = (0, 0, 0);
        inbox.effects.clear();
        inbox.sizes.clear();
        drop(inbox);
        self.shared.room.notify_all();
        events
    }

    /// The bytes read from the child so far, and of them in trees.
    pub fn read(&self) -> (u64, u64) {
        (
            self.shared.read.load(Ordering::Relaxed),
            self.shared.read_trees.load(Ordering::Relaxed),
        )
    }

    /// Holds what the host sends the child, as one that reads nothing does, and releases it again: what is queued
    /// stays queued, so the host's overflow cannot drain behind a test that needs it full.
    #[doc(hidden)]
    pub fn hold_input(&self, held: bool) {
        self.shared.input_held.store(held, Ordering::Release);
        self.shared.out_ready.notify_all();
    }

    /// The last acknowledged sequence.
    pub fn acked(&self) -> u64 {
        self.shared.acked.load(Ordering::Acquire)
    }

    /// The child's resident set, in bytes, where the system tells it.
    pub fn resident(&self) -> Option<u64> {
        resident(&self.shared)
    }

    /// The last lines the child wrote to standard error.
    pub fn stderr(&self) -> Vec<String> {
        lock(&self.shared.stderr).iter().cloned().collect()
    }

    /// The last records of what the child's plugins wrote to standard output, as they were logged.
    pub fn stray(&self) -> Vec<String> {
        lock(&self.shared.stray).iter().cloned().collect()
    }

    /// Ends the child at once, with every process of its group, and reaps it.
    pub fn kill(&self) {
        close(&self.shared);
        kill(&self.shared);
    }
}

impl Drop for Child {
    fn drop(&mut self) {
        close(&self.shared);
        let shared = self.shared.clone();
        // The child ends when its input does; one that does not is killed. Off the UI thread, as a hang may be why it
        // is dropped.
        let reaped = std::thread::Builder::new()
            .name("js-host-reap".to_owned())
            .spawn(move || {
                let deadline = Instant::now() + shared.limits.grace;
                while Instant::now() < deadline {
                    let exited = lock(&shared.process).as_mut().is_none_or(exited);
                    if exited {
                        // Its group may hold what it started.
                        kill(&shared);
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                kill(&shared);
            });
        if reaped.is_err() {
            kill(&self.shared);
        }
    }
}

/// Marks the child ended for every thread: the writer stops, so its input closes, and the reader stops waiting for room.
fn close(shared: &Shared) {
    shared.closed.store(true, Ordering::Release);
    lock(&shared.out).closed = true;
    shared.out_ready.notify_all();
    shared.room.notify_all();
    shared.watch.notify_all();
}

/// Ends the child's process group, then reaps the child: how it exited, once.
fn kill(shared: &Shared) -> Option<std::process::ExitStatus> {
    let mut process = lock(&shared.process).take()?;
    #[cfg(unix)]
    // SAFETY: a signal to the child's own process group, which `contain` made; nothing reaps the child before this (see
    // `exited`), so its ID still names it.
    unsafe {
        libc::kill(-(process.id() as libc::pid_t), libc::SIGKILL);
    }
    #[cfg(windows)]
    drop(lock(&shared.job).take());
    let _ = process.kill();
    process.wait().ok()
}

/// Whether the child exited, without reaping it on Unix: until [`kill`] signalled its group, its ID cannot name
/// another process.
fn exited(process: &mut std::process::Child) -> bool {
    #[cfg(unix)]
    {
        // SAFETY: `info` is plain data, zeroed as POSIX asks before a `WNOHANG` call; it stays zero when nothing exited.
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        let options = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
        // SAFETY: as above; `waitid` writes only `info`.
        let found =
            unsafe { libc::waitid(libc::P_PID, process.id() as libc::id_t, &mut info, options) };
        found == 0 && info.si_signo == libc::SIGCHLD
    }
    #[cfg(not(unix))]
    {
        matches!(process.try_wait(), Ok(Some(_)))
    }
}

/// Gives the child a process group of its own, and on Linux its death with the host's; on Windows a group of its own
/// for console events.
fn contain(command: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
        #[cfg(target_os = "linux")]
        {
            let parent = std::process::id() as libc::pid_t;
            // SAFETY: async-signal-safe calls only, between fork and exec.
            unsafe {
                command.pre_exec(move || {
                    // A signal the JS host answers by ending everything it started, then itself (`host.ts`
                    // `killAll`); as a subreaper, what its plugins started stays its descendant though its parent exits.
                    if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0
                        || libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1) != 0
                    {
                        return Err(std::io::Error::last_os_error());
                    }
                    // The host may have died before the call: then nobody would kill the child.
                    if libc::getppid() != parent {
                        libc::_exit(1);
                    }
                    Ok(())
                });
            }
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    }
}

fn write(shared: &Shared, mut writer: channel::Writer) {
    loop {
        let (frame, room) = {
            let mut out = lock(&shared.out);
            loop {
                // A held input pops nothing; the close still ends it. Unheld, what was queued before the close goes
                // first: a test's hold is the only thing that may leave frames behind ([`Child::hold_input`]).
                if !shared.input_held.load(Ordering::Acquire)
                    && let Some(frame) = out.frames.pop_front()
                {
                    out.bytes -= frame.len();
                    break (Some(frame), std::mem::take(&mut out.wants_room));
                }
                if out.closed {
                    break (None, false);
                }
                out = shared
                    .out_ready
                    .wait(out)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
            }
        };
        let Some(frame) = frame else { break };
        // The queue has room the host waits for: it moves what waits in its overflow.
        if room {
            (shared.wake)();
        }
        if writer
            .write_all(&frame)
            .and_then(|()| writer.flush())
            .is_err()
        {
            break;
        }
    }
    // The end of input, which ends the child.
    writer.end();
}

/// The plugin a message of the JS host is its own, when it names one.
fn owner(up: &Up) -> Option<&str> {
    match up {
        Up::Effects { id, .. }
        | Up::Watch { id, .. }
        | Up::Unwatch { id, .. }
        | Up::Manifest { id, .. }
        | Up::Fail { id, .. }
        | Up::Entered { id: Some(id) }
        | Up::Log { id: Some(id), .. } => Some(id),
        _ => None,
    }
}

/// Queues `event` for the UI thread and wakes it, unless the stream ended. Over a bound, the stream ends instead.
fn deliver(shared: &Shared, event: Event, bytes: usize) -> bool {
    let mut inbox = lock(&shared.inbox);
    if inbox.ended {
        return false;
    }
    let event = match &event {
        Event::Tree(_) => {
            inbox.trees += 1;
            event
        }
        Event::Up(up)
            if inbox.ordered + 1 > shared.limits.ordered
                || inbox.bytes + bytes > shared.limits.inbox =>
        {
            let why = format!(
                "the JS host sent over {} messages or {} bytes the host had not taken",
                shared.limits.ordered, shared.limits.inbox
            );
            // The plugin whose own messages are most of them flooded it, this one counted: by their bytes when the
            // bytes overflowed, else by their number.
            let (mut counts, mut sizes) = (inbox.effects.clone(), inbox.sizes.clone());
            if let Some(id) = owner(up) {
                *counts.entry(id.to_owned()).or_default() += 1;
                *sizes.entry(id.to_owned()).or_default() += bytes;
            }
            let (table, total) = match inbox.bytes + bytes > shared.limits.inbox {
                true => (sizes, inbox.bytes + bytes),
                false => (counts, inbox.ordered + 1),
            };
            let most = table.into_iter().max_by_key(|(_, count)| *count);
            Event::Gone(
                why,
                most.filter(|(_, count)| count * 2 > total)
                    .map(|(id, _)| id),
            )
        }
        Event::Up(up) => {
            inbox.ordered += 1;
            inbox.bytes += bytes;
            if let Some(id) = owner(up) {
                *inbox.effects.entry(id.to_owned()).or_default() += 1;
                *inbox.sizes.entry(id.to_owned()).or_default() += bytes;
            }
            event
        }
        Event::Gone(..) | Event::Hung { .. } | Event::Memory(_) => event,
    };
    inbox.ended |= matches!(event, Event::Gone(..));
    let ended = inbox.ended;
    inbox.events.push_back(event);
    drop(inbox);
    if !shared.pending.swap(true, Ordering::AcqRel) {
        (shared.wake)();
    }
    !ended
}

fn read(shared: &Shared, reader: channel::Reader) {
    let mut input = std::io::BufReader::with_capacity(64 << 10, reader);
    let mut hello = false;
    // The pieces of a control message too large for one frame, until its control frame, within the bytes the host
    // holds of what it has not taken.
    let mut pieces = Vec::new();
    loop {
        let frame = wire::read(&mut input);
        let gone = |why: String| Event::Gone(why, None);
        let (kind, mut payload) = match frame {
            Ok(Some(frame)) => frame,
            Ok(None) => {
                deliver(shared, gone(ended(shared, "the JS host exited")), 0);
                return;
            }
            Err(broken) => {
                deliver(
                    shared,
                    gone(ended(
                        shared,
                        &format!("the JS host broke the protocol: {broken}"),
                    )),
                    0,
                );
                return;
            }
        };
        shared
            .read
            .fetch_add(payload.len() as u64 + 5, Ordering::Relaxed);
        if kind == wire::TREE {
            shared
                .read_trees
                .fetch_add(payload.len() as u64 + 5, Ordering::Relaxed);
        }
        if kind == wire::PIECE || (kind == wire::CONTROL && !pieces.is_empty()) {
            // Each piece is a whole frame, the control frame the rest: a message in pieces is at most its bound in
            // frames, so each piece may count as progress.
            if kind == wire::PIECE && payload.len() != wire::CONTROL_CAP {
                let why = format!(
                    "the JS host broke the protocol: a piece of {} bytes",
                    payload.len()
                );
                deliver(shared, gone(ended(shared, &why)), 0);
                return;
            }
            // What it joins counts with what the UI thread has not taken, within one bound.
            let held = lock(&shared.inbox).bytes;
            if held + pieces.len() + payload.len() > shared.limits.inbox {
                let why = format!(
                    "the JS host sent over {} bytes the host had not taken, a message in pieces among them",
                    shared.limits.inbox
                );
                deliver(shared, gone(ended(shared, &why)), 0);
                return;
            }
            pieces.append(&mut payload);
            if kind == wire::PIECE {
                lock(&shared.sent).progress = Instant::now();
                continue;
            }
            payload = std::mem::take(&mut pieces);
        }
        let len = payload.len();
        let event = match kind {
            wire::TREE => {
                serde_json::from_slice::<Revision>(&payload).map(|tree| Event::Tree(Box::new(tree)))
            }
            _ => serde_json::from_slice::<Up>(&payload).map(|up| Event::Up(Box::new(up))),
        };
        let event = match event {
            Ok(event) => event,
            Err(error) => {
                let why = format!("the JS host sent a message the host cannot read: {error}");
                deliver(shared, gone(why), 0);
                return;
            }
        };
        if !hello {
            match &event {
                Event::Up(up) if matches!(&**up, Up::Hello { magic, version, .. } if magic == MAGIC && *version == VERSION) =>
                {
                    hello = true;
                    shared.hello.store(true, Ordering::Release);
                }
                _ => {
                    let why = format!(
                        "the JS host did not start with the protocol's hello (version {VERSION})"
                    );
                    deliver(shared, gone(why), 0);
                    return;
                }
            }
        }
        // Anything the JS host sends is progress.
        lock(&shared.sent).progress = Instant::now();
        if let Event::Up(up) = &event
            && let Up::Ack { seq } = **up
        {
            shared.acked.fetch_max(seq, Ordering::AcqRel);
            lock(&shared.sent)
                .events
                .retain(|(sent, wait, _)| *sent > seq || *wait != Wait::Ack);
            shared.watch.notify_all();
            // It read: what waits in the host's overflow can go.
            if !shared.pending.swap(true, Ordering::AcqRel) {
                (shared.wake)();
            }
            continue;
        }
        if let Event::Up(up) = &event
            && let Up::Started { seq } = **up
        {
            let mut owed = lock(&shared.sent);
            owed.events
                .iter_mut()
                .filter(|(sent, ..)| *sent == seq)
                .for_each(|(_, _, started)| *started = true);
        }
        if let Event::Up(up) = &event
            && let Up::Done { seq, .. }
            | Up::Loaded { seq, .. }
            | Up::Described { seq, .. }
            | Up::Unsupported { seq, .. }
            | Up::Pong { seq, .. } = &**up
        {
            lock(&shared.sent).events.retain(|(sent, ..)| sent != seq);
            shared.watch.notify_all();
        }
        if matches!(event, Event::Tree(_)) {
            // Backpressure: past the bound of unread trees the child blocks on its own pipe. Until the host takes them,
            // what the child sent after them waits unread: the time is not the child's silence.
            let mut inbox = lock(&shared.inbox);
            let held = inbox.trees >= shared.limits.trees;
            shared.held.store(held, Ordering::Release);
            while inbox.trees >= shared.limits.trees && !shared.closed.load(Ordering::Acquire) {
                inbox = shared
                    .room
                    .wait(inbox)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
            }
            drop(inbox);
            if held {
                lock(&shared.sent).progress = Instant::now();
                shared.held.store(false, Ordering::Release);
            }
        }
        if !deliver(shared, event, len) {
            return;
        }
    }
}

/// Why the child's output ended, with how it exited and its last words, as soon as the system tells them.
fn ended(shared: &Shared, why: &str) -> String {
    let deadline = Instant::now() + Duration::from_millis(100);
    let mut status = None;
    while Instant::now() < deadline {
        // It exited: its group goes with it, and then it is reaped.
        if lock(&shared.process).as_mut().is_some_and(exited) {
            status = kill(shared);
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let mut why = why.to_owned();
    if let Some(status) = status {
        why = format!("{why} ({status})");
    }
    let last: Vec<String> = lock(&shared.stderr)
        .iter()
        .rev()
        .take(3)
        .rev()
        .cloned()
        .collect();
    if !last.is_empty() {
        why = format!("{why}: {}", last.join(" / "));
    }
    why
}

fn errors(shared: &Shared, stderr: std::process::ChildStderr) {
    const LINES: usize = 16;
    const LINE: usize = 4096;
    let mut input = BufReader::new(stderr);
    let mut line = Vec::new();
    loop {
        line.clear();
        match std::io::Read::take(&mut input, LINE as u64).read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let text = String::from_utf8_lossy(&line).trim_end().to_owned();
        if text.is_empty() {
            continue;
        }
        log::warn!("js host: {text}");
        let mut last = lock(&shared.stderr);
        if last.len() == LINES {
            last.pop_front();
        }
        last.push_back(text);
    }
}

/// What marks, on standard output, whose code the JS host runs from then on: the plugin's ID as JSON, or `null`, up to
/// a NUL (`host.ts` `own`). What a plugin writes with `fs.writeSync(1, …)` while its code runs comes after its mark, as
/// writes to one descriptor from one thread keep their order.
const OWNER: &[u8] = b"\0MCODE_JS_HOST_OWNER ";

/// The most records of standard output logged in a second, the most bytes logged for one JS host, and the most of a
/// record's bytes shown.
const STRAY_LINES: u32 = 10;
const STRAY_TOTAL: u64 = 64 << 10;
const STRAY_SHOWN: usize = 200;

/// Logs child stdout under the active plugin’s name. The protocol uses a separate channel.
fn stray(shared: &Shared, mut stdout: ChildStdout) {
    let mut log = Stray::default();
    let mut buffer = vec![0; 16 << 10];
    let mut pending = Vec::new();
    loop {
        let read = match std::io::Read::read(&mut stdout, &mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => read,
        };
        pending.extend_from_slice(&buffer[..read]);
        log.take(&mut pending);
        log.record();
        log.flush(shared);
    }
    log.bytes.append(&mut pending);
    log.record();
    log.flush(shared);
}

/// What [`stray`] reads: whose code runs, its bytes not recorded yet, the records not logged yet, and the bounds'
/// counts.
struct Stray {
    owner: Option<String>,
    bytes: Vec<u8>,
    records: Vec<String>,
    logged: u64,
    window: Instant,
    lines: u32,
    dropped: u64,
    capped: bool,
}

impl Default for Stray {
    fn default() -> Self {
        Self {
            owner: None,
            bytes: Vec::new(),
            records: Vec::new(),
            logged: 0,
            window: Instant::now(),
            lines: 0,
            dropped: 0,
            capped: false,
        }
    }
}

impl Stray {
    /// Splits what `pending` holds by the marks in it; what may be the start of a mark stays in it.
    fn take(&mut self, pending: &mut Vec<u8>) {
        loop {
            let Some(at) = pending
                .windows(OWNER.len())
                .position(|window| window == OWNER)
            else {
                // The longest end that could begin a mark waits for the next read.
                let keep = (1..OWNER.len().min(pending.len() + 1))
                    .rev()
                    .find(|keep| pending.ends_with(&OWNER[..*keep]))
                    .unwrap_or(0);
                self.bytes.extend(pending.drain(..pending.len() - keep));
                return;
            };
            let Some(end) = pending[at + OWNER.len()..]
                .iter()
                .position(|byte| *byte == 0)
            else {
                self.bytes.extend(pending.drain(..at));
                // A mark is short: one that does not end is a plugin's bytes.
                if pending.len() > 4096 {
                    self.bytes.extend(pending.drain(..1));
                    continue;
                }
                return;
            };
            let owner = serde_json::from_slice::<Option<String>>(
                &pending[at + OWNER.len()..at + OWNER.len() + end],
            );
            self.bytes.extend(pending.drain(..at));
            pending.drain(..OWNER.len() + end + 1);
            let owner = owner.unwrap_or(None);
            if owner != self.owner {
                self.record();
                self.owner = owner;
            }
        }
    }

    /// Logs the records made.
    fn flush(&mut self, shared: &Shared) {
        for record in self.records.drain(..) {
            log::warn!("js host: {record}");
            let mut last = lock(&shared.stray);
            if last.len() == 16 {
                last.pop_front();
            }
            last.push_back(record);
        }
    }

    /// Records the bytes kept, which go, unless a bound holds them back; then they are counted.
    fn record(&mut self) {
        if let Some(record) = self.made() {
            self.records.push(record);
        }
    }

    fn made(&mut self) -> Option<String> {
        if self.bytes.is_empty() {
            return None;
        }
        let bytes = std::mem::take(&mut self.bytes);
        let now = Instant::now();
        if now.duration_since(self.window) >= Duration::from_secs(1) {
            (self.window, self.lines) = (now, 0);
        }
        if self.logged >= STRAY_TOTAL {
            self.dropped += bytes.len() as u64;
            if !std::mem::replace(&mut self.capped, true) {
                return Some(format!(
                    "plugins wrote over {STRAY_TOTAL} bytes to standard output; what follows is not logged"
                ));
            }
            return None;
        }
        if self.lines >= STRAY_LINES {
            self.dropped += bytes.len() as u64;
            return None;
        }
        self.lines += 1;
        self.logged += bytes.len() as u64;
        let who = match &self.owner {
            Some(id) => format!("plugin {id}"),
            None => "a plugin (the JS host ran none's code as it was written, so it is not named)"
                .to_owned(),
        };
        let mut shown: String = String::from_utf8_lossy(&bytes[..bytes.len().min(STRAY_SHOWN)])
            .escape_debug()
            .collect();
        if bytes.len() > STRAY_SHOWN {
            shown.push('…');
        }
        let before = match std::mem::take(&mut self.dropped) {
            0 => String::new(),
            dropped => format!(" ({dropped} bytes before it were not logged)"),
        };
        Some(format!(
            "{who} wrote {} bytes to standard output, which reaches no terminal here{before}: \"{shown}\"",
            bytes.len()
        ))
    }
}

/// The protocol's connection with the child: one stream both ways, whose other end is the child's standard input, so
/// its standard output is free for what plugins write there (js-stdio). The child owns its end by construction: it is
/// made for it, and no name or path leads to it but its own descriptor.
mod channel {
    use std::process::Stdio;

    #[cfg(unix)]
    pub(super) struct Reader(std::os::unix::net::UnixStream);
    #[cfg(unix)]
    pub(super) struct Writer(std::os::unix::net::UnixStream);

    /// A socket pair: this process's reader and writer of one end, and the other end for the child's standard input.
    #[cfg(unix)]
    pub(super) fn open() -> std::io::Result<(Reader, Writer, Stdio)> {
        let (ours, theirs) = std::os::unix::net::UnixStream::pair()?;
        // A pipe's room either way, whatever a socket's default (8 KiB on macOS).
        for stream in [&ours, &theirs] {
            for option in [libc::SO_SNDBUF, libc::SO_RCVBUF] {
                let size: libc::c_int = 64 << 10;
                // SAFETY: a plain option of an open socket, the value's size given.
                unsafe {
                    libc::setsockopt(
                        std::os::fd::AsRawFd::as_raw_fd(stream),
                        libc::SOL_SOCKET,
                        option,
                        std::ptr::from_ref(&size).cast(),
                        size_of::<libc::c_int>() as libc::socklen_t,
                    );
                }
            }
        }
        Ok((
            Reader(ours.try_clone()?),
            Writer(ours),
            Stdio::from(std::os::fd::OwnedFd::from(theirs)),
        ))
    }

    #[cfg(unix)]
    impl Writer {
        /// The end of the child's input; what it still writes is read.
        pub(super) fn end(self) {
            let _ = self.0.shutdown(std::net::Shutdown::Write);
        }
    }

    #[cfg(windows)]
    pub(super) struct Reader(std::sync::Arc<mcode_util::win::Duplex>);
    #[cfg(windows)]
    pub(super) struct Writer(std::sync::Arc<mcode_util::win::Duplex>);

    /// A duplex named pipe ([`mcode_util::win::duplex`]): its end here, read and written apart, and the child's end.
    #[cfg(windows)]
    pub(super) fn open() -> std::io::Result<(Reader, Writer, Stdio)> {
        let (duplex, theirs) = mcode_util::win::duplex()?;
        let duplex = std::sync::Arc::new(duplex);
        Ok((Reader(duplex.clone()), Writer(duplex), Stdio::from(theirs)))
    }

    #[cfg(windows)]
    impl Writer {
        /// The end of the child's input. A named pipe has no half-close: it ends both ways, once the host wants nothing
        /// more of the child.
        pub(super) fn end(self) {
            self.0.disconnect();
        }
    }

    impl std::io::Read for Reader {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            #[cfg(unix)]
            return std::io::Read::read(&mut self.0, buffer);
            #[cfg(windows)]
            return self.0.read(buffer);
        }
    }

    impl std::io::Write for Writer {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            #[cfg(unix)]
            return std::io::Write::write(&mut self.0, bytes);
            #[cfg(windows)]
            return self.0.write(bytes);
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
}

fn watch(shared: &Shared) {
    // The progress a hang was named at, so one silence is named once.
    let mut named = None;
    let mut memory_told = false;
    let mut polled = Instant::now();
    let mut owed = lock(&shared.sent);
    loop {
        if shared.closed.load(Ordering::Acquire) {
            return;
        }
        let now = Instant::now();
        let mut wait = shared.limits.poll.saturating_sub(now - polled);
        // While the reader waits for the host to take its trees, the JS host's answers wait unread behind them.
        if shared.held.load(Ordering::Acquire) {
            owed.progress = now;
        }
        if !owed.events.is_empty() {
            // The JS host's start and a setup that started may take the setup's time; anything else, the limit.
            let setup = !shared.hello.load(Ordering::Acquire)
                || owed
                    .events
                    .iter()
                    .any(|(_, wait, started)| *started && *wait == Wait::Setup);
            let limit = if setup {
                shared.limits.setup
            } else {
                shared.limits.ack
            };
            let due = owed.progress + limit;
            if now >= due && named != Some(owed.progress) {
                named = Some(owed.progress);
                // The event it was running, if it said, else the oldest it owes.
                let running = owed
                    .events
                    .iter()
                    .find(|(.., started)| *started)
                    .or(owed.events.front());
                let seq = running.map_or(0, |(seq, ..)| *seq);
                drop(owed);
                deliver(shared, Event::Hung { seq }, 0);
                owed = lock(&shared.sent);
                continue;
            }
            wait = wait.min(
                due.saturating_duration_since(now)
                    .max(Duration::from_millis(1)),
            );
        }
        if now.duration_since(polled) >= shared.limits.poll {
            polled = now;
            drop(owed);
            if let Some(rss) = resident(shared).filter(|rss| *rss > shared.limits.memory)
                && !memory_told
            {
                memory_told = true;
                deliver(shared, Event::Memory(rss), 0);
            }
            owed = lock(&shared.sent);
            continue;
        }
        owed = shared
            .watch
            .wait_timeout(owed, wait)
            .map_or_else(|poisoned| poisoned.into_inner().0, |(owed, _)| owed);
        // The wait it asked for is the one it got only on a machine that runs it: a stalled machine does not, and the
        // JS host does not either. The overshoot is therefore the machine's, not the host's silence, and does not count
        // toward the hang (flakes-10: one stall ended every JS host at once, past the 730 ms margin the row runs on).
        // A host that hangs wakes this thread on time.
        let woken = Instant::now();
        if let Some(late) = woken.checked_duration_since(now + wait) {
            owed.progress += late;
        }
    }
}

/// The resident set of the child, in bytes.
fn resident(shared: &Shared) -> Option<u64> {
    // Once reaped, its ID may name another process.
    lock(&shared.process).as_ref()?;
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string(format!("/proc/{}/status", shared.pid)).ok()?;
        let line = status.lines().find(|line| line.starts_with("VmRSS:"))?;
        let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
        Some(kib * 1024)
    }
    #[cfg(target_os = "macos")]
    {
        // SAFETY: `proc_pidinfo` writes at most the size given into `info`, a plain struct.
        unsafe {
            let mut info: libc::proc_taskinfo = std::mem::zeroed();
            let size = std::mem::size_of::<libc::proc_taskinfo>() as libc::c_int;
            let wrote = libc::proc_pidinfo(
                shared.pid as libc::c_int,
                libc::PROC_PIDTASKINFO,
                0,
                std::ptr::from_mut(&mut info).cast(),
                size,
            );
            (wrote == size).then_some(info.pti_resident_size)
        }
    }
    #[cfg(windows)]
    {
        lock(&shared.process)
            .as_ref()
            .and_then(mcode_util::win::process_resident)
            .map(|bytes| bytes as u64)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = shared;
        None
    }
}
