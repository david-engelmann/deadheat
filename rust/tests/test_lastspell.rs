//! Pins for DH-82 and DH-83 in the Round 42
//! section of CONTRACT.md. The discrimination
//! record of this file stands pin by pin, and
//! no blanket claim stands over it. The
//! lastspell reading, its library function,
//! and its command do not stand on the pre
//! round tree, so every pin in this file that
//! names the lastspell reading is absent there
//! at compile time. That absence is recorded
//! once here and is not a discrimination
//! claim. The discrimination each pin carries
//! is against the stated mutation of DH-82
//! beside it. Eight mutations are named for
//! the whole file. KK-1, the longest spell of
//! DH-50 standing in the last spell's place.
//! KK-2, the first spell standing in the last
//! spell's place. KK-3, the first reign
//! standing in the last spell's place. KK-4,
//! the behind count standing in the last
//! spell's place. KK-5, the classes exchanged,
//! a series whose last spell stands at two
//! or more standing single and a series whose
//! last spell stands at one standing held,
//! never behind standing unchanged. KK-6, the
//! report carrying its sections for the single
//! series instead of the held, the closing
//! standing as before. KK-7, the closing run
//! of DH-36 standing in the last spell's
//! place. KK-8, the first stand of DH-68
//! standing in the last spell's place.

mod shared;

use std::path::{Path, PathBuf};

use deadheat::championship::{load_championship_file, Championship};
use deadheat::json::JsonValue;
use deadheat::lastspell::{lastspell_class, lastspell_report, LastspellClass};
use deadheat::races::decide_winner;
use deadheat::series::Series;
use num_bigint::BigInt;
use shared::*;

const ALPHA: &str = "alpha-1";
const BETA: &str = "beta-1";

const ENROLLED: [&str; 33] = [
    "championship.json",
    "constructed-closing.json",
    "constructed-cluster.json",
    "constructed-comeback.json",
    "constructed-crosshead.json",
    "constructed-crossings.json",
    "constructed-crosstail.json",
    "constructed-deadlock.json",
    "constructed-depths.json",
    "constructed-distance.json",
    "constructed-firstreign.json",
    "constructed-firstspell.json",
    "constructed-firststand.json",
    "constructed-firststrike.json",
    "constructed-lastreign.json",
    "constructed-lastspell.json",
    "constructed-laststand.json",
    "constructed-lead.json",
    "constructed-leadchanges.json",
    "constructed-opening.json",
    "constructed-outset.json",
    "constructed-peak.json",
    "constructed-place.json",
    "constructed-rally.json",
    "constructed-recovery.json",
    "constructed-reigns.json",
    "constructed-spells.json",
    "constructed-streak.json",
    "constructed-tail.json",
    "constructed-tenure.json",
    "constructed-turns.json",
    "league-championship.json",
    "survey-championship.json",
];

fn attempt(model: &str, result: &str, finished: f64, tokens: Option<i64>) -> JsonValue {
    obj(vec![
        ("model", s(model)),
        ("environment", s("lane one")),
        ("result", s(result)),
        ("finished_at", f(finished)),
        (
            "tokens",
            match tokens {
                Some(count) => i(count),
                None => JsonValue::Null,
            },
        ),
        ("patch", s("a diff")),
    ])
}

fn attempt_two(model: &str, result: &str, finished: f64, tokens: Option<i64>) -> JsonValue {
    let mut value = attempt(model, result, finished, tokens);
    value = set(&value, "environment", s("lane two"));
    value
}

fn race_json(task: &str, attempts: Vec<JsonValue>) -> JsonValue {
    obj(vec![("task", s(task)), ("attempts", arr(attempts))])
}

fn clear_win(task: &str, winner: &str, loser: &str) -> JsonValue {
    race_json(
        task,
        vec![
            attempt(winner, "green", 100.0, Some(10)),
            attempt_two(loser, "red", 130.0, Some(20)),
        ],
    )
}

fn series_json(
    task: &str,
    models: Vec<&str>,
    wins_target: i64,
    races: Vec<JsonValue>,
) -> JsonValue {
    obj(vec![
        ("task", s(task)),
        ("models", arr(models.into_iter().map(s).collect::<Vec<_>>())),
        ("wins_target", i(wins_target)),
        ("races", arr(races)),
    ])
}

fn write_json(dir: &Path, name: &str, value: &JsonValue) -> PathBuf {
    std::fs::create_dir_all(dir).expect("create fixture directory");
    let path = dir.join(name);
    std::fs::write(&path, deadheat::json::dumps(value, None, true)).expect("write fixture file");
    path
}

