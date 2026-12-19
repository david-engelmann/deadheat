//! The tailclash reading of DH-90 and the
//! tailclash report of DH-91. The tailclash
//! of a decided series reads the last run of
//! its winner against the first run of its
//! loser, the closing run standing at the
//! count of races in the last run of race
//! wins of the winner over the decided record
//! and the first stand at the count of races
//! in the first run of race wins of the loser.
//! A series is classed closing longer where
//! its closing run stands above its first
//! stand, stand longer where its first stand
//! stands above its closing run, and matched
//! where the two stand equal. A series holding
//! no winner carries no closing run and no
//! first stand and stands in no class.

use crate::championship::{count_series, Championship, SeriesCount};
use crate::series::Series;

/// The tailclash class of a decided series under DH-90, reading the winner's
/// closing run against the loser's first stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TailclashClass {
    /// The winner's closing run stands above the loser's first stand.
    ClosingLonger,
    /// The loser's first stand stands above the winner's closing run.
    StandLonger,
    /// The winner's closing run and the loser's first stand stand equal.
    Matched,
}

fn class_of(count: &SeriesCount) -> Option<(TailclashClass, u64, u64)> {
    let champion = count.champion?;
    let loser = 1 - champion;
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
    let mut first_stand: u64 = 0;
    let mut stood = false;
    for (_, side) in &count.decided {
        if *side == loser {
            stood = true;
            first_stand += 1;
        } else if stood {
            break;
        }
    }
    if closing_run > first_stand {
        return Some((TailclashClass::ClosingLonger, closing_run, first_stand));
    }
    if first_stand > closing_run {
        return Some((TailclashClass::StandLonger, closing_run, first_stand));
    }
    Some((TailclashClass::Matched, closing_run, first_stand))
}

/// The tailclash reading of one series, its class
/// and its closing run and first stand, or
/// None where the series holds no winner.
pub fn tailclash_class(series: &Series) -> Option<(TailclashClass, u64, u64)> {
    let count = count_series(series, &series.models[0]);
    class_of(&count)
}

/// The tailclash report of one championship,
/// one section for each series classed stand
/// longer, in championship order.
pub fn tailclash_report(championship: &Championship) -> Vec<String> {
    let mut lines = vec!["tailclash".to_string()];
    let mut closing_longer: u64 = 0;
    let mut stand_longer: u64 = 0;
    let mut matched: u64 = 0;
    let mut no_winner: u64 = 0;
    for (offset, series) in championship.series.iter().enumerate() {
        let count = count_series(series, &series.models[0]);
        let (class, closing_run, first_stand) = match class_of(&count) {
            Some(triple) => triple,
            None => {
                no_winner += 1;
                continue;
            }
        };
        match class {
            TailclashClass::ClosingLonger => {
                closing_longer += 1;
                continue;
            }
            TailclashClass::StandLonger => {
                stand_longer += 1;
            }
            TailclashClass::Matched => {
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
            "closing run {}, first stand {} over the decided record",
            closing_run, first_stand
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
        "tailclash, {} series, {} closing longer, {} stand longer, {} matched, {} no winner",
        championship.series.len(),
        closing_longer,
        stand_longer,
        matched,
        no_winner
    ));
    lines
}
