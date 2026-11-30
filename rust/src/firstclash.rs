//! The firstclash reading of DH-84 and the
//! firstclash report of DH-85. The firstclash
//! of a decided series reads the first strike
//! of its winner against the first stand of
//! its loser, the first strike standing at
//! the count of races in the first run of race
//! wins of the winner over the decided record
//! and the first stand at the count of races
//! in the first run of race wins of the loser.
//! A series is classed strike longer where
//! its first strike stands above its first
//! stand, stand longer where its first stand
//! stands above its first strike, and matched
//! where the two stand equal. A series holding
//! no winner carries no first strike and no
//! first stand and stands in no class.

use crate::championship::{count_series, Championship, SeriesCount};
use crate::series::Series;

/// The firstclash class of a decided series under DH-84, reading the winner's
/// first strike against the loser's first stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirstclashClass {
    /// The winner's first strike stands above the loser's first stand.
    StrikeLonger,
    /// The loser's first stand stands above the winner's first strike.
    StandLonger,
    /// The winner's first strike and the loser's first stand stand equal.
    Matched,
}

fn class_of(count: &SeriesCount) -> Option<(FirstclashClass, u64, u64)> {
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
    if first_strike > first_stand {
        return Some((FirstclashClass::StrikeLonger, first_strike, first_stand));
    }
    if first_stand > first_strike {
        return Some((FirstclashClass::StandLonger, first_strike, first_stand));
    }
    Some((FirstclashClass::Matched, first_strike, first_stand))
}

/// The firstclash reading of one series, its class
/// and its first strike and first stand, or
/// None where the series holds no winner.
pub fn firstclash_class(series: &Series) -> Option<(FirstclashClass, u64, u64)> {
    let count = count_series(series, &series.models[0]);
    class_of(&count)
}

/// The firstclash report of one championship,
/// one section for each series classed stand
/// longer, in championship order.
pub fn firstclash_report(championship: &Championship) -> Vec<String> {
    let mut lines = vec!["firstclash".to_string()];
    let mut strike_longer: u64 = 0;
    let mut stand_longer: u64 = 0;
    let mut matched: u64 = 0;
    let mut no_winner: u64 = 0;
    for (offset, series) in championship.series.iter().enumerate() {
        let count = count_series(series, &series.models[0]);
        let (class, first_strike, first_stand) = match class_of(&count) {
            Some(triple) => triple,
            None => {
                no_winner += 1;
                continue;
            }
        };
        match class {
            FirstclashClass::StrikeLonger => {
                strike_longer += 1;
                continue;
            }
            FirstclashClass::StandLonger => {
                stand_longer += 1;
            }
            FirstclashClass::Matched => {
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
            "first strike {}, first stand {} over the decided record",
            first_strike, first_stand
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
        "firstclash, {} series, {} strike longer, {} stand longer, {} matched, {} no winner",
        championship.series.len(),
        strike_longer,
        stand_longer,
        matched,
        no_winner
    ));
    lines
}