fn championship_json(series_files: Vec<&str>) -> JsonValue {
    obj(vec![(
        "series",
        arr(series_files.iter().map(|name| s(name)).collect()),
    )])
}

fn load(dir: &Path) -> Championship {
    let (championship, defects) = load_championship_file(&dir.join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    championship.expect("load fixture championship")
}

fn load_example(name: &str) -> Championship {
    let (championship, defects) = load_championship_file(&examples().join(name));
    assert_eq!(defects, Vec::<String>::new());
    championship.expect("load example championship")
}

fn golden(name: &str) -> String {
    std::fs::read_to_string(examples().join(name)).expect("read golden file")
}

fn decided_record(series: &Series) -> Vec<usize> {
    let mut wins = [0u64; 2];
    let mut champion: Option<usize> = None;
    let mut decided: Vec<usize> = Vec::new();
    for race in &series.races {
        if champion.is_some() {
            break;
        }
        let (winner, _) = decide_winner(race);
        if let Some(seat) = winner {
            let side = if race.attempts[seat].model == series.models[0] {
                0
            } else {
                1
            };
            decided.push(side);
            wins[side] += 1;
            if BigInt::from(wins[side]) >= series.wins_target {
                champion = Some(side);
            }
        }
    }
    decided
}

fn winner_of(series: &Series) -> Option<usize> {
    let decided = decided_record(series);
    let target = series
        .wins_target
        .to_string()
        .parse::<usize>()
        .expect("target parses");
    let mut wins = [0usize; 2];
    for side in &decided {
        wins[*side] += 1;
    }
    if wins[0] >= target {
        Some(0)
    } else if wins[1] >= target {
        Some(1)
    } else {
        None
    }
}

fn enrolled() -> Vec<Championship> {
    ENROLLED.iter().map(|name| load_example(name)).collect()
}

fn ahead_flags(decided: &[usize], winner: usize) -> Vec<bool> {
    let mut tallies = [0usize; 2];
    let mut flags = Vec::new();
    for side in decided {
        tallies[*side] += 1;
        flags.push(tallies[winner] > tallies[1 - winner]);
    }
    flags
}

fn behind_flags(decided: &[usize], winner: usize) -> Vec<bool> {
    let mut tallies = [0usize; 2];
    let mut flags = Vec::new();
    for side in decided {
        tallies[*side] += 1;
        flags.push(tallies[winner] < tallies[1 - winner]);
    }
    flags
}

fn runs_of(flags: &[bool]) -> Vec<u64> {
    let mut runs = Vec::new();
    let mut current = 0u64;
    for flag in flags {
        if *flag {
            current += 1;
        } else if current > 0 {
            runs.push(current);
            current = 0;
        }
    }
    if current > 0 {
        runs.push(current);
    }
    runs
}

fn reigns_of(series: &Series) -> Vec<u64> {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&ahead_flags(&decided_record(series), winner))
}

fn spells_of(series: &Series) -> Vec<u64> {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&behind_flags(&decided_record(series), winner))
}

fn first_reign_of(series: &Series) -> u64 {
    reigns_of(series).into_iter().next().unwrap_or(0)
}

fn first_spell_of(series: &Series) -> u64 {
    spells_of(series).into_iter().next().unwrap_or(0)
}

fn last_spell_of(series: &Series) -> u64 {
    spells_of(series).into_iter().last().unwrap_or(0)
}

fn longest_spell_of(series: &Series) -> u64 {
    spells_of(series).into_iter().max().unwrap_or(0)
}

fn front_count_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    ahead_flags(&decided_record(series), winner)
        .iter()
        .filter(|flag| **flag)
        .count() as u64
}

fn behind_count_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    behind_flags(&decided_record(series), winner)
        .iter()
        .filter(|flag| **flag)
        .count() as u64
}

fn closing_run_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    let decided = decided_record(series);
    let mut run = 0u64;
    for side in decided.iter().rev() {
        if *side == winner {
            run += 1;
        } else {
            break;
        }
    }
    run
}

fn first_stand_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    let loser = 1 - winner;
    let decided = decided_record(series);
    let mut run = 0u64;
    for side in &decided {
        if *side == loser {
            run += 1;
        } else if run > 0 {
            break;
        }
    }
    run
}

