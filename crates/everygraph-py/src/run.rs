// SPDX-License-Identifier: Apache-2.0 OR MIT

//! How a long call runs (`docs/api-sketch.md` § 2.9): the engine works on a pool of its
//! own threads with the interpreter released, while the calling thread waits, hands
//! each progress event to the package on that thread, and asks Python every 100 ms
//! whether a signal has arrived.
//!
//! The engine has no cancellation yet (`Run::cancel` of § 4). So the first
//! `KeyboardInterrupt`, or an exception of the progress function, is held: the work
//! sees it through [`Events::stopped`] between its stages and drops its result, and the
//! exception is raised once the work has ended, so after its clean-up. Before it keeps
//! a result the work waits until this thread has taken every event it sent
//! ([`Progress::settle`]): a stop asked for in answer to an event is never late. A
//! second signal while one is held ends the process at once (`docs/ux-contract.md`
//! C-5), which C-1 makes safe: no file is ever half-written.

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use everygraph_core::par;
use everygraph_ingest::build::{BuildPhase, Progress};
use pyo3::exceptions::PyKeyboardInterrupt;
use pyo3::prelude::*;

use crate::error::Failure;

/// How often the waiting thread asks Python for signals.
const TICK: Duration = Duration::from_millis(100);

/// The exit status of a process ended by a second `Ctrl-C` (128 + SIGINT).
const HARD_STOP: i32 = 130;

/// One progress event of the engine.
#[derive(Clone, Debug)]
pub(crate) enum Event {
    /// The headline and summary of a read's input, as text (`docs/ux-contract.md` § 3.4),
    /// and whether the read continues one that stopped, whose plan block is not printed
    /// again (§ 5.4): printed with `progress=True`, never sent to a progress function.
    Input(String, bool),
    /// The plan document of the run, admitted or refused (`docs/ux-contract.md` G-16).
    Plan(String),
    /// A phase starts; its count, when known.
    Begin(&'static str, Option<u64>),
    /// More of a phase's count is done.
    Advance(&'static str, u64),
    /// A phase ended, having made this many of its unit.
    End(&'static str, u64),
    /// A phase is served by a kept result.
    Kept(&'static str),
}

/// What the engine sends to the calling thread.
#[derive(Debug)]
enum Message {
    /// An event, and the seconds since the start.
    Event(Event, f64),
    /// Answered once every message before it is taken ([`Progress::settle`]).
    Settle(SyncSender<()>),
}

/// Where the engine sends its events, from any thread.
#[derive(Debug)]
pub(crate) struct Events {
    to: Sender<Message>,
    start: Instant,
    stop: Arc<AtomicBool>,
}

impl Events {
    pub(crate) fn send(&self, event: Event) {
        let t = self.start.elapsed().as_secs_f64();
        let _ = self.to.send(Message::Event(event, t));
    }

    /// Whether the caller asked to stop: the work drops its result.
    pub(crate) fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

impl Progress for Events {
    fn begin(&self, phase: BuildPhase, total: Option<u64>) {
        self.send(Event::Begin(phase.name(), total));
    }

    fn advance(&self, phase: BuildPhase, done: u64) {
        self.send(Event::Advance(phase.name(), done));
    }

    fn end(&self, phase: BuildPhase, made: u64) {
        self.send(Event::End(phase.name(), made));
    }

    fn stopped(&self) -> bool {
        Events::stopped(self)
    }

    fn settle(&self) {
        let (answer, answered) = mpsc::sync_channel(1);
        if self.to.send(Message::Settle(answer)).is_ok() {
            // An error means the calling thread dropped the question: it is past it.
            let _ = answered.recv();
        }
    }
}

/// What stops a call: the first exception, and how many signals came.
#[derive(Default)]
struct Stop {
    first: Option<PyErr>,
    signals: u32,
}

impl Stop {
    /// Takes `e`, raised by the progress function: a `KeyboardInterrupt` there is a
    /// signal that came while it ran.
    fn raised(&mut self, py: Python<'_>, e: PyErr) {
        if e.is_instance_of::<PyKeyboardInterrupt>(py) {
            self.signal(e);
        } else {
            self.first.get_or_insert(e);
        }
    }

    /// Takes a signal, if one came.
    fn signals(&mut self, py: Python<'_>) {
        if let Err(e) = py.check_signals() {
            self.signal(e);
        }
    }

    /// Takes the exception of a signal; a second signal ends the process at once.
    fn signal(&mut self, e: PyErr) {
        self.signals += 1;
        if self.signals > 1 {
            std::process::exit(HARD_STOP);
        }
        self.first.get_or_insert(e);
    }
}

/// Runs `work` on a pool of `threads` threads. `on_event(kind, phase, value, t, peak)`
/// is called on this thread for each event, `kind` being `input` (with the summary's
/// text in place of the phase), `plan` (with the plan document), `begin`, `advance`,
/// `end` or `kept`, `value` the count (or `None`), `t` the seconds since the start,
/// `peak` what `peak` gives: the most bytes the work's budget has held.
///
/// # Errors
///
/// `KeyboardInterrupt` or the exception of `on_event`, after the work has ended; an
/// engine error if the threads cannot be started.
pub(crate) fn run<T: Send>(
    py: Python<'_>,
    threads: NonZeroUsize,
    peak: impl Fn() -> u64,
    on_event: &Bound<'_, PyAny>,
    work: impl FnOnce(&Events) -> T + Send,
) -> PyResult<T> {
    let (tx, rx) = mpsc::channel();
    let rx = Mutex::new(rx);
    let recv = || {
        rx.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .recv_timeout(TICK)
    };
    let stopping = Arc::new(AtomicBool::new(false));
    let events = Events {
        to: tx,
        start: Instant::now(),
        stop: Arc::clone(&stopping),
    };
    let mut stop = Stop::default();
    let outcome = std::thread::scope(|s| {
        let worker = s.spawn(move || {
            let events = events;
            par::with_threads(threads, || work(&events))
        });
        loop {
            let answer = match py.detach(recv) {
                Ok(Message::Event(event, t)) => {
                    if stop.first.is_none() {
                        let (kind, phase, value) = match &event {
                            Event::Input(text, continuing) => {
                                ("input", text.as_str(), Some(u64::from(*continuing)))
                            }
                            Event::Plan(document) => ("plan", document.as_str(), None),
                            Event::Begin(p, total) => ("begin", *p, *total),
                            Event::Advance(p, done) => ("advance", *p, Some(*done)),
                            Event::End(p, made) => ("end", *p, Some(*made)),
                            Event::Kept(p) => ("kept", *p, None),
                        };
                        if let Err(e) = on_event.call1((kind, phase, value, t, peak())) {
                            stop.raised(py, e);
                        }
                    }
                    None
                }
                Ok(Message::Settle(answer)) => Some(answer),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            };
            stop.signals(py);
            stopping.store(stop.first.is_some(), Ordering::Relaxed);
            if let Some(answer) = answer {
                let _ = answer.send(());
            }
        }
        py.detach(|| worker.join())
    });
    // A signal that came after the last check is taken here, not later in the caller's
    // own code.
    stop.signals(py);
    if let Some(e) = stop.first {
        return Err(e);
    }
    match outcome {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(e)) => Err(Failure::new("EverygraphError")
            .text("message", format!("Cannot start the threads: {e}."))
            .into_err(py)),
        Err(panic) => std::panic::resume_unwind(panic),
    }
}
