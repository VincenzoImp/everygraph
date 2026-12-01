// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The regression gate (#55): `run --interleave --compare-by VAR=BASE` and
//! `report --compare VAR=BASE`.
//!
//! A and B are cases of one interleaved run that differ only in the matrix variable
//! `VAR` (two builds, two settings). Each round of the run measured both once, so each
//! round gives one paired ratio B / A of the primary metric: drift between rounds
//! (another process, the drive's state, the clock) weighs on both sides of a pair alike
//! (Bulej et al., "Duet benchmarking", 2020; Kalibera and Jones, ISMM'13: the ratio
//! with an interval). A comparison never reads a number of another run.
//!
//! The interval is the exact rank interval of the median of the paired ratios: the
//! sign-test interval, which holds for any continuous distribution of the ratios
//! (`stats::median_interval`). Its level is simultaneous over the pairs of the
//! comparison (Bonferroni: each at `1 - 0.05 / pairs`), so that a run of many unchanged
//! cases raises no alarm more often than 5% of the time. Three verdicts:
//!
//! - *slower*: the whole interval lies above `1 + δ`;
//! - *faster*: the whole interval lies below `1 - δ`;
//! - *no detectable change*: anything else.
//!
//! So a verdict is a minimum-effect test: a change of at most δ is reported in at most
//! 5% of runs, whatever the number of rounds. δ is the change that matters, chosen, not
//! fitted to noise (review r7 E5: a δ calibrated on one A/A run alarmed on 47% of
//! unchanged cases). More rounds narrow the interval and find smaller changes above δ
//! (`tests/compare.rs`). A pair with too few paired rounds for the simultaneous level
//! is *not comparable*, and says how many rounds it needs.

use std::fmt::Write as _;

use super::report::{CaseRows, RunRows, group};
use super::row::{Level, Row};
use super::stats::{self, CONFIDENCE, Interval};

/// The default δ: a verdict reports a change of the primary metric beyond it.
pub const DEFAULT_DELTA: f64 = 0.01;

/// What [`compare`] compares.
#[derive(Debug, Clone)]
pub struct CompareOptions {
    /// The matrix variable and its baseline value: the cases with `VAR = BASE` against
    /// the cases that differ from them only in `VAR`.
    pub by: (String, String),
    /// δ: a verdict reports a relative change beyond it.
    pub delta: f64,
}

/// The verdict on one pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// The case is slower than its baseline by more than δ.
    Slower,
    /// The case is faster than its baseline by more than δ.
    Faster,
    /// Neither: the interval reaches into `[1 - δ, 1 + δ]`.
    NoChange,
    /// No interval at the simultaneous level: why.
    NotComparable(String),
}

impl Verdict {
    fn label(&self) -> String {
        match self {
            Self::Slower => "**slower**".into(),
            Self::Faster => "faster".into(),
            Self::NoChange => "no detectable change".into(),
            Self::NotComparable(why) => format!("not comparable: {why}"),
        }
    }
}

/// The paired ratios of one pair, judged.
#[derive(Debug, Clone, PartialEq)]
pub struct Judgement {
    /// The median of the paired ratios.
    pub ratio: f64,
    /// The rank interval of that median.
    pub interval: Interval,
    /// The verdict.
    pub verdict: Verdict,
}

/// Judges the paired ratios `other / base` of one pair at confidence `level`, against
/// δ. `None` without ratios.
#[must_use]
pub fn judge(ratios: &[f64], level: f64, delta: f64) -> Option<Judgement> {
    let logs: Vec<f64> = ratios.iter().map(|r| r.ln()).collect();
    let i = stats::median_interval(&logs, level)?;
    let ratio = super::extract::median(&logs).exp();
    let interval = Interval {
        low: i.low.exp(),
        high: i.high.exp(),
        confidence: i.confidence,
    };
    let verdict = if interval.confidence < level - 1e-12 {
        Verdict::NotComparable(format!(
            "{} paired rounds; a {:.2}% interval needs {}",
            ratios.len(),
            level * 100.0,
            stats::min_repetitions(level)
        ))
    } else if interval.low > 1.0 + delta {
        Verdict::Slower
    } else if interval.high < 1.0 - delta {
        Verdict::Faster
    } else {
        Verdict::NoChange
    };
    Some(Judgement {
        ratio,
        interval,
        verdict,
    })
}

