//! The reign ends reading of DH-100 and the
//! reignends report of DH-101. The reading
//! classes each decided series by the first
//! reign of its winner read against the last
//! reign of its winner over the decided
//! record, the first reign standing as the
//! count of decided races in the first run
//! of ahead standings of the winner and the
//! last reign as the count of decided races
//! in the last such run, a reign standing as
//! a run of consecutive decided races after
//! each of which the winner's tally of race
//! wins stood above the loser's. A series
//! whose first reign stands above its last
//! reign stands first longer, a series whose
//! last reign stands above its first reign
//! stands last longer, and a series whose
//! two ends stand equal stands matched. A
//! series holding no winner stands in no
//! class. One section stands for each series
//! standing last longer, naming its decided
//! races in race order, the first reign and
//! the last reign of the series, and its
//! winner with its race split. The counted
//! races are the races of the counting walk
//! DH-13 states, read series by series in
//! record order and stopping at each
//! decision, and the decided races of a
//! series are read from the record that walk
//! leaves, so no second winner rule and no
//! second counting walk stands in this
//! module. The standings the reading classes
//! by stand read in this module's own body
//! over that record, in the posture of the
//! spells module, and no tally helper is
//! consumed here.

use crate::championship::{count_series, Championship, SeriesCount};
use crate::series::Series;

/// The class of a decided series under DH-100, its
/// first reign read against its last reign.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReignendsClass {
    /// The first reign stands above the last reign.
    FirstLonger,
    /// The last reign stands above the first reign.
    LastLonger,
    /// The first reign and the last reign stand equal.
    Matched,
}

/// The classification entry of the reading, the
/// class of one series with its first reign and
/// its last reign stated beside the class, in
/// that order. It stands as None where the series
/// holds no winner, a series holding no winner
/// standing in no class under DH-100. The two
/// tallies and the reign standing open stand kept
/// in this body over the decided record the one
/// walk leaves, each reign closing into the
/// reigns standing collected at each decided race
/// after which the tallies stood level or the
/// winner's stood below, and the reign standing
/// open at the record's end closing into them
/// last, the first of the reigns standing as the
/// first reign and the last of them as the last
/// reign.
pub fn reignends_class(series: &Series) -> Option<(ReignendsClass, u64, u64)> {
    let count = count_series(series, &series.models[0]);
    class_of(&count)
}

fn class_of(count: &SeriesCount) -> Option<(ReignendsClass, u64, u64)> {
    let champion = count.champion?;
    let mut tallies = [0u64; 2];
    let mut reigns: Vec<u64> = Vec::new();
    let mut open: u64 = 0;
    for (_, side) in &count.decided {
        tallies[*side] += 1;
        if tallies[champion] > tallies[1 - champion] {
            open += 1;
        } else {
            if open > 0 {
                reigns.push(open);
            }
            open = 0;
        }
    }
    if open > 0 {
        reigns.push(open);
    }
    let first_reign = reigns.first().copied().unwrap_or(0);
    let last_reign = reigns.last().copied().unwrap_or(0);
    if first_reign > last_reign {
        return Some((ReignendsClass::FirstLonger, first_reign, last_reign));
    }
    if last_reign > first_reign {
        return Some((ReignendsClass::LastLonger, first_reign, last_reign));
    }
    Some((ReignendsClass::Matched, first_reign, last_reign))
}

/// Return the reignends report lines for one championship.
pub fn reignends_report(championship: &Championship) -> Vec<String> {
    let mut lines = vec!["reignends".to_string()];
    let mut first_longer: u64 = 0;
    let mut last_longer: u64 = 0;
    let mut matched: u64 = 0;
    let mut no_winner: u64 = 0;
    for (offset, series) in championship.series.iter().enumerate() {
        let count = count_series(series, &series.models[0]);
        let (class, first_reign, last_reign) = match class_of(&count) {
            Some(classed) => classed,
            None => {
                no_winner += 1;
                continue;
            }
        };
        match class {
            ReignendsClass::FirstLonger => {
                first_longer += 1;
                continue;
            }
            ReignendsClass::LastLonger => {
                last_longer += 1;
            }
            ReignendsClass::Matched => {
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
            "first reign {}, last reign {} over the decided record",
            first_reign, last_reign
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
        "reignends, {} series, {} first longer, {} last longer, {} matched, {} no winner",
        championship.series.len(),
        first_longer,
        last_longer,
        matched,
        no_winner
    ));
    lines
}
