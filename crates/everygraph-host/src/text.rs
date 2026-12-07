// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Text for people (`docs/ux-contract.md` § 2), as both surfaces print it: the rendering
//! of a stream, symbols and their ASCII forms, numbers, sizes, times and dates (§ 2.6),
//! and the facts of a run in the words their entry gives them. Pure: what a stream is (a
//! terminal, its locale) is the caller's to find out.

use everygraph_engine::planner::rounded;
use everygraph_kernels::result::{Fact, FactSpec};

/// How one stream is rendered (§ 2.2), chosen per stream (S-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    /// Unicode symbols, or their ASCII forms.
    pub unicode: bool,
    /// Colour instructions (S-7).
    pub colour: bool,
    /// The stream is a terminal: tables are aligned, not tab-separated (§ 5.3).
    pub terminal: bool,
    /// Progress in the piped form: no bars, one line per finished phase (§ 4.5, S-10).
    pub piped: bool,
}

impl Style {
    /// The `plain` rendering: Unicode, no colour, aligned, with bars. Python's, which
    /// prints the same text on any stream.
    pub const PLAIN: Self = Self {
        unicode: true,
        colour: false,
        terminal: true,
        piped: false,
    };

    /// The `piped` rendering: ASCII, no colour, tab-separated, no bars.
    pub const PIPED: Self = Self {
        unicode: false,
        colour: false,
        terminal: false,
        piped: true,
    };

    /// The style of progress lines: the piped form, in ASCII, with `--progress=plain`
    /// (S-10).
    pub fn progress(self, plain: bool) -> Self {
        if plain {
            Self {
                unicode: false,
                piped: true,
                ..self
            }
        } else {
            self
        }
    }

    fn pick(self, unicode: &'static str, ascii: &'static str) -> &'static str {
        if self.unicode { unicode } else { ascii }
    }

    /// `·`, separating facts on one line, with its spaces.
    pub fn dot(self) -> &'static str {
        self.pick(" · ", " | ")
    }

    /// `→`.
    pub fn arrow(self) -> &'static str {
        self.pick("→", "->")
    }

    /// `—`, joining a statement to its reason.
    pub fn dash(self) -> &'static str {
        self.pick("—", "-")
    }

    /// `…`.
    pub fn ellipsis(self) -> &'static str {
        self.pick("…", "...")
    }

    /// `✓`, green.
    pub fn ok(self) -> String {
        self.paint("32", self.pick("✓", "ok"))
    }

    /// `✗`, red.
    pub fn error(self) -> String {
        self.paint("31", self.pick("✗", "error:"))
    }

    /// `!`, yellow.
    pub fn warning(self) -> String {
        self.paint("33", self.pick("!", "warning:"))
    }

    /// `text` in bold.
    pub fn bold(self, text: &str) -> String {
        self.paint("1", text)
    }

    /// `text` dim.
    pub fn dim(self, text: &str) -> String {
        self.paint("2", text)
    }

    fn paint(self, code: &str, text: &str) -> String {
        if self.colour {
            format!("\u{1b}[{code}m{text}\u{1b}[0m")
        } else {
            text.to_owned()
        }
    }

    /// `text` with the symbols of § 2.3 in their ASCII forms when the stream is not
    /// Unicode.
    pub fn symbols(self, text: &str) -> String {
        if self.unicode {
            return text.to_owned();
        }
        [
            ("—", "-"),
            ("·", "|"),
            ("→", "->"),
            ("…", "..."),
            ("×", "x"),
            ("≤", "<="),
        ]
        .into_iter()
        .fold(text.to_owned(), |t, (from, to)| t.replace(from, to))
    }

    /// The line of a finished phase (§ 4.2, § 4.5).
    pub fn phase_done(self, name: &str, detail: &str, seconds: f64) -> String {
        self.phase_line(name, detail, &duration(seconds))
    }

    /// The line of a phase whose result already exists (G-3).
    pub fn phase_kept(self, name: &str, detail: &str) -> String {
        self.phase_line(name, detail, "kept")
    }

    fn phase_line(self, name: &str, detail: &str, time: &str) -> String {
        if self.piped {
            let width = 45_usize.saturating_sub(detail.chars().count());
            format!("  {name:<13}{detail}{time:>width$}")
        } else {
            let bar = self.dim(&self.pick("█", "#").repeat(16));
            format!("  {name:<13}{bar}  {detail:<32}{time:>13}")
        }
    }
}

