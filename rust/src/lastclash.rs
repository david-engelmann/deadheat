//! The lastclash reading of DH-86 and the
//! lastclash report of DH-87. The lastclash
//! of a decided series reads the closing run
//! of its winner against the last stand of
//! its loser, the closing run standing at
//! the count of races in the last run of race
//! wins of the winner over the decided record
//! and the last stand at the count of races
//! in the last run of race wins of the loser.
//! A series is classed closing longer where
//! its closing run stands above its last
//! stand, stand longer where its last stand
//! stands above its closing run, and matched
//! where the two stand equal. A series holding
//! no winner carries no closing run and no
//! last stand and stands in no class.

use crate::championship::{count_series, Championship, SeriesCount};
use crate::series::Series;

/// The lastclash class of a decided series under DH-86, reading the winner's
/// closing run against the loser's last stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LastclashClass {
    /// The winner's closing run stands above the loser's last stand.
    ClosingLonger,
    /// The loser's last stand stands above the winner's closing run.
    StandLonger,
    /// The winner's closing run and the loser's last stand stand equal.
    Matched,
}

fn class_of(count: &SeriesCount) -> Option<(LastclashClass, u64, u64)> {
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
    let mut run: u64 = 0;
    let mut last_stand: u64 = 0;
    for (_, side) in &count.decided {
        if *side == loser {
            run += 1;
            last_stand = run;
        } else {
            run = 0;
        }
    }
    if closing_run > last_stand {
        return Some((LastclashClass::ClosingLonger, closing_run, last_stand));
    }
    if last_stand > closing_run {
        return Some((LastclashClass::StandLonger, closing_run, last_stand));
    }
    Some((LastclashClass::Matched, closing_run, last_stand))
}

/// The lastclash reading of one series, its class
/// and its closing run and last stand, or
/// None where the series holds no winner.
pub fn lastclash_class(series: &Series) -> Option<(LastclashClass, u64, u64)> {
    let count = count_series(series, &series.models[0]);
    class_of(&count)
}

/// The lastclash report of one championship,
/// one section for each series classed stand
/// longer, in championship order.
pub fn lastclash_report(championship: &Championship) -> Vec<String> {
    let mut lines = vec!["lastclash".to_string()];
    let mut closing_longer: u64 = 0;
    let mut stand_longer: u64 = 0;
    let mut matched: u64 = 0;
    let mut no_winner: u64 = 0;
    for (offset, series) in championship.series.iter().enumerate() {
        let count = count_series(series, &series.models[0]);
        let (class, closing_run, last_stand) = match class_of(&count) {
            Some(triple) => triple,
            None => {
                no_winner += 1;
                continue;
            }
        };
        match class {
            LastclashClass::ClosingLonger => {
                closing_longer += 1;
                continue;
            }
            LastclashClass::StandLonger => {
                stand_longer += 1;
            }
            LastclashClass::Matched => {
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
            "closing run {}, last stand {} over the decided record",
            closing_run, last_stand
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
        "lastclash, {} series, {} closing longer, {} stand longer, {} matched, {} no winner",
        championship.series.len(),
        closing_longer,
        stand_longer,
        matched,
        no_winner
    ));
    lines
}