#[test]
fn the_classification_reads_the_last_spell_of_the_winner() {
    // LS-1. The lastspell characterization pin
    // over the constructed pair. The first
    // drill seats birch as champion at a wins
    // target of six, winning six races to
    // four, its standings running behind,
    // level, behind, level, behind three
    // times over its last spell of three,
    // level, and ahead at the close, its last
    // spell at three, held. The second drill
    // seats ash as champion at the same
    // target and split, its standings running
    // behind, level, behind three times over
    // a spell of three, level, behind, level,
    // and ahead at the close, its last spell
    // at one, single. The pair shares the
    // wins split at six and four, the margin
    // at two, the front count at two, the
    // behind count at five, the level
    // standings at three, the first reign at
    // two, the longest reign at two, the last
    // reign at two, the first spell at one,
    // the longest spell at three, the changes
    // of hand at one, and the changes of
    // record at five, and parts at the last
    // spell alone within that family, parting
    // outside it at the closing run, at four
    // against three, and at the last stand,
    // at two against one. It asserts both
    // drills' classes and figures at the
    // module's entry and the neighbour figures
    // beside them. Fails under KK-1, the
    // longest spell of three standing as the
    // second drill's figure and classing it
    // held. Fails under KK-2, the first spell
    // of one standing as the first drill's
    // figure and classing it single. Fails
    // under KK-3, the first reign of two
    // standing as each drill's figure, the
    // first drill's figure moving and the
    // second drill classing held. Fails under
    // KK-4, the behind count of five standing
    // as each drill's figure and both figures
    // moving. Fails under KK-5, the exchange
    // classing the first drill single and
    // the second held. Fails under KK-7, the
    // closing runs of four and three standing
    // as the figures and both figures moving.
    // Fails under KK-8, the first stand of
    // one standing as each drill's figure and
    // classing both single. Passes under
    // KK-6, the entry standing outside the
    // report's sections.
    let championship = load_example("constructed-lastspell.json");
    let first = &championship.series[0];
    let second = &championship.series[1];
    assert_eq!(lastspell_class(first), Some((LastspellClass::Held, 3)));
    assert_eq!(lastspell_class(second), Some((LastspellClass::Single, 1)));
    assert_eq!(last_spell_of(first), 3);
    assert_eq!(longest_spell_of(first), 3);
    assert_eq!(first_spell_of(first), 1);
    assert_eq!(first_reign_of(first), 2);
    assert_eq!(first_stand_of(first), 1);
    assert_eq!(closing_run_of(first), 4);
    assert_eq!(last_spell_of(second), 1);
    assert_eq!(longest_spell_of(second), 3);
    assert_eq!(first_spell_of(second), 1);
    assert_eq!(first_reign_of(second), 2);
    assert_eq!(first_stand_of(second), 1);
    assert_eq!(closing_run_of(second), 3);
    assert_eq!(front_count_of(first), 2);
    assert_eq!(behind_count_of(first), 5);
    assert_eq!(front_count_of(second), 2);
    assert_eq!(behind_count_of(second), 5);
}

#[test]
fn the_survey_championship_closes_at_four_single_and_two_never_behind() {
    // LS-2. The survey championship's closing
    // line, asserting no held, four single,
    // and two never behind over its six
    // series. Fails under KK-3, the first
    // reigns moving the closing. Fails under
    // KK-5, the classes standing exchanged
    // over the field. Fails under KK-7, the
    // closing runs standing as the figures
    // and moving the closing. Fails under
    // KK-8, the first stands standing as the
    // figures and moving the closing. Passes
    // under KK-1 and KK-2, the longest and
    // first spells classing the survey series
    // as the last spells do. Passes under
    // KK-4, the behind counts classing the
    // survey series as the last spells do.
    // Passes under KK-6, the closing standing
    // as before while its sections move.
    let championship = load_example("survey-championship.json");
    let report = lastspell_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("lastspell, 6 series, 0 held, 4 single, 2 never behind, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![6, 0, 4, 2, 0]
    );
}

#[test]
fn the_league_championship_closes_at_five_single_and_five_never_behind() {
    // LS-3. The league championship's closing
    // line, asserting no held, five single,
    // and five never behind over its ten
    // series. Fails under KK-1, the longest
    // spells moving the closing. Fails under
    // KK-2, the first spells moving it. Fails
    // under KK-3, the first reigns moving it.
    // Fails under KK-4, the behind counts
    // moving it. Fails under KK-5, the classes
    // standing exchanged over the field.
    // Fails under KK-7, the closing runs
    // moving it. Fails under KK-8, the first
    // stands moving it. Passes under KK-6
    // alone among the variants, the closing
    // standing as before while its sections
    // move.
    let championship = load_example("league-championship.json");
    let report = lastspell_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("lastspell, 10 series, 0 held, 5 single, 5 never behind, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![10, 0, 5, 5, 0]
    );
}