/// A count with thousands separators: `1,830,397,917`.
pub fn count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `n` and its noun, singular for one: `1 self-loop`, `4,201 self-loops`.
pub fn counted(n: u64, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{} {many}", count(n))
    }
}

/// An estimated count in a label-and-value line: three significant digits and a suffix
/// (`212 M`), the figure rounded before its suffix is chosen, so 999,960 is `1.00 M`.
pub fn rough_count(n: u64) -> String {
    const SUFFIXES: [(u128, &str); 3] = [(1_000, "k"), (1_000_000, " M"), (1_000_000_000, " B")];
    if n < 1000 {
        return n.to_string();
    }
    let n = u128::from(n);
    let at = |step: u128| (n + step / 2) / step;
    let mut i = 0;
    while i < SUFFIXES.len() - 1 && at(SUFFIXES[i].0) >= 1000 {
        i += 1;
    }
    let (scale, suffix) = SUFFIXES[i];
    let hundredths = at(scale / 100);
    let tenths = at(scale / 10);
    if hundredths < 1000 {
        format!("{}.{:02}{suffix}", hundredths / 100, hundredths % 100)
    } else if tenths < 1000 {
        format!("{}.{}{suffix}", tenths / 10, tenths % 10)
    } else {
        format!("{}{suffix}", at(scale))
    }
}

const UNITS: [&str; 5] = ["B", "kB", "MB", "GB", "TB"];

/// `bytes` in the smallest unit whose figure, rounded half up at its last digit, stays
/// below 1000: with one decimal below `decimal_below`, whole below `whole_below`, then
/// in tens. The figure is rounded before its unit is chosen, so 999.96 MB prints
/// `1.0 GB`, not `1000 MB`. The last unit takes any figure.
fn scaled(bytes: u64, decimal_below: u128, whole_below: u128) -> String {
    let bytes = u128::from(bytes);
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let at = |step: u128| (bytes + step / 2) / step;
    let mut scale = 1000;
    for (unit, name) in UNITS.iter().enumerate().skip(1) {
        let last = unit == UNITS.len() - 1;
        let tenths = at(scale / 10);
        if tenths < decimal_below * 10 {
            return format!("{}.{} {name}", tenths / 10, tenths % 10);
        }
        let whole = at(scale);
        if whole < whole_below {
            return format!("{whole} {name}");
        }
        let tens = at(scale * 10) * 10;
        if tens < 1000 {
            return format!("{tens} {name}");
        }
        if last {
            return format!("{whole} {name}");
        }
        scale *= 1000;
    }
    unreachable!("the last unit takes any figure")
}

/// An exact size or a budget: powers of 10, one decimal below 100 (§ 2.6).
#[must_use]
pub fn size(bytes: u64) -> String {
    scaled(bytes, 100, 1000)
}

/// An estimate or what the machine reports: two significant digits (§ 2.6): `9.9 MB`,
/// `61 GB`, `610 MB`.
#[must_use]
pub fn rough_size(bytes: u64) -> String {
    scaled(bytes, 10, 100)
}

/// A duration (§ 2.6): `ms` below 1 s, whole seconds below 1 min, then `M min S s` and
/// `H h M min`, zero parts left out.
#[must_use]
pub fn duration(seconds: f64) -> String {
    if seconds < 1.0 {
        let ms = seconds * 1000.0;
        return if ms < 10.0 {
            format!("{ms:.1} ms")
        } else {
            format!("{ms:.0} ms")
        };
    }
    // A duration is finite and far below 2^53 seconds.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "rounded"
    )]
    let whole = seconds.round().max(0.0) as u64;
    let (h, m, s) = (whole / 3600, whole / 60 % 60, whole % 60);
    match (h, m, s) {
        (0, 0, s) => format!("{s} s"),
        (0, m, 0) => format!("{m} min"),
        (0, m, s) => format!("{m} min {s} s"),
        (h, 0, _) => format!("{h} h"),
        (h, m, _) => format!("{h} h {m} min"),
    }
}

/// A positive figure with no more digits than it needs to be read: whole from 10, one
/// decimal from 0.1, two significant digits below.
#[must_use]
pub fn figure(x: f64) -> String {
    if x >= 10.0 {
        return format!("{x:.0}");
    }
    if x >= 0.1 {
        return format!("{x:.1}");
    }
    let (mut decimals, mut scaled) = (1, x * 10.0);
    while scaled < 10.0 && scaled > 0.0 && decimals < 12 {
        scaled *= 10.0;
        decimals += 1;
    }
    format!("{x:.decimals$}")
}

