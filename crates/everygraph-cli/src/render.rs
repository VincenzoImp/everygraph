// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The rendering of the command's two streams (`docs/ux-contract.md` § 2.2), found from
//! the terminal and the environment; the text itself is `everygraph_host::text` and
//! `everygraph_host::render`.

use std::io::IsTerminal;

pub(crate) use everygraph_host::text::*;

/// The rendering of standard output.
pub(crate) fn stdout() -> Style {
    of(std::io::stdout().is_terminal())
}

/// The rendering of standard error.
pub(crate) fn stderr() -> Style {
    of(std::io::stderr().is_terminal())
}

/// A terminal shows Unicode when its locale is UTF-8, and colour unless `NO_COLOR` or
/// `TERM=dumb`; `TERM=dumb` also turns progress into the piped form (S-10).
fn of(terminal: bool) -> Style {
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    let dumb = var("TERM") == "dumb";
    let locale = [var("LC_ALL"), var("LC_CTYPE"), var("LANG")]
        .into_iter()
        .find(|v| !v.is_empty())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let utf8 = locale.contains("utf-8") || locale.contains("utf8");
    Style {
        unicode: terminal && utf8,
        colour: terminal && !dumb && var("NO_COLOR").is_empty(),
        terminal,
        piped: !terminal || dumb,
    }
}

/// The width text is broken at (W-1).
pub(crate) const WIDTH: usize = 80;
