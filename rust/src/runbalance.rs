//! The runbalance reading of DH-98 and the
//! runbalance report of DH-99. The runbalance
//! of a decided series reads the longest run
//! of its winner against the longest run of
//! its loser, the longest run standing at the
//! count of races in the longest run of race
//! wins of the winner over the decided record
//! and the longest stand at the count of races
//! in the longest run of race wins of the
//! loser. A series is classed streak longer
//! where its longest run stands above its
//! longest stand, cluster longer where its
//! longest stand stands above its longest run,
//! and matched where the two stand equal. A
//! series holding no winner carries no longest
//! run and no longest stand and stands in no
//! class.

use crate::championship::{count_series, Championship, SeriesCount};
use crate::series::Series;

/// The runbalance class of a decided series under DH-98, reading the winner's
/// longest run against the loser's longest run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunbalanceClass {
    /// The winner's longest run stands above the loser's longest run.
    StreakLonger,
    /// The loser's longest run stands above the winner's longest run.
    ClusterLonger,
    /// The winner's longest run and the loser's longest run stand equal.
    Matched,
}

fn class_of(count: &SeriesCount) -> Option<(RunbalanceClass, u64, u64)> {
    let champion = count.champion?;
    let loser = 1 - champion;
    let mut run: u64 = 0;
    let mut longest_run: u64 = 0;
    for (_, side) in &count.decided {
        if *side == champion {
            run += 1;
            longest_run = longest_run.max(run);
        } else {
            run = 0;
        }
    }
    let mut stand: u64 = 0;
    let mut longest_stand: u64 = 0;
    for (_, side) in &count.decided {
        if *side == loser {
            stand += 1;
            longest_stand = longest_stand.max(stand);
        } else {
            stand = 0;
        }
    }
    if longest_run > longest_stand {
        return Some((RunbalanceClass::StreakLonger, longest_run, longest_stand));
    }
    if longest_stand > longest_run {
        return Some((RunbalanceClass::ClusterLonger, longest_run, longest_stand));
    }
    Some((RunbalanceClass::Matched, longest_run, longest_stand))
}

/// The runbalance reading of one series, its class
/// and its longest run and longest stand, or
/// None where the series holds no winner.
pub fn runbalance_class(series: &Series) -> Option<(RunbalanceClass, u64, u64)> {
    let count = count_series(series, &series.models[0]);
    class_of(&count)
}

/// The runbalance report of one championship,
/// one section for each series classed cluster
/// longer, in championship order.
pub fn runbalance_report(championship: &Championship) -> Vec<String> {
    let mut lines = vec!["runbalance".to_string()];
    let mut streak_longer: u64 = 0;
    let mut cluster_longer: u64 = 0;
    let mut matched: u64 = 0;
    let mut no_winner: u64 = 0;
    for (offset, series) in championship.series.iter().enumerate() {
        let count = count_series(series, &series.models[0]);
        let (class, longest_run, longest_stand) = match class_of(&count) {
            Some(triple) => triple,
            None => {
                no_winner += 1;
                continue;
            }
        };
        match class {
            RunbalanceClass::StreakLonger => {
                streak_longer += 1;
                continue;
            }
            RunbalanceClass::ClusterLonger => {
                cluster_longer += 1;
            }
            RunbalanceClass::Matched => {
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
            "longest run {}, longest stand {} over the decided record",
            longest_run, longest_stand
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
        "runbalance, {} series, {} streak longer, {} cluster longer, {} matched, {} no winner",
        championship.series.len(),
        streak_longer,
        cluster_longer,
        matched,
        no_winner
    ));
    lines
}