/// An age, in its largest unit only: `6 min ago`, `3 days ago` (§ 2.6).
pub fn age(seconds: u64) -> String {
    let (n, one, many) = match seconds {
        s if s < 60 => return "just now".to_owned(),
        s if s < 3600 => (s / 60, "min", "min"),
        s if s < 86_400 => (s / 3600, "h", "h"),
        s => (s / 86_400, "day", "days"),
    };
    format!("{n} {} ago", if n == 1 { one } else { many })
}

/// The date of `ns` nanoseconds after 1970-01-01 UTC, as `2026-11-24` (ISO 8601).
pub fn date(ns: i64) -> String {
    let days = ns.div_euclid(86_400_000_000_000);
    // Howard Hinnant's `civil_from_days`.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The instant `ns` nanoseconds after 1970-01-01 UTC, to the second:
/// `2026-11-24T10:41:07Z`.
pub fn timestamp(ns: i64) -> String {
    let second = ns.div_euclid(1_000_000_000).rem_euclid(86_400);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        date(ns),
        second / 3600,
        second / 60 % 60,
        second % 60
    )
}

/// For ratios and sizes in text, where exactness is not asked.
pub fn to_f64(x: u64) -> f64 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a printed figure of a few digits"
    )]
    let x = x as f64;
    x
}

/// `8GB`, `512MB`, `1.5GB`, `6G`, `256MiB`, or bytes: powers of 10 for `kB`, `MB`,
/// `GB`, `TB` (§ 2.6) and of 2 for the `i` forms.
pub fn parse_size(text: &str) -> Option<u64> {
    let text = text.trim();
    let at = text
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(at);
    let number: f64 = number.parse().ok()?;
    let scale: f64 = match unit.trim().to_ascii_lowercase().as_str() {
        "" | "b" => 1.0,
        "k" | "kb" => 1e3,
        "m" | "mb" => 1e6,
        "g" | "gb" => 1e9,
        "t" | "tb" => 1e12,
        "kib" => 1024.0,
        "mib" => 1024.0 * 1024.0,
        "gib" => 1024.0 * 1024.0 * 1024.0,
        "tib" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    let bytes = (number * scale).round();
    // Finite, non-negative and below 2^63: exact enough for a budget.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked range"
    )]
    (bytes.is_finite() && (0.0..9.2e18).contains(&bytes)).then_some(bytes as u64)
}

/// A budget as it can be typed, rounded up as P-14 says
/// (`everygraph_engine::planner::rounded`): `6GB`, `1.5GB`, `300MB`, `2.9MB`, `64B`.
pub fn typed(bytes: u64) -> String {
    let up = rounded(bytes);
    if up < 100_000_000 {
        let (scale, unit) = match up {
            u if u < 1000 => (1, "B"),
            u if u < 1_000_000 => (1000, "kB"),
            _ => (1_000_000, "MB"),
        };
        let decimals = if scale == 1 || up / scale >= 10 { 0 } else { 1 };
        return format!("{:.decimals$}{unit}", to_f64(up) / to_f64(scale));
    }
    if up.is_multiple_of(1_000_000_000) {
        format!("{}GB", up / 1_000_000_000)
    } else if up >= 1_000_000_000 {
        format!("{:.1}GB", to_f64(up) / 1e9)
    } else {
        format!("{}MB", up / 1_000_000)
    }
}

/// `bytes` as a count of items of `each` bytes says it: `8 bytes`, `4.2 MB`.
pub(crate) fn each(bytes: u64) -> String {
    match bytes {
        1 => "1 byte".to_owned(),
        b if b < 1000 => format!("{b} bytes"),
        b => size(b),
    }
}

/// A figure that is one count times a size: `16 × 4.2 MB`.
pub(crate) fn times(count_of: u64, each_bytes: u64) -> String {
    format!("{} × {}", count(count_of), each(each_bytes))
}

/// The most columns of the detail of a phase line: `  NAME  BAR  DETAIL  TIME`, a name
/// of 13 columns, a bar of 16 and a time of 11, then fits 80 (`docs/ux-contract.md` W-1).
pub const PHASE_DETAIL: usize = 32;

/// Fact `fact` in the words of `spec`, its count with thousands separators.
#[must_use]
pub fn phrase(spec: &FactSpec, fact: Fact) -> Option<String> {
    let (one, many) = spec.phrase?;
    let (n, text) = match fact {
        Fact::Count(n) => (n, count(n)),
        Fact::Real(x) => (2, x.to_string()),
        Fact::Bool(_) => return None,
    };
    Some(if n == 1 { one } else { many }.replace("{}", &text))
}