#[test]
fn the_championship_example_closes_at_two_never_behind_with_no_section() {
    // LS-4. The championship example's closing
    // line, asserting two never behind and no
    // held or single over its two series, with
    // no section standing for either series.
    // Fails under KK-3, the first reigns
    // moving the closing. Fails under KK-7,
    // the closing runs moving it. Fails under
    // KK-8, the first stands moving it.
    // Passes under KK-1, KK-2, and KK-4, the
    // longest spells, the first spells, and
    // the behind counts standing at none as
    // the last spells do over both series.
    // Passes under KK-5, never behind standing
    // unchanged under the exchange at both
    // series. Passes under KK-6, the sections
    // standing for the single series and this
    // championship carrying none.
    let championship = load_example("championship.json");
    let report = lastspell_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("lastspell, 2 series, 0 held, 0 single, 2 never behind, 0 no winner")
    );
    let sections: Vec<&String> = report
        .iter()
        .filter(|line| line.starts_with("series ") && !line.starts_with("series winner"))
        .collect();
    assert_eq!(sections.len(), 0);
}

#[test]
fn the_constructed_depths_championship_closes_at_one_held_and_one_single() {
    // LS-5. The constructed depths
    // championship's closing line, asserting
    // one held and one single over its two
    // series, the first series standing held
    // and unbroken at a last spell of five
    // over its one spell. Fails under KK-3,
    // the first reigns moving the closing.
    // Fails under KK-4, the behind counts
    // moving it. Fails under KK-7, the closing
    // runs moving it. Passes under KK-1 and
    // KK-2, the longest and first spells
    // classing the depths series as the last
    // spells do. Passes under KK-5, the
    // exchange standing this pair at one held
    // and one single as before. Passes under
    // KK-8, the first stands classing the
    // depths series as the last spells do.
    // Passes under KK-6, the closing standing
    // as before.
    let championship = load_example("constructed-depths.json");
    let report = lastspell_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("lastspell, 2 series, 1 held, 1 single, 0 never behind, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 1, 1, 0, 0]
    );
}

#[test]
fn the_constructed_lastspell_championship_closes_at_one_held_and_one_single() {
    // LS-6. The constructed lastspell
    // championship's closing line, asserting
    // one held and one single over its two
    // series, the pair standing built for
    // this reading. Fails under KK-1, the
    // longest spell of three standing as the
    // second drill's figure and the pair
    // standing at two held. Fails under KK-2,
    // the first spell of one standing as the
    // first drill's figure and the pair
    // standing at two single. Fails under
    // KK-3, the first reign of two standing
    // as each drill's figure and the pair
    // standing at two held. Fails under KK-4,
    // the behind count of five standing as
    // each drill's figure and the pair
    // standing at two held. Fails under KK-7,
    // the closing runs of four and three
    // standing as the figures and the pair
    // standing at two held. Fails under KK-8,
    // the first stand of one standing as each
    // drill's figure and the pair standing at
    // two single. Passes under KK-5, the
    // exchange standing this pair at one held
    // and one single as before. Passes under
    // KK-6, the closing standing as before.
    let championship = load_example("constructed-lastspell.json");
    let report = lastspell_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("lastspell, 2 series, 1 held, 1 single, 0 never behind, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 1, 1, 0, 0]
    );
}

#[test]
fn the_first_drill_stands_held_at_a_last_spell_of_three() {
    // LS-7. The first drill's entry assertion.
    // The drill stands held at a last spell
    // of three, its spells standing at one
    // and three, and its longest spell
    // standing at three beside it. Fails
    // under KK-2, the first spell of one
    // standing as the figure and classing
    // the drill single. Fails under KK-3, the
    // first reign of two standing as the
    // figure and the figure moving. Fails
    // under KK-4, the behind count of five
    // standing as the figure and the figure
    // moving. Fails under KK-5, the exchange
    // classing the drill single. Fails under
    // KK-7, the closing run of four standing
    // as the figure and the figure moving.
    // Fails under KK-8, the first stand of
    // one standing as the figure and classing
    // the drill single. Passes under KK-1,
    // the longest spell standing at three as
    // the last spell does. Passes under KK-6,
    // the entry standing outside the report's
    // sections.
    let championship = load_example("constructed-lastspell.json");
    let series = &championship.series[0];
    assert_eq!(lastspell_class(series), Some((LastspellClass::Held, 3)));
    assert_eq!(last_spell_of(series), 3);
    assert_eq!(longest_spell_of(series), 3);
}

