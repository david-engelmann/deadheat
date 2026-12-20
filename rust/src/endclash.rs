//! The endclash reading of DH-92 and the
//! endclash report of DH-93. The endclash
//! of a decided series reads the first run
//! of its winner against the last run of
//! its winner, the first strike standing
//! at the count of races in the first run
//! of race wins of the winner over the
//! decided record and the closing run at
//! the count of races in the last run of
//! race wins of the winner. A series is
//! classed strike longer where its first
//! strike stands above its closing run,
//! closing longer where its closing run
//! stands above its first strike, and
//! matched where the two stand equal. A
//! series holding no winner carries no
//! first strike and no closing run and
//! stands in no class.

use crate::championship::{count_series, Championship, SeriesCount};
use crate::series::Series;

/// The endclash class of a decided series under DH-92, reading the winner's
/// first strike against the winner's closing run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndclashClass {
    /// The winner's first strike stands above the winner's closing run.
    StrikeLonger,
    /// The winner's closing run stands above the winner's first strike.
    ClosingLonger,
    /// The winner's first strike and the winner's closing run stand equal.
    Matched,
}

fn class_of(count: &SeriesCount) -> Option<(EndclashClass, u64, u64)> {
    let champion = count.champion?;
    let mut first_strike: u64 = 0;
    let mut struck = false;
    for (_, side) in &count.decided {
        if *side == champion {
            struck = true;
            first_strike += 1;
        } else if struck {
            break;
        }
    }
    let mut run: u64 = 0;
    let mut closing_run: u64 = 0;
    for (_, side) in &count.decided {
        if *side == champion {
            run += 1;
            closing_run = run;
        } else {
            run = 0;
        }
    }
    if first_strike > closing_run {
        return Some((EndclashClass::StrikeLonger, first_strike, closing_run));
    }
    if closing_run > first_strike {
        return Some((EndclashClass::ClosingLonger, first_strike, closing_run));
    }
    Some((EndclashClass::Matched, first_strike, closing_run))
}

/// The endclash reading of one series, its class
/// and its first strike and closing run, or
/// None where the series holds no winner.
pub fn endclash_class(series: &Series) -> Option<(EndclashClass, u64, u64)> {
    let count = count_series(series, &series.models[0]);
    class_of(&count)
}

/// The endclash report of one championship,
/// one section for each series classed closing
/// longer, in championship order.
pub fn endclash_report(championship: &Championship) -> Vec<String> {
    let mut lines = vec!["endclash".to_string()];
    let mut strike_longer: u64 = 0;
    let mut closing_longer: u64 = 0;
    let mut matched: u64 = 0;
    let mut no_winner: u64 = 0;
    for (offset, series) in championship.series.iter().enumerate() {
        let count = count_series(series, &series.models[0]);
        let (class, first_strike, closing_run) = match class_of(&count) {
            Some(triple) => triple,
            None => {
                no_winner += 1;
                continue;
            }
        };
        match class {
            EndclashClass::StrikeLonger => {
                strike_longer += 1;
                continue;
            }
            EndclashClass::ClosingLonger => {
                closing_longer += 1;
            }
            EndclashClass::Matched => {
                matched += 1;
                continue;
            }
        }
        let champion = count.champion.expect("a classed series holds a winner");
        lines.push(format!(
            "series {}, {}",
            offset + 1,
            series.task.display_line()
        ));
        lines.push(format!(
            "{} against {}, first to {} wins",
            series.models[0].display_line(),
            series.models[1].display_line(),
            series.wins_target
        ));
        for (race_count, side) in &count.decided {
            let race = &series.races[(race_count - 1) as usize];
            lines.push(format!(
                "race {}, {}, {} wins",
                race_count,
                race.task.display_line(),
                series.models[*side].display_line()
            ));
        }
        lines.push(format!(
            "first strike {}, closing run {} over the decided record",
            first_strike, closing_run
        ));
        lines.push(format!(
            "series winner, {}, {} {} race wins, {} {} race wins, {} no results",
            series.models[champion].display_line(),
            series.models[0].display_line(),
            count.wins[0],
            series.models[1].display_line(),
            count.wins[1],
            count.no_results
        ));
    }
    lines.push(format!(
        "endclash, {} series, {} strike longer, {} closing longer, {} matched, {} no winner",
        championship.series.len(),
        strike_longer,
        closing_longer,
        matched,
        no_winner
    ));
    lines
}
