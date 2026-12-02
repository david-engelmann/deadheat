//! The crossclash reading of DH-88 and the
//! crossclash report of DH-89. The crossclash
//! of a decided series reads the first strike
//! of its winner against the last stand of
//! its loser, the first strike standing at
//! the count of races in the first run of race
//! wins of the winner over the decided record
//! and the last stand at the count of races
//! in the last run of race wins of the loser.
//! A series is classed strike longer where
//! its first strike stands above its last
//! stand, stand longer where its last stand
//! stands above its first strike, and matched
//! where the two stand equal. A series holding
//! no winner carries no first strike and no
//! last stand and stands in no class.

use crate::championship::{count_series, Championship, SeriesCount};
use crate::series::Series;

/// The crossclash class of a decided series under DH-88, reading the winner's
/// first strike against the loser's last stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossclashClass {
    /// The winner's first strike stands above the loser's last stand.
    StrikeLonger,
    /// The loser's last stand stands above the winner's first strike.
    StandLonger,
    /// The winner's first strike and the loser's last stand stand equal.
    Matched,
}

fn class_of(count: &SeriesCount) -> Option<(CrossclashClass, u64, u64)> {
    let champion = count.champion?;
    let loser = 1 - champion;
    let mut first_strike: u64 = 0;
    let mut started = false;
    for (_, side) in &count.decided {
        if *side == champion {
            started = true;
            first_strike += 1;
        } else if started {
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
    if first_strike > last_stand {
        return Some((CrossclashClass::StrikeLonger, first_strike, last_stand));
    }
    if last_stand > first_strike {
        return Some((CrossclashClass::StandLonger, first_strike, last_stand));
    }
    Some((CrossclashClass::Matched, first_strike, last_stand))
}

/// The crossclash reading of one series, its class
/// and its first strike and last stand, or
/// None where the series holds no winner.
pub fn crossclash_class(series: &Series) -> Option<(CrossclashClass, u64, u64)> {
    let count = count_series(series, &series.models[0]);
    class_of(&count)
}

/// The crossclash report of one championship,
/// one section for each series classed stand
/// longer, in championship order.
pub fn crossclash_report(championship: &Championship) -> Vec<String> {
    let mut lines = vec!["crossclash".to_string()];
    let mut strike_longer: u64 = 0;
    let mut stand_longer: u64 = 0;
    let mut matched: u64 = 0;
    let mut no_winner: u64 = 0;
    for (offset, series) in championship.series.iter().enumerate() {
        let count = count_series(series, &series.models[0]);
        let (class, first_strike, last_stand) = match class_of(&count) {
            Some(triple) => triple,
            None => {
                no_winner += 1;
                continue;
            }
        };
        match class {
            CrossclashClass::StrikeLonger => {
                strike_longer += 1;
                continue;
            }
            CrossclashClass::StandLonger => {
                stand_longer += 1;
            }
            CrossclashClass::Matched => {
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
            "first strike {}, last stand {} over the decided record",
            first_strike, last_stand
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
        "crossclash, {} series, {} strike longer, {} stand longer, {} matched, {} no winner",
        championship.series.len(),
        strike_longer,
        stand_longer,
        matched,
        no_winner
    ));
    lines
}