#[test]
fn the_second_drill_stands_single_at_a_last_spell_of_one() {
    // LS-8. The second drill's entry
    // assertion, the series standing single
    // at a last spell of one, its spells
    // standing at one, three, and one, and
    // its first stand standing at one beside
    // it. Fails under KK-1, the longest spell
    // of three standing as the figure and
    // classing the drill held. Fails under
    // KK-3, the first reign of two standing
    // as the figure and classing the drill
    // held. Fails under KK-4, the behind
    // count of five standing as the figure
    // and classing the drill held. Fails
    // under KK-5, the exchange classing the
    // drill held. Fails under KK-7, the
    // closing run of three standing as the
    // figure and classing the drill held.
    // Passes under KK-2, the first spell
    // standing at one as the last spell does.
    // Passes under KK-8, the first stand
    // standing at one as the last spell does.
    // Passes under KK-6, the entry standing
    // outside the report's sections.
    let championship = load_example("constructed-lastspell.json");
    let series = &championship.series[1];
    assert_eq!(lastspell_class(series), Some((LastspellClass::Single, 1)));
    assert_eq!(last_spell_of(series), 1);
    assert_eq!(longest_spell_of(series), 3);
    assert_eq!(first_stand_of(series), 1);
}

#[test]
fn the_peak_second_series_stands_held_at_a_last_spell_of_three() {
    // LS-9. The constructed peak championship's
    // second series standing held at a last
    // spell of three, its last spell standing
    // at its longest spell, its first spell,
    // its first reign, its behind count, and
    // its closing run, each standing at three
    // beside it, and its first stand standing
    // at four. Fails under KK-5, the exchange
    // classing the series single. Fails under
    // KK-8, the first stand of four standing
    // as the figure and the figure moving.
    // Passes under KK-1 and KK-2, the longest
    // spell and the first spell standing at
    // three as the last spell does. Passes
    // under KK-3, the first reign standing at
    // three as the last spell does. Passes
    // under KK-4 and KK-7, the behind count
    // and the closing run standing at three
    // as the last spell does. Passes under
    // KK-6, the entry standing outside the
    // report's sections.
    let championship = load_example("constructed-peak.json");
    let series = &championship.series[1];
    assert_eq!(lastspell_class(series), Some((LastspellClass::Held, 3)));
    assert_eq!(last_spell_of(series), 3);
    assert_eq!(first_reign_of(series), 3);
}

#[test]
fn the_last_spell_never_stands_above_the_longest_spell() {
    // LS-10. The theorem census of DH-82 over
    // the enrolled seventy five series, the
    // last spell of a series standing above
    // the longest spell of the series at no
    // series, each last run standing among
    // the runs the longest is taken over,
    // every series of the enrolment holding a
    // winner. Fails under KK-3, the first
    // reigns standing above the longest
    // spells at enrolled seats. Fails under
    // KK-4, the behind counts standing above
    // them there. Fails under KK-7, the
    // closing runs standing above them there.
    // Fails under KK-8, the first stands
    // standing above them there. Passes under
    // KK-1, the figure standing at the longest
    // spell itself and never above it. Passes
    // under KK-2, the first spell standing at
    // or below the longest spell at every
    // series. Passes under KK-5 and KK-6, the
    // census reading the figure alone at the
    // entry, where the classes and the
    // sections stand outside the count.
    let mut decided = 0;
    let mut violations = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (_, last_spell) = match lastspell_class(series) {
                Some(pair) => pair,
                None => continue,
            };
            decided += 1;
            if last_spell > longest_spell_of(series) {
                violations += 1;
            }
        }
    }
    assert_eq!(decided, 75);
    assert_eq!(violations, 0);
}

