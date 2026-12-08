// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Progress lines on standard error (`docs/ux-contract.md` § 4): one line per finished
//! phase, with a full bar on a terminal and without one in the piped form, which
//! `TERM=dumb` and `--progress=plain` also give (S-10). Nothing is redrawn.

use std::io::{self, Write};
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use everygraph_host::render::{Event, MadeReport, Surface, render};
use everygraph_ingest::build::{BuildPhase, Progress};

use crate::render::{Style, WIDTH, counted};

/// An operation estimated to take at least this long prints its plan and progress
/// (P-3, `T_PLAN`; placeholder). Without an estimate, a phase that took this long
/// prints its line.
pub(crate) const LONG_SECONDS: f64 = 5.0;

/// The first line of the result block (G-11), on standard error: `✓`, the name of the
/// file made, `facts`, and the time.
pub(crate) fn made(path: &Path, facts: &[String], seconds: f64) {
    let made = MadeReport {
        name: path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
        facts: facts.to_vec(),
        seconds,
        ..MadeReport::default()
    };
    print(crate::render::stderr(), Event::Made(&made));
}

/// Prints the text of `event` on standard error, in `style`.
pub(crate) fn print(style: Style, event: Event<'_>) {
    let text = render(&[event], Surface::Command, style, WIDTH);
    let _ = io::stderr().write_all(text.as_bytes());
}

/// The phase lines of one operation.
#[derive(Debug)]
pub(crate) struct Lines {
    style: Style,
    started: Mutex<Option<(&'static str, Instant)>>,
    /// The running phase, its count when known, and how much of it is done.
    running: Mutex<Option<(&'static str, Option<u64>, u64)>>,
}

impl Lines {
    pub(crate) fn new(style: Style) -> Self {
        Self {
            style,
            started: Mutex::new(None),
            running: Mutex::new(None),
        }
    }

    /// Phase `name` begins.
    pub(crate) fn start(&self, name: &'static str) {
        *self.started.lock().unwrap_or_else(PoisonError::into_inner) = Some((name, Instant::now()));
    }

    /// The phase that began and has not ended, and the part of it done, when its count
    /// is known.
    pub(crate) fn running(&self) -> Option<(&'static str, Option<f64>)> {
        let running = *self.running.lock().unwrap_or_else(PoisonError::into_inner);
        running.map(|(name, total, done)| {
            let fraction = total
                .filter(|&t| t > 0)
                .map(|t| (crate::render::to_f64(done) / crate::render::to_f64(t)).min(1.0));
            (name, fraction)
        })
    }

    /// Phase `name` ended with `detail`: prints its line, and returns its time in
    /// seconds.
    pub(crate) fn done(&self, name: &'static str, detail: &str) -> f64 {
        let seconds = self.seconds(name);
        self.line(name, detail, Some(seconds));
        seconds
    }

    /// The line of phase `name`: done in `seconds`, or kept.
    fn line(&self, name: &str, detail: &str, seconds: Option<f64>) {
        let event = Event::Phase {
            name,
            detail,
            seconds,
        };
        print(self.style, event);
    }

    /// Phase `name` ended with `detail`: prints its line if it was long (P-3), and
    /// returns its time in seconds.
    pub(crate) fn done_if_long(&self, name: &'static str, detail: &str) -> f64 {
        let seconds = self.seconds(name);
        if seconds >= LONG_SECONDS {
            self.line(name, detail, Some(seconds));
        }
        seconds
    }

    /// Phase `name` was not run: its result exists (G-3).
    pub(crate) fn kept(&self, name: &'static str, detail: &str) {
        self.line(name, detail, None);
    }

    /// The time since phase `name` began, and its end.
    pub(crate) fn seconds(&self, name: &'static str) -> f64 {
        self.started
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
            .filter(|b| b.0 == name)
            .map_or(0.0, |b| b.1.elapsed().as_secs_f64())
    }
}

impl Progress for Lines {
    fn begin(&self, phase: BuildPhase, total: Option<u64>) {
        *self.running.lock().unwrap_or_else(PoisonError::into_inner) =
            Some((phase.name(), total, 0));
        self.start(phase.name());
    }

    fn advance(&self, _phase: BuildPhase, done: u64) {
        if let Some(running) = self
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
        {
            running.2 += done;
        }
    }

    fn stopped(&self) -> bool {
        crate::stop::requested().is_some()
    }

    fn end(&self, phase: BuildPhase, done: u64) {
        *self.running.lock().unwrap_or_else(PoisonError::into_inner) = None;
        let detail = match phase {
            BuildPhase::Reading => counted(done, "row", "rows"),
            BuildPhase::Identifiers => counted(done, "identifier", "identifiers"),
            BuildPhase::Building => counted(done, "part", "parts"),
            BuildPhase::Checking => format!("{} verified", counted(done, "section", "sections")),
        };
        self.done(phase.name(), &detail);
    }
}
