//! The spell ends reading of DH-102 and the
//! spellends report of DH-103. The reading
//! classes each decided series by the first
//! spell of its winner read against the last
//! spell of its winner over the decided
//! record, the first spell standing as the
//! count of decided races in the first run
//! of behind standings of the winner and the
//! last spell as the count of decided races
//! in the last such run, a spell standing as
//! a run of consecutive decided races after
//! each of which the winner's tally of race
//! wins stood below the loser's. A series
//! whose first spell stands above its last
//! spell stands first longer, a series whose
//! last spell stands above its first spell
//! stands last longer, and a series whose
//! two ends stand equal stands matched. A
//! series holding no winner stands in no
//! class. One section stands for each series
//! standing last longer, naming its decided
//! races in race order, the first spell and
//! the last spell of the series, and its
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
//! reigns module, and no tally helper is
//! consumed here.

use crate::championship::{count_series, Championship, SeriesCount};
use crate::series::Series;

/// The class of a decided series under DH-102, its
/// first spell read against its last spell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellendsClass {
    /// The first spell stands above the last spell.
    FirstLonger,
    /// The last spell stands above the first spell.
    LastLonger,
    /// The first spell and the last spell stand equal.
    Matched,
}

/// The classification entry of the reading, the
/// class of one series with its first spell and
/// its last spell stated beside the class, in
/// that order. It stands as None where the series
/// holds no winner, a series holding no winner
/// standing in no class under DH-102. The two
/// tallies and the spell standing open stand kept
/// in this body over the decided record the one
/// walk leaves, each spell closing into the
/// spells standing collected at each decided race
/// after which the tallies stood level or the
/// winner's stood above, and the spell standing
/// open at the record's end closing into them
/// last, the first of the spells standing as the
/// first spell and the last of them as the last
/// spell.
pub fn spellends_class(series: &Series) -> Option<(SpellendsClass, u64, u64)> {
    let count = count_series(series, &series.models[0]);
    class_of(&count)
}

fn class_of(count: &SeriesCount) -> Option<(SpellendsClass, u64, u64)> {
    let champion = count.champion?;
    let mut tallies = [0u64; 2];
    let mut spells: Vec<u64> = Vec::new();
    let mut open: u64 = 0;
    for (_, side) in &count.decided {
        tallies[*side] += 1;
        if tallies[champion] < tallies[1 - champion] {
            open += 1;
        } else {
            if open > 0 {
                spells.push(open);
            }
            open = 0;
        }
    }
    if open > 0 {
        spells.push(open);
    }
    let first_spell = spells.first().copied().unwrap_or(0);
    let last_spell = spells.last().copied().unwrap_or(0);
    if first_spell > last_spell {
        return Some((SpellendsClass::FirstLonger, first_spell, last_spell));
    }
    if last_spell > first_spell {
        return Some((SpellendsClass::LastLonger, first_spell, last_spell));
    }
    Some((SpellendsClass::Matched, first_spell, last_spell))
}

/// Return the spellends report lines for one championship.
pub fn spellends_report(championship: &Championship) -> Vec<String> {
    let mut lines = vec!["spellends".to_string()];
    let mut first_longer: u64 = 0;
    let mut last_longer: u64 = 0;
    let mut matched: u64 = 0;
    let mut no_winner: u64 = 0;
    for (offset, series) in championship.series.iter().enumerate() {
        let count = count_series(series, &series.models[0]);
        let (class, first_spell, last_spell) = match class_of(&count) {
            Some(classed) => classed,
            None => {
                no_winner += 1;
                continue;
            }
        };
        match class {
            SpellendsClass::FirstLonger => {
                first_longer += 1;
                continue;
            }
            SpellendsClass::LastLonger => {
                last_longer += 1;
            }
            SpellendsClass::Matched => {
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
            "first spell {}, last spell {} over the decided record",
            first_spell, last_spell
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
        "spellends, {} series, {} first longer, {} last longer, {} matched, {} no winner",
        championship.series.len(),
        first_longer,
        last_longer,
        matched,
        no_winner
    ));
    lines
}