#[test]
fn the_last_spell_stands_at_the_behind_count_at_fifty_seven_series() {
    // LS-11. The shadow census of DH-82 over
    // the enrolled seventy five series, the
    // last spell of a series standing at the
    // whole of its behind count at exactly
    // fifty seven series, the last spell
    // exhausting the behind standings exactly
    // on the series whose behind standings
    // stand in one run or in none. Fails
    // under KK-3, the first reigns standing at
    // the behind counts at a different count.
    // Fails under KK-4, the figure standing at
    // the behind count itself at every series
    // and the count standing at seventy
    // five. Fails under KK-7, the closing
    // runs standing at the behind counts at a
    // different count. Fails under KK-8, the
    // first stands standing at the behind
    // counts at a different count. Passes
    // under KK-1 and KK-2, the longest and
    // first spells standing at the behind
    // counts at this count over the enrolment
    // as the last spells do at their seats.
    // Passes under KK-5 and KK-6, the census
    // reading the figure alone at the entry.
    let mut decided = 0;
    let mut at_count = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (_, last_spell) = match lastspell_class(series) {
                Some(pair) => pair,
                None => continue,
            };
            decided += 1;
            if last_spell == behind_count_of(series) {
                at_count += 1;
            }
        }
    }
    assert_eq!(decided, 75);
    assert_eq!(at_count, 57);
}

#[test]
fn a_series_at_a_wins_target_of_one_stands_never_behind() {
    // LS-12. The boundary pin of DH-82 at its
    // two seats. A fixture series standing at
    // a wins target of one, the winner taking
    // its only race, the reading's class
    // standing never behind with a last spell
    // of none. And a fixture series at a wins
    // target of two whose loser won the
    // second race while never standing ahead,
    // the champion leading, standing level,
    // and leading home, its first reign, its
    // closing run, and its first stand each
    // standing at one and its class standing
    // never behind at a last spell of none.
    // Fails under KK-3, the first reign of one
    // standing as the figure at both seats
    // and classing each series single. Fails
    // under KK-7, the closing run of one
    // standing as the figure at both seats.
    // Fails under KK-8, the first stand of one
    // standing as the second seat's figure
    // and classing it single. Passes under
    // KK-1, KK-2, and KK-4, the longest spells,
    // the first spells, and the behind counts
    // standing at none as the last spells do
    // at both seats. Passes under KK-5, never
    // behind standing unchanged under the
    // exchange. Passes under KK-6, the entries
    // standing outside the report's sections.
    let dir = temp_dir("lastspell-ls12");
    let series = series_json(
        "the lastspell target one fixture",
        vec![ALPHA, BETA],
        1,
        vec![clear_win("the lastspell target one fixture", ALPHA, BETA)],
    );
    write_json(&dir, "fixture-series.json", &series);
    write_json(
        &dir,
        "championship.json",
        &championship_json(vec!["fixture-series.json"]),
    );
    let championship = load(&dir);
    assert_eq!(
        lastspell_class(&championship.series[0]),
        Some((LastspellClass::NeverBehind, 0))
    );
    let dir = temp_dir("lastspell-ls12b");
    let series = series_json(
        "the lastspell level fixture",
        vec![ALPHA, BETA],
        2,
        vec![
            clear_win("the lastspell level fixture", ALPHA, BETA),
            clear_win("the lastspell level fixture", BETA, ALPHA),
            clear_win("the lastspell level fixture", ALPHA, BETA),
        ],
    );
    write_json(&dir, "fixture-series.json", &series);
    write_json(
        &dir,
        "championship.json",
        &championship_json(vec!["fixture-series.json"]),
    );
    let championship = load(&dir);
    let series = &championship.series[0];
    assert_eq!(
        lastspell_class(series),
        Some((LastspellClass::NeverBehind, 0))
    );
    assert_eq!(first_reign_of(series), 1);
    assert_eq!(closing_run_of(series), 1);
    assert_eq!(first_stand_of(series), 1);
}

#[test]
fn a_series_holding_no_winner_takes_no_class_and_no_section() {
    // LS-13. A fixture series standing at a
    // wins target of two holding no winner, the
    // winner taking its only race and the
    // series standing open, the reading
    // returning no class and no figure and the
    // report carrying no section for it, the
    // closing counting the series under no
    // winner alone. Falls under no variant. The
    // class is taken over the decided record
    // and an undecided series holds no decided
    // record to class, so every mutation of the
    // reading leaves its absence standing.
    let dir = temp_dir("lastspell-ls13");
    let series = series_json(
        "the lastspell open fixture",
        vec![ALPHA, BETA],
        2,
        vec![clear_win("the lastspell open fixture", ALPHA, BETA)],
    );
    write_json(&dir, "fixture-series.json", &series);
    write_json(
        &dir,
        "championship.json",
        &championship_json(vec!["fixture-series.json"]),
    );
    let championship = load(&dir);
    assert_eq!(lastspell_class(&championship.series[0]), None);
    assert_eq!(
        lastspell_report(&championship),
        vec![
            "lastspell".to_string(),
            "lastspell, 1 series, 0 held, 0 single, 0 never behind, 1 no winner".to_string(),
        ]
    );
}

