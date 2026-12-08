// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Times: a number since the epoch, or ISO 8601, to microseconds since
//! 1970-01-01T00:00:00Z.

use super::parse::decimal;
use super::{ProblemKind, TimeUnit};

/// Parses a time field.
pub(super) fn parse(b: &[u8], unit: TimeUnit) -> Result<i64, ProblemKind> {
    if b.is_empty() {
        return Err(ProblemKind::Empty);
    }
    let numeric = b
        .strip_prefix(b"-")
        .unwrap_or(b)
        .iter()
        .all(|&c| c.is_ascii_digit() || c == b'.');
    if numeric { epoch(b, unit) } else { iso(b) }
}

fn epoch(b: &[u8], unit: TimeUnit) -> Result<i64, ProblemKind> {
    let (negative, digits) = match b.strip_prefix(b"-") {
        Some(rest) => (true, rest),
        None => (false, b),
    };
    let (whole, fraction) = match digits.iter().position(|&c| c == b'.') {
        Some(k) => (&digits[..k], &digits[k + 1..]),
        None => (digits, &digits[digits.len()..]),
    };
    if whole.is_empty() || fraction.contains(&b'.') {
        return Err(ProblemKind::NotATime);
    }
    let (scale, places) = match unit {
        TimeUnit::Seconds => (1_000_000, 6),
        TimeUnit::Milliseconds => (1_000, 3),
        TimeUnit::Microseconds => (1, 0),
    };
    let whole = decimal(whole).map_err(|_| ProblemKind::TimeOutOfRange)?;
    // Digits beyond a microsecond are dropped.
    let mut part = 0_i64;
    for k in 0..places {
        let digit = fraction.get(k).map_or(0, |&c| c - b'0');
        part = part * 10 + i64::from(digit);
    }
    let micros = i64::try_from(whole)
        .ok()
        .and_then(|w| w.checked_mul(scale))
        .and_then(|w| w.checked_add(part))
        .ok_or(ProblemKind::TimeOutOfRange)?;
    Ok(if negative { -micros } else { micros })
}

/// `n` ASCII digits at the start of `b`.
fn digits(b: &[u8], n: usize) -> Option<i64> {
    let field = b.get(..n)?;
    field.iter().try_fold(0_i64, |acc, &c| {
        c.is_ascii_digit().then(|| acc * 10 + i64::from(c - b'0'))
    })
}

/// `YYYY-MM-DD`, optionally followed by `T` (or a space) and `hh:mm[:ss[.f…]]`, and then
/// optionally by `Z` or an offset `±hh[[:]mm]`. Without an offset the time is UTC.
fn iso(b: &[u8]) -> Result<i64, ProblemKind> {
    iso_parts(b).ok_or(ProblemKind::NotATime)
}

fn iso_parts(b: &[u8]) -> Option<i64> {
    let year = digits(b, 4)?;
    let month = digits(b.get(5..)?, 2)?;
    let day = digits(b.get(8..)?, 2)?;
    if b[4] != b'-' || b[7] != b'-' || !(1..=12).contains(&month) {
        return None;
    }
    if day < 1 || day > days_in_month(year, month) {
        return None;
    }
    let mut seconds = days_from_civil(year, month, day) * 86_400;
    let mut micros = 0;
    let mut rest = &b[10..];
    if let Some((&sep, time)) = rest.split_first() {
        if !matches!(sep, b'T' | b't' | b' ') {
            return None;
        }
        let hour = digits(time, 2)?;
        let minute = digits(time.get(3..)?, 2)?;
        if time[2] != b':' || hour > 23 || minute > 59 {
            return None;
        }
        rest = &time[5..];
        let mut second = 0;
        if rest.first() == Some(&b':') {
            second = digits(rest.get(1..)?, 2)?;
            if second > 60 {
                return None;
            }
            rest = &rest[3..];
            if let Some(fraction) = rest.strip_prefix(b".").or_else(|| rest.strip_prefix(b",")) {
                let n = fraction.iter().take_while(|c| c.is_ascii_digit()).count();
                if n == 0 {
                    return None;
                }
                for k in 0..6 {
                    micros = micros * 10
                        + fraction
                            .get(k)
                            .filter(|_| k < n)
                            .map_or(0, |&c| i64::from(c - b'0'));
                }
                rest = &fraction[n..];
            }
        }
        seconds += hour * 3600 + minute * 60 + second;
        seconds -= offset(rest)?;
    }
    Some(seconds * 1_000_000 + micros)
}

