// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Clean stops of the command (`docs/ux-contract.md` § 5.2): SIGINT and SIGTERM ask the
//! work to stop at its next check (C-4, C-7); a second signal while the first is handled
//! ends the process at once, with no message (C-5).

use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use signal_hook::consts::{SIGINT, SIGTERM};
use signal_hook::flag;

/// Why the command stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    /// SIGINT, `Ctrl-C`.
    Interrupt,
    /// SIGTERM.
    Terminate,
}

impl Reason {
    /// The exit status (C-7).
    pub(crate) fn status(self) -> u8 {
        match self {
            Self::Interrupt => 130,
            Self::Terminate => 143,
        }
    }

    /// The reason in the stop document (§ 5.4).
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Interrupt => "interrupt",
            Self::Terminate => "terminate",
        }
    }
}

/// The signal that came, as its exit status; 0 for none.
static SIGNAL: OnceLock<Arc<AtomicUsize>> = OnceLock::new();

/// Handles SIGINT and SIGTERM from now on. Without it, they end the process (a hard
/// stop).
///
/// # Errors
///
/// A handler cannot be installed.
pub(crate) fn handle() -> std::io::Result<()> {
    let signal = SIGNAL.get_or_init(|| Arc::new(AtomicUsize::new(0)));
    let any = Arc::new(AtomicBool::new(false));
    for (sig, reason) in [(SIGINT, Reason::Interrupt), (SIGTERM, Reason::Terminate)] {
        let status = i32::from(reason.status());
        // Registered first, so it sees the flag as the earlier signal left it.
        flag::register_conditional_shutdown(sig, status, Arc::clone(&any))?;
        flag::register(sig, Arc::clone(&any))?;
        flag::register_usize(sig, Arc::clone(signal), usize::from(reason.status()))?;
    }
    Ok(())
}

/// The signal that asked to stop, if one did.
pub(crate) fn requested() -> Option<Reason> {
    match SIGNAL.get()?.load(Ordering::Relaxed) {
        130 => Some(Reason::Interrupt),
        143 => Some(Reason::Terminate),
        _ => None,
    }
}