#[test]
fn a_championship_holding_no_series_stands_refused_at_the_load() {
    // LS-14. The empty report form pin. A
    // championship holding no series at all
    // stands refused at the load, the empty
    // series list drawing the one defect
    // field series holds no series files, so
    // no championship stands for a report to
    // stand over. The pin falls under no
    // mutation of the eight, no series
    // standing in the championship for any
    // mutation to read, and it stands in the
    // roster so the load boundary of DH-83
    // stands pinned in words.
    let dir = temp_dir("lastspell-ls14");
    write_json(&dir, "championship.json", &championship_json(vec![]));
    let (championship, defects) = load_championship_file(&dir.join("championship.json"));
    assert_eq!(championship, None);
    assert_eq!(
        defects,
        vec!["field series holds no series files".to_string()]
    );
}

#[test]
fn the_depths_sections_stand_in_the_family_form() {
    // LS-15. The constructed depths
    // championship's sections pin. The first
    // series stands under the held sections,
    // its figure line standing at a last
    // spell of five, and the whole report
    // standing byte equal to the golden the
    // family keeps. Fails under KK-3, the
    // first reigns moving the closing inside
    // the golden. Fails under KK-4, the behind
    // counts moving it. Fails under KK-5, the
    // exchange classing the first series
    // single and its section falling away.
    // Fails under KK-6, the sections standing
    // for the single second series instead.
    // Fails under KK-7, the closing runs
    // moving the closing inside the golden.
    // Fails under KK-8, the first stands
    // moving the closing inside the golden.
    // Passes under KK-1 and KK-2, the longest
    // and first spells classing the depths
    // series as the last spells do and the
    // sections standing as before.
    let championship = load_example("constructed-depths.json");
    let report = lastspell_report(&championship);
    let sections: Vec<&String> = report
        .iter()
        .filter(|line| line.starts_with("series ") && !line.starts_with("series winner"))
        .collect();
    assert_eq!(sections.len(), 1);
    assert!(sections[0].starts_with("series 1,"));
    let figure_lines: Vec<&String> = report
        .iter()
        .filter(|line| line.starts_with("last spell "))
        .collect();
    assert_eq!(figure_lines.len(), 1);
    for line in &figure_lines {
        assert_eq!(line.as_str(), "last spell 5 over the decided record");
    }
    assert_eq!(
        report.join("\n") + "\n",
        golden("constructed-depths-lastspell.txt")
    );
}

#[test]
fn the_last_spell_stands_at_one_at_thirty_two_series() {
    // LS-16. The last spell census of DH-82
    // over the enrolled seventy five series,
    // the last spell standing at one at
    // exactly thirty two series. Fails
    // under KK-1, the longest spells standing
    // at one at a different count. Fails under
    // KK-2, the first spells standing at one at
    // a different count. Fails under KK-3, the
    // first reigns standing at one at a
    // different count. Fails under KK-4, the
    // behind counts standing at one at a
    // different count. Fails under KK-7, the
    // closing runs standing at one at a
    // different count. Fails under KK-8, the
    // first stands standing at one at a
    // different count. Passes under KK-5 and
    // KK-6, the census reading the figure
    // alone at the entry, where the classes
    // and the sections stand outside the
    // count.
    let mut decided = 0;
    let mut at_one = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (_, last_spell) = match lastspell_class(series) {
                Some(pair) => pair,
                None => continue,
            };
            decided += 1;
            if last_spell == 1 {
                at_one += 1;
            }
        }
    }
    assert_eq!(decided, 75);
    assert_eq!(at_one, 32);
}

#[test]
fn the_enrolled_championships_close_at_seventeen_held_thirty_two_single_and_twenty_six_never_behind(
) {
    // LS-17. The aggregate closing pin of
    // DH-83 over the enrolled thirty three
    // championships, the closings summed at
    // seventy five series, seventeen held,
    // thirty two single, twenty six never
    // behind, and no series holding no winner.
    // Fails under KK-1, the longest spells
    // moving the sums. Fails under KK-2, the
    // first spells moving them. Fails under
    // KK-3, the first reigns moving them.
    // Fails under KK-4, the behind counts
    // moving them. Fails under KK-5, the
    // classes standing exchanged over the
    // field. Fails under KK-7, the closing
    // runs moving them. Fails under KK-8, the
    // first stands moving them. Passes under
    // KK-6 alone among the variants, the
    // closing standing as before at every
    // championship while its sections move.
    let mut totals = vec![0; 5];
    for championship in enrolled() {
        let report = lastspell_report(&championship);
        let counts = closing_counts(report.last().expect("a closing"));
        for (index, count) in counts.iter().enumerate() {
            totals[index] += count;
        }
    }
    assert_eq!(totals, vec![75, 17, 32, 26, 0]);
}

