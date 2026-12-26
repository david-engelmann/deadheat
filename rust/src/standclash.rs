//! The standclash reading of DH-96 and the
//! standclash report of DH-97. The standclash
//! of a decided series reads the first run of
//! its loser against the last run of its
//! loser, the first stand standing at the
//! count of races in the first run of race
//! wins of the loser over the decided record
//! and the last stand at the count of races
//! in the last run of race wins of the loser.
//! A series is classed first longer where
//! its first stand stands above its last
//! stand, last longer where its last stand
//! stands above its first stand, and matched
//! where the two stand equal. A series holding
//! no winner carries no first stand and no
//! last stand and stands in no class.

use crate::championship::{count_series, Championship, SeriesCount};
use crate::series::Series;

/// The standclash class of a decided series under DH-96, reading the loser's
/// first stand against the loser's last stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandclashClass {
    /// The loser's first stand stands above the loser's last stand.
    FirstLonger,
    /// The loser's last stand stands above the loser's first stand.
    LastLonger,
    /// The loser's first stand and the loser's last stand stand equal.
    Matched,
}

fn class_of(count: &SeriesCount) -> Option<(StandclashClass, u64, u64)> {
    let champion = count.champion?;
    let loser = 1 - champion;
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
    if first_stand > last_stand {
        return Some((StandclashClass::FirstLonger, first_stand, last_stand));
    }
    if last_stand > first_stand {
        return Some((StandclashClass::LastLonger, first_stand, last_stand));
    }
    Some((StandclashClass::Matched, first_stand, last_stand))
}

/// The standclash reading of one series, its class
/// and its first stand and last stand, or
/// None where the series holds no winner.
pub fn standclash_class(series: &Series) -> Option<(StandclashClass, u64, u64)> {
    let count = count_series(series, &series.models[0]);
    class_of(&count)
}

/// The standclash report of one championship,
/// one section for each series classed last
/// longer, in championship order.
pub fn standclash_report(championship: &Championship) -> Vec<String> {
    let mut lines = vec!["standclash".to_string()];
    let mut first_longer: u64 = 0;
    let mut last_longer: u64 = 0;
    let mut matched: u64 = 0;
    let mut no_winner: u64 = 0;
    for (offset, series) in championship.series.iter().enumerate() {
        let count = count_series(series, &series.models[0]);
        let (class, first_stand, last_stand) = match class_of(&count) {
            Some(triple) => triple,
            None => {
                no_winner += 1;
                continue;
            }
        };
        match class {
            StandclashClass::FirstLonger => {
                first_longer += 1;
                continue;
            }
            StandclashClass::LastLonger => {
                last_longer += 1;
            }
            StandclashClass::Matched => {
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
            "first stand {}, last stand {} over the decided record",
            first_stand, last_stand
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
        "standclash, {} series, {} first longer, {} last longer, {} matched, {} no winner",
        championship.series.len(),
        first_longer,
        last_longer,
        matched,
        no_winner
    ));
    lines
}