/// Seconds east of UTC of `Z`, `±hh`, `±hhmm` or `±hh:mm`; nothing means UTC.
fn offset(b: &[u8]) -> Option<i64> {
    let (sign, rest) = match b.split_first() {
        None => return Some(0),
        Some((b'Z' | b'z', [])) => return Some(0),
        Some((b'+', rest)) => (1, rest),
        Some((b'-', rest)) => (-1, rest),
        Some(_) => return None,
    };
    let hours = digits(rest, 2)?;
    let minutes = match &rest[2..] {
        [] => 0,
        [b':', m @ ..] | m if m.len() == 2 => digits(m, 2)?,
        _ => return None,
    };
    (hours <= 23 && minutes <= 59).then_some(sign * (hours * 3600 + minutes * 60))
}

const fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

const fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days from 1970-01-01 to a date of the proleptic Gregorian calendar (H. Hinnant,
/// "chrono-compatible low-level date algorithms").
const fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use TimeUnit::{Microseconds as Us, Milliseconds as Ms, Seconds as Sec};

    const S: i64 = 1_000_000;

    /// Fields with a known reading: numbers in each unit, with digits beyond a
    /// microsecond dropped, the ends of the range, and ISO forms the property below
    /// does not write (a leap second, a comma, seven digits, an offset of hours only),
    /// and the last days of short months.
    #[test]
    fn a_field_reads_as_its_microseconds_or_its_problem() {
        let iso = 1_709_377_475 * S;
        for (text, unit, expected) in [
            ("0", Sec, Ok(0)),
            ("1700000000", Sec, Ok(1_700_000_000 * S)),
            ("1289241911.72836", Sec, Ok(1_289_241_911_728_360)),
            ("-1.5", Sec, Ok(-1_500_000)),
            ("1.0000019", Sec, Ok(1_000_001)),
            ("1.", Sec, Ok(S)),
            ("1700000000123", Ms, Ok(1_700_000_000_123_000)),
            ("12.5", Ms, Ok(12_500)),
            ("7", Us, Ok(7)),
            ("9223372036854775807", Us, Ok(i64::MAX)),
            // 2^63 µs is about 292,000 years.
            ("9300000000000", Sec, Err(ProblemKind::TimeOutOfRange)),
            (
                "99999999999999999999",
                Sec,
                Err(ProblemKind::TimeOutOfRange),
            ),
            ("", Sec, Err(ProblemKind::Empty)),
            (".5", Sec, Err(ProblemKind::NotATime)),
            ("1.2.3", Sec, Err(ProblemKind::NotATime)),
            ("-", Sec, Err(ProblemKind::NotATime)),
            ("2024-03-02T11:04:35,1234567", Sec, Ok(iso + 123_456)),
            ("2024-03-02T13:04:35+02", Sec, Ok(iso)),
            ("2024-03-02t11:04:35z", Ms, Ok(iso)),
            ("2016-12-31T23:59:60Z", Sec, Ok(1_483_228_800 * S)),
            ("0000-03-01", Sec, Ok(-62_162_035_200 * S)),
            ("2000-02-29", Sec, Ok(951_782_400 * S)),
            ("2024-02-29", Sec, Ok(1_709_164_800 * S)),
            ("2024-04-30", Sec, Ok(1_714_435_200 * S)),
        ] {
            assert_eq!(parse(text.as_bytes(), unit), expected, "{text}");
        }
    }

    #[test]
    fn malformed_iso_is_not_a_time() {
        for bad in [
            "2024-13-01",
            "2024-00-01",
            "2024-02-30",
            "2024-04-31",
            "2024-03x02",
            "2024-03-02T11:04:61",
            "2024-03-02T11:04:35+01:60",
            "2024-03-02T11:04:35+24",
            "2024-03-02T11:04:35+01:00:",
            "1900-02-29",
            "2001-02-29",
            "2024-3-02",
            "2024/03/02",
            "2024-03-02T",
            "2024-03-02T24:00",
            "2024-03-02T11:60",
            "2024-03-02T11-04",
            "2024-03-02T11:04:35.",
            "2024-03-02T11:04:35Q",
            "2024-03-02T11:04:35+1",
            "2024-03-02T11:04:35+01:0",
            "2024-03-02Z",
            "n/a",
        ] {
            assert_eq!(
                parse(bad.as_bytes(), Sec),
                Err(ProblemKind::NotATime),
                "{bad}"
            );
        }
    }

    fn leap(year: i64) -> bool {
        year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
    }

    /// The days of each month of `year`: a source of truth apart from
    /// [`days_in_month`].
    fn month_days(year: i64) -> [i64; 12] {
        let february = if leap(year) { 29 } else { 28 };
        [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    }

    /// Days from 1970-01-01, counted a year and a month at a time: a source of truth
    /// apart from [`days_from_civil`].
    fn days_counted(year: i64, month: i64, day: i64) -> i64 {
        let year_days = |y: i64| if leap(y) { 366 } else { 365 };
        let years: i64 = if year >= 1970 {
            (1970..year).map(year_days).sum()
        } else {
            -(year..1970).map(year_days).sum::<i64>()
        };
        let months: i64 = month_days(year)[..usize::try_from(month - 1).unwrap()]
            .iter()
            .sum();
        years + months + day - 1
    }

    proptest! {
        #![proptest_config(everygraph_oracle::strategies::config(256))]

        /// An ISO time of any day of years 0 to 9999, in each form the reader takes,
        /// is the microseconds since the epoch that a count of the days gives.
        #[test]
        fn an_iso_time_is_the_microseconds_a_count_of_the_days_gives(
            // Century years and the ends of months half the time: the leap rules.
            year in prop_oneof![0_i64..=9999, (0_i64..100).prop_map(|c| c * 100)],
            month in prop_oneof![1_i64..=12, Just(2)],
            day in prop_oneof![1_i64..=31, 28_i64..=31],
            time in (0_i64..24, 0_i64..60, 0_i64..60, 0_i64..S),
            offset in (any::<bool>(), 0_i64..=23, 0_i64..60),
            form in 0_u8..6,
        ) {
            let day = day.min(month_days(year)[usize::try_from(month - 1).unwrap()]);
            let (hour, minute, second, micros) = time;
            let (west, hours, minutes) = offset;
            let (sign, east) = if west { ('-', -1) } else { ('+', 1) };
            let east = east * (hours * 3600 + minutes * 60);
            let date = format!("{year:04}-{month:02}-{day:02}");
            let (text, seconds, micros) = match form {
                0 => (date, 0, 0),
                1 => (format!("{date}T{hour:02}:{minute:02}"), hour * 3600 + minute * 60, 0),
                2 => (
                    format!("{date} {hour:02}:{minute:02}:{second:02}Z"),
                    hour * 3600 + minute * 60 + second,
                    0,
                ),
                3 => (
                    format!("{date}T{hour:02}:{minute:02}:{second:02}.{micros:06}"),
                    hour * 3600 + minute * 60 + second,
                    micros,
                ),
                4 => (
                    format!("{date}T{hour:02}:{minute:02}:{second:02}{sign}{hours:02}:{minutes:02}"),
                    hour * 3600 + minute * 60 + second - east,
                    0,
                ),
                _ => (
                    format!("{date}T{hour:02}:{minute:02}:{second:02}.{micros:06}{sign}{hours:02}{minutes:02}"),
                    hour * 3600 + minute * 60 + second - east,
                    micros,
                ),
            };
            let expected = (days_counted(year, month, day) * 86_400 + seconds) * S + micros;
            prop_assert_eq!(parse(text.as_bytes(), Sec), Ok(expected), "{}", text);
            prop_assert_eq!(parse(text.as_bytes(), Us), Ok(expected), "{}", text);
        }
    }
}