#[test]
fn the_peak_second_series_section_spans_its_record() {
    // LS-18. The span pin over the constructed
    // peak championship's report, the second
    // series' section standing in the report
    // with its figure line at a last spell of
    // three, and the series' decided races
    // standing in the section in record order.
    // The pin reads the second series' seat
    // alone and asserts nothing of the first
    // series' section. Fails under KK-5, the
    // exchange classing the series single and
    // its section falling away. Fails under
    // KK-6, the sections standing for the
    // single series instead and the second
    // series drawing none. Fails under KK-8,
    // the first stand of four standing as the
    // figure and its figure line moving to
    // four. Passes under KK-1, KK-2, KK-3,
    // KK-4, and KK-7, the substituted figures
    // classing the series held as the last
    // spell does and its section standing as
    // before.
    let championship = load_example("constructed-peak.json");
    let report = lastspell_report(&championship);
    let joined = report.join("\n");
    let sections: Vec<&String> = report
        .iter()
        .filter(|line| line.starts_with("series ") && !line.starts_with("series winner"))
        .collect();
    let second = sections
        .iter()
        .filter(|line| line.starts_with("series 2,"))
        .count();
    assert_eq!(second, 1);
    assert!(joined.contains("last spell 3 over the decided record"));
    let series = &championship.series[1];
    let decided = decided_record(series).len();
    for place in 1..=decided {
        assert!(
            joined.contains(&format!("race {place},")),
            "the section carries race place {place}"
        );
    }
}

#[test]
fn the_last_spell_stands_at_none_at_twenty_six_series() {
    // LS-19. The nought census of DH-82 over
    // the enrolled seventy five series, the
    // last spell standing at none at exactly
    // twenty six series. Fails under KK-3, the
    // first reigns standing at none at a
    // different count. Fails under KK-7, the
    // closing runs standing at none at a
    // different count. Fails under KK-8, the
    // first stands standing at none at a
    // different count. Passes under KK-1, the
    // longest spells standing at none at the
    // same twenty six seats the last spells
    // do. Passes under KK-2 and KK-4, the first
    // spells and the behind counts standing
    // at none at the same seats. Passes under
    // KK-5 and KK-6, the census reading the
    // figure alone at the entry, where the
    // classes and the sections stand outside
    // the count.
    let mut decided = 0;
    let mut at_none = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (_, last_spell) = match lastspell_class(series) {
                Some(pair) => pair,
                None => continue,
            };
            decided += 1;
            if last_spell == 0 {
                at_none += 1;
            }
        }
    }
    assert_eq!(decided, 75);
    assert_eq!(at_none, 26);
}

#[test]
fn the_last_spell_stands_at_the_longest_spell_at_sixty_five_series() {
    // LS-20. The longest census of DH-82 over
    // the enrolled seventy five series, the
    // last spell of a series standing at the
    // longest spell of the series at exactly
    // sixty five series, the reading's last
    // run standing at the family's greatest
    // run of behind standings at ten seats
    // short of the whole field. Fails under
    // KK-1, the figure standing at the longest
    // spell at every series and the count
    // standing at seventy five. Fails under
    // KK-2, the first spells standing at the
    // longest spells at a smaller count. Fails
    // under KK-3, the first reigns standing at
    // the longest spells at a different count.
    // Fails under KK-4, the behind counts
    // standing at the longest spells at a
    // different count. Fails under KK-7, the
    // closing runs standing at the longest
    // spells at a different count. Fails under
    // KK-8, the first stands standing at the
    // longest spells at a different count.
    // Passes under KK-5 and KK-6, the census
    // reading the figure alone at the entry,
    // where the classes and the sections stand
    // outside the count.
    let mut decided = 0;
    let mut at_longest = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (_, last_spell) = match lastspell_class(series) {
                Some(pair) => pair,
                None => continue,
            };
            decided += 1;
            if last_spell == longest_spell_of(series) {
                at_longest += 1;
            }
        }
    }
    assert_eq!(decided, 75);
    assert_eq!(at_longest, 65);
}
