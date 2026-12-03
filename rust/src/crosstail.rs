//! The crosstail reading of DH-78 and the
//! crosstail report of DH-79. The crosstail
//! of a decided series reads the last reign
//! of its winner against the first spell of
//! its winner, the last reign standing at
//! the count of the standings of the last
//! run of ahead standings of the winner over
//! the decided record and the first spell at
//! the count of the standings of the first
//! run of behind standings. A series is
//! classed reign longer where its last reign
//! stands above its first spell, spell longer
//! where its first spell stands above its
//! last reign, and matched where the two
//! stand equal. A series holding no winner
//! carries no last reign and no first spell
//! and stands in no class.

use crate::championship::{count_series, Championship, SeriesCount};
use crate::series::Series;

/// The class a decided series stands in under the crosstail
/// reading, set by the last reign of its winner against the
/// first spell of its winner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrosstailClass {
    /// The last reign stands above the first spell.
    ReignLonger,
    /// The first spell stands above the last reign.
    SpellLonger,
    /// The last reign and the first spell stand equal.
    Matched,
}

fn class_of(count: &SeriesCount) -> Option<(CrosstailClass, u64, u64)> {
    let champion = count.champion?;
    let mut tallies = [0u64; 2];
    let mut reigns: Vec<u64> = Vec::new();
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
            if run_sign > 0 {
                reigns.push(run_length);
            }
            if run_sign < 0 {
                spells.push(run_length);
            }
            run_sign = sign;
            run_length = if sign != 0 { 1 } else { 0 };
        }
    }
    if run_sign > 0 {
        reigns.push(run_length);
    }
    if run_sign < 0 {
        spells.push(run_length);
    }
    let last_reign = reigns.last().copied().unwrap_or(0);
    let first_spell = spells.first().copied().unwrap_or(0);
    if last_reign > first_spell {
        return Some((CrosstailClass::ReignLonger, last_reign, first_spell));
    }
    if first_spell > last_reign {
        return Some((CrosstailClass::SpellLonger, last_reign, first_spell));
    }
    Some((CrosstailClass::Matched, last_reign, first_spell))
}

/// The crosstail reading of one series, its
/// class and its last reign and first spell,
/// or None where the series holds no winner.
pub fn crosstail_class(series: &Series) -> Option<(CrosstailClass, u64, u64)> {
    let count = count_series(series, &series.models[0]);
    class_of(&count)
}

/// The crosstail report of one championship,
/// one section for each series classed spell
/// longer, in championship order.
pub fn crosstail_report(championship: &Championship) -> Vec<String> {
    let mut lines = vec!["crosstail".to_string()];
    let mut reign_longer: u64 = 0;
    let mut spell_longer: u64 = 0;
    let mut matched: u64 = 0;
    let mut no_winner: u64 = 0;
    for (offset, series) in championship.series.iter().enumerate() {
        let count = count_series(series, &series.models[0]);
        let (class, last_reign, first_spell) = match class_of(&count) {
            Some(triple) => triple,
            None => {
                no_winner += 1;
                continue;
            }
        };
        match class {
            CrosstailClass::ReignLonger => {
                reign_longer += 1;
                continue;
            }
            CrosstailClass::SpellLonger => {
                spell_longer += 1;
            }
            CrosstailClass::Matched => {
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
            "last reign {}, first spell {} over the decided record",
            last_reign, first_spell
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
        "crosstail, {} series, {} reign longer, {} spell longer, {} matched, {} no winner",
        championship.series.len(),
        reign_longer,
        spell_longer,
        matched,
        no_winner
    ));
    lines
}
