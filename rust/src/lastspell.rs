//! The lastspell reading of DH-82 and the
//! lastspell report of DH-83. The lastspell
//! of a decided series reads the last spell
//! of its winner, the last spell standing at
//! the count of the standings of the last
//! run of behind standings of the winner over
//! the decided record. A series is classed
//! held where its last spell stands at two
//! or more, single where it stands at one,
//! and never behind where it stands at none.
//! A series holding no winner carries no
//! last spell and stands in no class.

use crate::championship::{count_series, Championship, SeriesCount};
use crate::series::Series;

/// The class a decided series stands in under the lastspell
/// reading, set by the count of the standings in the last run of
/// behind standings of its winner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LastspellClass {
    /// The last spell stands at two or more.
    Held,
    /// The last spell stands at one.
    Single,
    /// The last spell stands at none, so the winner never stood behind.
    NeverBehind,
}

fn class_of(count: &SeriesCount) -> Option<(LastspellClass, u64)> {
    let champion = count.champion?;
    let mut tallies = [0u64; 2];
    let mut spells: Vec<u64> = Vec::new();
    let mut run_sign: i64 = 0;
    let mut run_length: u64 = 0;
    for (_, side) in &count.decided {
        tallies[*side] += 1;
        let diff = tallies[champion] as i64 - tallies[1 - champion] as i64;
        let sign = if diff > 0 {
            1
        } else if diff < 0 {
            -1
        } else {
            0
        };
        if sign != 0 && sign == run_sign {
            run_length += 1;
        } else {
            if run_sign < 0 {
                spells.push(run_length);
            }
            run_sign = sign;
            run_length = if sign != 0 { 1 } else { 0 };
        }
    }
    if run_sign < 0 {
        spells.push(run_length);
    }
    let last_spell = spells.last().copied().unwrap_or(0);
    if last_spell >= 2 {
        return Some((LastspellClass::Held, last_spell));
    }
    if last_spell == 1 {
        return Some((LastspellClass::Single, last_spell));
    }
    Some((LastspellClass::NeverBehind, last_spell))
}

/// The lastspell reading of one series, its
/// class and its last spell, or None where
/// the series holds no winner.
pub fn lastspell_class(series: &Series) -> Option<(LastspellClass, u64)> {
    let count = count_series(series, &series.models[0]);
    class_of(&count)
}

/// The lastspell report of one championship,
/// one section for each series classed held,
/// in championship order.
pub fn lastspell_report(championship: &Championship) -> Vec<String> {
    let mut lines = vec!["lastspell".to_string()];
    let mut held: u64 = 0;
    let mut single: u64 = 0;
    let mut never_behind: u64 = 0;
    let mut no_winner: u64 = 0;
    for (offset, series) in championship.series.iter().enumerate() {
        let count = count_series(series, &series.models[0]);
        let (class, last_spell) = match class_of(&count) {
            Some(pair) => pair,
            None => {
                no_winner += 1;
                continue;
            }
        };
        match class {
            LastspellClass::Held => {
                held += 1;
            }
            LastspellClass::Single => {
                single += 1;
                continue;
            }
            LastspellClass::NeverBehind => {
                never_behind += 1;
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
        lines.push(format!("last spell {} over the decided record", last_spell));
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
        "lastspell, {} series, {} held, {} single, {} never behind, {} no winner",
        championship.series.len(),
        held,
        single,
        never_behind,
        no_winner
    ));
    lines
}