/// The detail of a phase line: the facts that have a phrase, in the order the entry
/// declares them, joined by `dot`, as many as fit in [`PHASE_DETAIL`] columns.
pub fn phase_detail<'a>(
    facts: impl IntoIterator<Item = (&'a FactSpec, Fact)>,
    dot: &str,
) -> String {
    let mut out = String::new();
    for text in facts.into_iter().filter_map(|(f, v)| phrase(f, v)) {
        let dot = if out.is_empty() { "" } else { dot };
        if out.chars().count() + dot.chars().count() + text.chars().count() > PHASE_DETAIL {
            break;
        }
        out.push_str(dot);
        out.push_str(&text);
    }
    out
}

/// `text` with control characters escaped, so that a name read from a file cannot
/// move the cursor or change the colours of the terminal.
pub fn printable(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            let escaped: Vec<char> = if c.is_control() {
                c.escape_default().collect()
            } else {
                vec![c]
            };
            escaped
        })
        .collect()
}

/// `text` broken at spaces into lines of at most `width` columns (W-1), the first
/// starting after `first`, the others indented by `indent` spaces. A figure keeps its
/// unit on its line: `8.5 MB` is never broken.
#[must_use]
pub fn wrap(first: &str, indent: usize, text: &str, width: usize) -> String {
    pack(first, indent, &words(text), width)
}

/// [`wrap`], broken between clauses, after a `,` or a `;`, when each clause fits a
/// line, so that a line ends where a reader pauses (E16 to E19 of
/// `design/preview/explain.md`); otherwise broken between words, as [`wrap`].
#[must_use]
pub fn wrap_clauses(first: &str, indent: usize, text: &str, width: usize) -> String {
    let words = words(text);
    let clauses: Vec<String> = words
        .split_inclusive(|w| w.ends_with([',', ';']))
        .map(|clause| clause.join(" "))
        .collect();
    let room = width.saturating_sub(indent.max(first.chars().count()));
    if clauses.iter().all(|c| c.chars().count() <= room) {
        pack(first, indent, &clauses, width)
    } else {
        pack(first, indent, &words, width)
    }
}

/// The words of `text`, a figure with its unit as one word.
fn words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for word in text.split(' ') {
        match words.last_mut() {
            Some(figure) if figure.ends_with(|c: char| c.is_ascii_digit()) && is_unit(word) => {
                figure.push(' ');
                figure.push_str(word);
            }
            _ => words.push(word.to_owned()),
        }
    }
    words
}

/// `parts` joined by spaces in lines of at most `width` columns, as [`wrap`] says; a
/// part longer than a line has a line of its own.
fn pack(first: &str, indent: usize, parts: &[String], width: usize) -> String {
    let mut out = first.to_owned();
    let mut column = first.chars().count();
    let mut on_line = false;
    for part in parts {
        let len = part.chars().count();
        if on_line && column + 1 + len > width {
            out.push('\n');
            out.push_str(&" ".repeat(indent));
            column = indent;
            on_line = false;
        }
        if on_line {
            out.push(' ');
            column += 1;
        }
        out.push_str(part);
        column += len;
        on_line = true;
    }
    out
}