/// The level of each interval for a simultaneous [`CONFIDENCE`] over `pairs` pairs.
#[must_use]
pub fn simultaneous_level(pairs: usize) -> f64 {
    #[allow(clippy::cast_precision_loss, reason = "a count of cases")]
    let m = pairs.max(1) as f64;
    1.0 - (1.0 - CONFIDENCE) / m
}

/// One compared pair.
#[derive(Debug, Clone)]
pub struct PairOutcome {
    /// The case id.
    pub case: String,
    /// The baseline's case id.
    pub baseline: String,
    /// Paired rounds.
    pub rounds: usize,
    /// The judgement; `None` when no round paired.
    pub judgement: Option<Judgement>,
    /// The verdict (also in `judgement`).
    pub verdict: Verdict,
}

/// The result of [`compare`].
#[derive(Debug, Clone, Default)]
pub struct Comparison {
    /// The markdown table.
    pub text: String,
    /// Every pair, in order.
    pub pairs: Vec<PairOutcome>,
}

impl Comparison {
    /// The gate passes: at least one pair, none slower, none not comparable.
    #[must_use]
    pub fn passed(&self) -> bool {
        !self.pairs.is_empty()
            && self
                .pairs
                .iter()
                .all(|p| matches!(p.verdict, Verdict::NoChange | Verdict::Faster))
    }
}

/// A case and its baseline, from one run.
struct Pair<'r, 'a> {
    base: &'r CaseRows<'a>,
    other: &'r CaseRows<'a>,
}

/// The pairs of one run by a matrix variable.
fn pairs_by<'r, 'a>(run: &'r RunRows<'a>, var: &str, base: &str) -> Vec<Pair<'r, 'a>> {
    let cases: Vec<&CaseRows<'a>> = run.cases().collect();
    let mut out = Vec::new();
    for b in cases
        .iter()
        .filter(|c| c.first().vars.get(var).map(String::as_str) == Some(base))
    {
        let fb = b.first();
        for o in &cases {
            let fo = o.first();
            let partner = fo.benchmark == fb.benchmark
                && fo.threads == fb.threads
                && fo.vars.len() == fb.vars.len()
                && fo.vars.get(var).is_some_and(|v| v != base)
                && fo
                    .vars
                    .iter()
                    .all(|(k, v)| k == var || fb.vars.get(k) == Some(v));
            if partner {
                out.push(Pair { base: b, other: o });
            }
        }
    }
    out
}

/// The ratios `other / base` of the primary metric, one per round in which both sides
/// counted. `Err` when the rows are not interleaved or a baseline value is not positive.
fn paired_ratios(p: &Pair<'_, '_>, metric: &str) -> Result<Vec<f64>, String> {
    let by_round = |c: &CaseRows<'_>| -> Result<Vec<(u32, f64)>, String> {
        let mut v = Vec::new();
        for r in c.counted() {
            let round = r
                .round
                .ok_or("not interleaved (`run --interleave`): no rounds to pair")?;
            if let Some(x) = r.metric(metric) {
                v.push((round, x));
            }
        }
        Ok(v)
    };
    let (a, b) = (by_round(p.base)?, by_round(p.other)?);
    let mut ratios = Vec::new();
    for (round, x) in &b {
        if let Some((_, y)) = a.iter().find(|(r, _)| r == round) {
            if *y <= 0.0 || *x <= 0.0 {
                return Err(format!("a value of {metric} is not positive"));
            }
            ratios.push(x / y);
        }
    }
    Ok(ratios)
}

/// Compares, within each run, the cases with [`CompareOptions::by`]'s baseline value
/// against their partners, round by round.
#[must_use]
pub fn compare(rows: &[Row], opts: &CompareOptions) -> Comparison {
    let (var, base) = &opts.by;
    let runs = group(rows);
    let pairs: Vec<Pair<'_, '_>> = runs.iter().flat_map(|r| pairs_by(r, var, base)).collect();
    let mut out = String::new();
    if pairs.is_empty() {
        let _ = writeln!(
            out,
            "no case has {var}={base} and a partner that differs from it only in {var}"
        );
        return Comparison {
            text: out,
            pairs: Vec::new(),
        };
    }
    let level = simultaneous_level(pairs.len());
    let _ = writeln!(
        out,
        "## Paired rounds within each run: {var} against {var}={base}\n"
    );
    let _ = writeln!(
        out,
        "Primary metric: the median of the per-round ratios case / baseline, with its rank (sign-test) interval at {:.2}% for each pair: 95% over the {} pairs together (Bonferroni). Slower or faster only when the whole interval lies beyond 1 ± δ, δ = {:.1}%.\n",
        level * 100.0,
        pairs.len(),
        opts.delta * 100.0
    );
    if pairs.iter().any(|p| !p.other.first().official) {
        let _ = writeln!(
            out,
            "Exploratory rows: quote the ratios, never the times (CLAUDE.md § 3).\n"
        );
    }
    let _ = writeln!(
        out,
        "| case | against | conditions | threads | metric | rounds | ratio [interval] | verdict |"
    );
    let _ = writeln!(out, "|{}", "---|".repeat(8));
    let mut outcomes = Vec::new();
    for p in &pairs {
        let f = p.other.first();
        let metric = &p.base.first().primary;
        let (rounds, judgement, verdict) = match paired_ratios(p, metric) {
            Err(why) => (0, None, Verdict::NotComparable(why)),
            Ok(ratios) => match judge(&ratios, level, opts.delta) {
                None => (
                    0,
                    None,
                    Verdict::NotComparable("no round in which both counted".into()),
                ),
                Some(j) => (ratios.len(), Some(j.clone()), j.verdict),
            },
        };
        let shown = judgement.as_ref().map_or_else(
            || "–".into(),
            |j| {
                format!(
                    "{:.3} [{:.3}, {:.3}]",
                    j.ratio, j.interval.low, j.interval.high
                )
            },
        );
        let _ = writeln!(
            out,
            "| `{}` | `{}` | {} | {} | {metric} ({}) | {rounds} | {shown} | {} |",
            f.case,
            p.base.first().case,
            p.other.conditions(),
            f.threads,
            f.level(metric)
                .map_or_else(|| "level not recorded".into(), Level::label),
            verdict.label(),
        );
        outcomes.push(PairOutcome {
            case: f.case.clone(),
            baseline: p.base.first().case.clone(),
            rounds,
            judgement,
            verdict,
        });
    }
    let count = |want: fn(&Verdict) -> bool| outcomes.iter().filter(|o| want(&o.verdict)).count();
    let _ = writeln!(
        out,
        "\n{} slower, {} faster, {} no detectable change, {} not comparable.",
        count(|v| *v == Verdict::Slower),
        count(|v| *v == Verdict::Faster),
        count(|v| *v == Verdict::NoChange),
        count(|v| matches!(v, Verdict::NotComparable(_))),
    );
    Comparison {
        text: out,
        pairs: outcomes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harness::row::tests::{busy, sample_row};

    /// One interleaved run: `ab` with `build=old` and `build=new`, one row per round.
    fn run(old: &[f64], new: &[f64]) -> Vec<Row> {
        let mut rows = Vec::new();
        for (build, values) in [("old", old), ("new", new)] {
            for (i, v) in values.iter().enumerate() {
                let round = u32::try_from(i).expect("small") + 1;
                let mut r = sample_row(&format!("ab/build={build}/t1"), round, *v);
                r.benchmark = "ab".into();
                r.vars.insert("build".into(), build.into());
                r.round = Some(round);
                rows.push(r);
            }
        }
        rows
    }

    fn opts() -> CompareOptions {
        CompareOptions {
            by: ("build".into(), "old".into()),
            delta: 0.02,
        }
    }

    #[test]
    fn rounds_pair_by_number_and_skip_rounds_that_did_not_count() {
        // Round 2 drifts by 2x on both sides; the ratio stays 1.1 in every round.
        let old = [1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0];
        let new: Vec<f64> = old.iter().map(|x| x * 1.1).collect();
        let mut rows = run(&old, &new);
        let c = compare(&rows, &opts());
        assert_eq!(c.pairs[0].rounds, 7);
        assert_eq!(c.pairs[0].verdict, Verdict::Slower, "{}", c.text);
        assert!(!c.passed());
        // A disturbed baseline row leaves its round out; 6 rounds still reach 95%.
        rows[0].disturbance = busy();
        let c = compare(&rows, &opts());
        assert_eq!(c.pairs[0].rounds, 6, "{}", c.text);
        assert!(
            c.text.contains("| 6 | 1.100 [1.100, 1.100] | **slower** |"),
            "{}",
            c.text
        );
        // A second one leaves 5: no 95% interval.
        rows[1].disturbance = busy();
        let c = compare(&rows, &opts());
        assert!(
            matches!(&c.pairs[0].verdict, Verdict::NotComparable(w) if w.contains("needs 6")),
            "{}",
            c.text
        );
        assert!(!c.passed());
    }

    #[test]
    fn rows_without_rounds_are_not_compared() {
        let mut rows = run(&[1.0; 6], &[1.0; 6]);
        for r in &mut rows {
            r.round = None;
        }
        let c = compare(&rows, &opts());
        assert!(c.text.contains("not interleaved"), "{}", c.text);
        assert!(!c.passed());
    }

    #[test]
    fn a_case_is_never_paired_with_a_baseline_of_another_run() {
        let mut rows = run(&[1.0; 6], &[2.0; 6]);
        for r in rows.iter_mut().filter(|r| r.vars["build"] == "new") {
            r.run_id = "20261126T000000Z-5e4aad8d2f1c".into();
        }
        let c = compare(&rows, &opts());
        assert!(c.pairs.is_empty() && !c.passed(), "{}", c.text);
    }

    #[test]
    fn a_verdict_needs_the_whole_interval_beyond_delta() {
        let v = |r: &[f64]| judge(r, 0.95, 0.02).expect("ratios").verdict;
        assert_eq!(v(&[1.03; 6]), Verdict::Slower);
        assert_eq!(v(&[0.97; 6]), Verdict::Faster);
        // Excludes 1, but not 1 ± δ.
        assert_eq!(v(&[1.01; 6]), Verdict::NoChange);
        assert_eq!(v(&[0.99; 6]), Verdict::NoChange);
        assert_eq!(v(&[1.019, 1.1, 1.1, 1.1, 1.1, 1.1]), Verdict::NoChange);
        assert_eq!(v(&[0.981, 0.9, 0.9, 0.9, 0.9, 0.9]), Verdict::NoChange);
        let j = judge(&[1.021, 1.1, 1.1, 1.1, 1.1, 1.1], 0.95, 0.02).expect("ratios");
        assert!((j.ratio - 1.1).abs() < 1e-12);
        assert_eq!(j.verdict, Verdict::Slower);
        assert!(judge(&[], 0.95, 0.02).is_none());
    }

    #[test]
    fn the_level_is_simultaneous_over_the_pairs() {
        assert!((simultaneous_level(1) - 0.95).abs() < 1e-12);
        assert!((simultaneous_level(10) - 0.995).abs() < 1e-12);
        // 10 pairs: 8 rounds give 99.2%, below 99.5%; 9 give 99.6%.
        let eight = [1.1; 8];
        let nine = [1.1; 9];
        assert!(matches!(
            judge(&eight, simultaneous_level(10), 0.02)
                .expect("r")
                .verdict,
            Verdict::NotComparable(_)
        ));
        assert_eq!(
            judge(&nine, simultaneous_level(10), 0.02)
                .expect("r")
                .verdict,
            Verdict::Slower
        );
    }
}