/// Whether `word` is a unit of § 2.6 (`MB`, `GB/s`, `min`, `M`), maybe followed by
/// punctuation.
fn is_unit(word: &str) -> bool {
    let word = word.trim_end_matches(|c: char| c.is_ascii_punctuation() && c != '/');
    let word = word.strip_suffix("/s").unwrap_or(word);
    UNITS.contains(&word) || ["k", "M", "ms", "s", "min", "h"].contains(&word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_examples_of_the_contract() {
        assert_eq!(count(1_830_397_917), "1,830,397,917");
        assert_eq!(count(999), "999");
        assert_eq!(count(0), "0");
        assert_eq!(size(28), "28 B");
        assert_eq!(size(38_200_000_000), "38.2 GB");
        assert_eq!(size(8_000_000_000), "8.0 GB");
        assert_eq!(size(156_475_392), "156 MB");
        assert_eq!(rough_size(61_000_000_000), "61 GB");
        assert_eq!(rough_size(1_400_000_000_000), "1.4 TB");
        assert_eq!(rough_size(512), "512 B");
        assert_eq!(age(6 * 60 + 5), "6 min ago");
        assert_eq!(age(3 * 86_400 + 7), "3 days ago");
        assert_eq!(age(86_400), "1 day ago");
        assert_eq!(counted(1, "self-loop", "self-loops"), "1 self-loop");
        assert_eq!(counted(4201, "self-loop", "self-loops"), "4,201 self-loops");
        assert_eq!(rough_count(212_400_000), "212 M");
        assert_eq!(rough_count(45_400_000), "45.4 M");
    }

    #[test]
    fn dates_are_iso_and_utc() {
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(-1), "1969-12-31");
        // 2026-11-24T23:59:59Z.
        assert_eq!(date(1_795_564_799_000_000_000), "2026-11-24");
        assert_eq!(date(951_782_400_000_000_000), "2000-02-29");
        assert_eq!(timestamp(1_795_564_799_000_000_000), "2026-11-24T23:59:59Z");
        assert_eq!(timestamp(-1), "1969-12-31T23:59:59Z");
    }

    #[test]
    fn sizes_are_read_as_the_contract_writes_them() {
        assert_eq!(parse_size("8GB"), Some(8_000_000_000));
        assert_eq!(parse_size("1.5GB"), Some(1_500_000_000));
        assert_eq!(parse_size("512MB"), Some(512_000_000));
        assert_eq!(parse_size("256MiB"), Some(256 << 20));
        assert_eq!(parse_size("6G"), Some(6_000_000_000));
        assert_eq!(parse_size("100"), Some(100));
        assert_eq!(parse_size(" 2 TiB "), Some(2 << 40));
        assert_eq!(parse_size("GB"), None);
        assert_eq!(parse_size("8 parsecs"), None);
    }

    #[test]
    fn budgets_are_rounded_up_to_a_value_that_can_be_typed() {
        assert_eq!(typed(5_598_053_768), "6GB");
        assert_eq!(typed(1_200_000_000), "1.5GB");
        assert_eq!(typed(230_000_000), "300MB");
        assert_eq!(typed(4_000_000_000), "4GB");
        assert_eq!(typed(1_200_000_001), "1.5GB");
        assert_eq!(typed(100_000_001), "200MB");
        assert_eq!(typed(99_000_001), "100MB");
        assert_eq!(typed(2_860_001), "2.9MB");
        assert_eq!(typed(1_501), "1.6kB");
        assert_eq!(typed(64), "64B");
        assert_eq!(typed(0), "1B");
    }

    #[test]
    fn text_is_escaped_and_wrapped() {
        assert_eq!(printable("a\u{1b}[31mb\u{9b}é"), "a\\u{1b}[31mb\\u{9b}é");
        let long = "word ".repeat(30);
        let wrapped = wrap("  label     ", 12, long.trim(), 80);
        assert!(wrapped.lines().all(|l| l.chars().count() <= 80));
        assert!(wrapped.starts_with("  label     word word"));
        assert!(
            wrapped
                .lines()
                .skip(1)
                .all(|l| l.starts_with("            word"))
        );
        let refusal = "it needs 8.5 MB, 1.9 GB/s and 1 min 41 s.";
        for width in 1..=refusal.len() + 2 {
            let wrapped = wrap("", 0, refusal, width);
            for unit in ["8.5 MB,", "1.9 GB/s", "1 min", "41 s."] {
                assert!(wrapped.contains(unit), "{wrapped:?} at {width}");
            }
        }
    }

    #[test]
    fn plain_progress_has_no_bar_and_no_unicode() {
        let terminal = Style {
            unicode: true,
            colour: true,
            terminal: true,
            piped: false,
        };
        let line = terminal.phase_done("identifiers", "212,418,907 addresses", 38.0);
        assert!(line.contains('█'));
        let plain = terminal.progress(true);
        let line = plain.phase_done("reading", "1,830,402,118 rows", 101.0);
        assert_eq!(
            line,
            "  reading      1,830,402,118 rows                 1 min 41 s"
        );
        assert!(line.is_ascii());
        assert_eq!(plain.dot(), " | ");
        let unchanged = terminal.progress(false);
        assert!(unchanged.unicode && !unchanged.piped);
    }

    #[test]
    fn phase_lines_keep_their_columns() {
        let piped = Style {
            unicode: false,
            colour: false,
            terminal: false,
            piped: true,
        };
        let line = piped.phase_done("reading", "1,830,402,118 rows", 101.0);
        assert_eq!(line.len(), 60);
        let terminal = Style {
            piped: false,
            ..piped
        };
        let line = terminal.phase_done("identifiers", "212,418,907 addresses", 38.0);
        assert_eq!(line.len(), 78);
        assert!(line.ends_with("38 s"));
    }
}
