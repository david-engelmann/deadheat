//! Pins for DH-88 and DH-89 in the Round 45
//! section of CONTRACT.md. The discrimination
//! record of this file stands pin by pin, and
//! no blanket claim stands over it. The
//! crossclash reading, its library function,
//! and its command do not stand on the pre
//! round tree, so every pin in this file that
//! names the crossclash reading is absent
//! there at compile time. That absence is
//! recorded once here and is not a
//! discrimination claim. The discrimination
//! each pin carries is against the stated
//! mutation of DH-88 beside it. Eight
//! mutations are named for the whole file.
//! NN-1, the closing run of DH-36 standing as
//! the first figure in the first strike's
//! place. NN-2, the first stand of DH-84
//! standing as the second figure in the last
//! stand's place. NN-3, the first reign of
//! DH-72 standing as the first figure. NN-4,
//! the first spell of DH-72 standing as the
//! second figure. NN-5, the classes exchanged,
//! a series whose first strike stands above
//! its last stand standing stand longer and
//! a series whose last stand stands above
//! its first strike standing strike longer,
//! matched standing unchanged. NN-6, the
//! report carrying its sections for the
//! strike longer series instead of the stand
//! longer. NN-7, the longest run of race wins
//! of the winner standing as the first figure.
//! NN-8, the longest run of race wins of the
//! loser standing as the second figure.

mod shared;

use std::path::{Path, PathBuf};

use deadheat::championship::{load_championship_file, Championship};
use deadheat::crossclash::{crossclash_class, crossclash_report, CrossclashClass};
use deadheat::json::JsonValue;
use deadheat::races::decide_winner;
use deadheat::series::Series;
use num_bigint::BigInt;
use shared::*;

const ALPHA: &str = "alpha-1";
const BETA: &str = "beta-1";

const ENROLLED: [&str; 36] = [
    "championship.json",
    "constructed-closing.json",
    "constructed-cluster.json",
    "constructed-comeback.json",
    "constructed-crossclash.json",
    "constructed-crosshead.json",
    "constructed-crossings.json",
    "constructed-crosstail.json",
    "constructed-deadlock.json",
    "constructed-depths.json",
    "constructed-distance.json",
    "constructed-firstclash.json",
    "constructed-firstreign.json",
    "constructed-firstspell.json",
    "constructed-firststand.json",
    "constructed-firststrike.json",
    "constructed-lastclash.json",
    "constructed-laststand.json",
    "constructed-lastreign.json",
    "constructed-lastspell.json",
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

fn first_run(flags: &[bool]) -> u64 {
    let mut run = 0u64;
    let mut started = false;
    for flag in flags {
        if *flag {
            started = true;
            run += 1;
        } else if started {
            break;
        }
    }
    run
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

fn winner_flags(decided: &[usize], winner: usize) -> Vec<bool> {
    decided.iter().map(|side| *side == winner).collect()
}

fn loser_flags(decided: &[usize], winner: usize) -> Vec<bool> {
    decided.iter().map(|side| *side != winner).collect()
}

fn first_reign_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    first_run(&ahead_flags(&decided_record(series), winner))
}

fn first_spell_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    first_run(&behind_flags(&decided_record(series), winner))
}

fn first_strike_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&winner_flags(&decided_record(series), winner))
        .into_iter()
        .next()
        .unwrap_or(0)
}

fn first_stand_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&loser_flags(&decided_record(series), winner))
        .into_iter()
        .next()
        .unwrap_or(0)
}

fn closing_run_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&winner_flags(&decided_record(series), winner))
        .into_iter()
        .last()
        .unwrap_or(0)
}

fn last_stand_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&loser_flags(&decided_record(series), winner))
        .into_iter()
        .last()
        .unwrap_or(0)
}

fn longest_winner_run_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&winner_flags(&decided_record(series), winner))
        .into_iter()
        .max()
        .unwrap_or(0)
}

fn longest_loser_run_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&loser_flags(&decided_record(series), winner))
        .into_iter()
        .max()
        .unwrap_or(0)
}

#[test]
fn the_constructed_pair_classes_its_drills_at_their_first_and_last_figures() {
    // CC-1. The pair classification pin over
    // the constructed crossclash championship.
    // Drill A seats birch as champion at a wins
    // target of five, winning five races to
    // four over the sequence LLLWLWWWW, its
    // first strike at one and its last stand
    // at one, matched. Drill B seats ash as
    // champion at the same target and split
    // over LLLWWLWWW, its first strike at two
    // and its last stand at one, strike
    // longer. The pair shares its tally family
    // whole and parts at the first strike alone
    // within that family. Fails under NN-1,
    // the closing runs standing at four and
    // three in the first strikes' place and
    // drill A classing strike longer there.
    // Fails under NN-2, the first stands
    // standing at three over both drills in
    // the last stands' place and drill A
    // classing stand longer there. Fails under
    // NN-3, the first reigns standing at one
    // over both drills and drill B classing
    // matched there. Fails under NN-4, the
    // first spells standing at seven over both
    // drills and both classing stand longer
    // there. Fails under NN-5, the exchange
    // classing drill B stand longer. Fails
    // under NN-7, the longest runs standing at
    // four and three and drill A classing
    // strike longer there. Fails under NN-8,
    // the longest stands standing at three
    // over both drills and drill A classing
    // stand longer there. Passes under NN-6,
    // the entries standing outside the report's
    // sections.
    let championship = load_example("constructed-crossclash.json");
    let first = &championship.series[0];
    let second = &championship.series[1];
    assert_eq!(
        crossclash_class(first),
        Some((CrossclashClass::Matched, 1, 1))
    );
    assert_eq!(
        crossclash_class(second),
        Some((CrossclashClass::StrikeLonger, 2, 1))
    );
}

#[test]
fn the_survey_championship_closes_at_three_strike_longer_two_stand_longer_and_one_matched() {
    // CC-2. The survey championship's closing
    // line, asserting three strike longer, two
    // stand longer, and one matched over its
    // six series. Fails under NN-1, NN-2,
    // NN-4, NN-5, and NN-7, the closing runs,
    // the first stands, the first spells, the
    // exchange, and the longest runs classing
    // the survey series apart from their
    // crossclash classes there. Passes under
    // NN-3, the first reigns classing the
    // survey series as their first strikes do.
    // Passes under NN-6, the closing standing
    // as before while its sections move.
    // Passes under NN-8, the longest stands
    // classing the survey series as their
    // last stands do.
    let championship = load_example("survey-championship.json");
    let report = crossclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("crossclash, 6 series, 3 strike longer, 2 stand longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![6, 3, 2, 1, 0]
    );
}

#[test]
fn the_league_championship_closes_at_six_strike_longer_one_stand_longer_and_three_matched() {
    // CC-3. The league championship's closing
    // line, asserting six strike longer, one
    // stand longer, and three matched over its
    // ten series. Fails under NN-2, NN-3,
    // NN-4, NN-5, NN-7, and NN-8, the first
    // stands, the first reigns, the first
    // spells, the exchange, the longest runs,
    // and the longest stands classing the
    // league series apart from their
    // crossclash classes there. Passes under
    // NN-1, the closing runs classing the
    // league series as their first strikes do.
    // Passes under NN-6, the closing standing
    // as before while its sections move.
    let championship = load_example("league-championship.json");
    let report = crossclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("crossclash, 10 series, 6 strike longer, 1 stand longer, 3 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![10, 6, 1, 3, 0]
    );
}

#[test]
fn the_championship_example_closes_at_two_strike_longer_with_no_section() {
    // CC-4. The championship example's closing
    // line and its sections, asserting two
    // strike longer over its two series, with
    // no section standing for either series,
    // neither standing stand longer. Fails
    // under NN-1, the closing run of one at
    // its first series standing in the first
    // strike's place and classing it matched.
    // Fails under NN-5, the exchange classing
    // both series stand longer and drawing
    // their sections. Fails under NN-6, the
    // sections standing for the strike longer
    // series and both series drawing sections
    // there. Passes under NN-2, the first
    // stands standing at the last stands at
    // both series. Passes under NN-3, its
    // first series' first reign of four
    // classing it strike longer as its first
    // strike does. Passes under NN-4, the
    // first spells standing at none at both
    // series. Passes under NN-7, the longest
    // runs standing at the first strikes at
    // both series. Passes under NN-8, the
    // longest stands standing at the last
    // stands at both series.
    let championship = load_example("championship.json");
    let report = crossclash_report(&championship);
    assert_eq!(
        report,
        vec![
            "crossclash".to_string(),
            "crossclash, 2 series, 2 strike longer, 0 stand longer, 0 matched, 0 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn the_constructed_depths_championship_closes_at_two_matched() {
    // CC-5. The constructed depths
    // championship's closing line, asserting
    // two matched over its two series. Fails
    // under NN-1, its closing runs standing at
    // three and two and classing both series
    // strike longer. Fails under NN-2, its
    // first series' first stand of two
    // standing in the last stand's place and
    // classing it stand longer. Fails under
    // NN-4, its first series' first spell of
    // five standing in the last stand's place
    // and classing it stand longer. Fails
    // under NN-7, its longest runs standing at
    // three and two as their closing runs do
    // and classing both series strike longer.
    // Fails under NN-8, its first series'
    // longest stand of two standing in the
    // last stand's place and classing it stand
    // longer. Passes under NN-3, its first
    // reigns standing at one over both series
    // as their first strikes do. Passes under
    // NN-5, matched standing unchanged under
    // the exchange. Passes under NN-6, the
    // closing standing as before.
    let championship = load_example("constructed-depths.json");
    let report = crossclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("crossclash, 2 series, 0 strike longer, 0 stand longer, 2 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 0, 0, 2, 0]
    );
}

#[test]
fn the_constructed_crossclash_championship_closes_at_one_strike_longer_and_one_matched() {
    // CC-6. The constructed crossclash
    // championship's closing line, asserting
    // one strike longer and one matched over
    // its two series, the pair standing built
    // for this reading. Fails under NN-1,
    // NN-2, NN-3, NN-4, NN-5, NN-7, and NN-8,
    // the closing runs, the first stands, the
    // first reigns, the first spells, the
    // exchange, the longest runs, and the
    // longest stands classing the two drills
    // apart from their crossclash classes
    // there. Passes under NN-6, the closing
    // standing as before while its sections
    // move.
    let championship = load_example("constructed-crossclash.json");
    let report = crossclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("crossclash, 2 series, 1 strike longer, 0 stand longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 1, 0, 1, 0]
    );
}

#[test]
fn the_first_drill_stands_matched_at_a_first_strike_of_one_and_a_last_stand_of_one() {
    // CC-7. The first drill's entry assertion.
    // The drill stands matched at a first
    // strike of one and a last stand of one,
    // its closing run standing at four, its
    // first stand at three, and its longest
    // run and longest stand at four and three.
    // Fails under NN-1, its closing run of
    // four standing as the first figure and
    // classing it strike longer. Fails under
    // NN-2, its first stand of three standing
    // as the second figure and classing it
    // stand longer. Fails under NN-4, its
    // first spell of seven standing as the
    // second figure and classing it stand
    // longer. Fails under NN-7, its longest
    // run of four standing as the first figure
    // and classing it strike longer. Fails
    // under NN-8, its longest stand of three
    // standing as the second figure and
    // classing it stand longer. Passes under
    // NN-3, its first reign standing at one as
    // its first strike does. Passes under
    // NN-5, matched standing unchanged under
    // the exchange. Passes under NN-6, the
    // entry standing outside the report's
    // sections.
    let championship = load_example("constructed-crossclash.json");
    let series = &championship.series[0];
    assert_eq!(
        crossclash_class(series),
        Some((CrossclashClass::Matched, 1, 1))
    );
    assert_eq!(first_strike_of(series), 1);
    assert_eq!(last_stand_of(series), 1);
}

#[test]
fn the_second_drill_stands_strike_longer_at_a_first_strike_of_two_and_a_last_stand_of_one() {
    // CC-8. The second drill's entry
    // assertion, the series standing strike
    // longer at a first strike of two and a
    // last stand of one, its closing run at
    // three, its first stand at three, its
    // first reign at one, its first spell at
    // seven, and its longest stand at three.
    // Fails under NN-1, its closing run of
    // three standing as the first figure and
    // its figures standing apart there. Fails
    // under NN-2, its first stand of three
    // standing as the second figure and
    // classing it matched. Fails under NN-3,
    // its first reign of one standing as the
    // first figure and classing it matched.
    // Fails under NN-4, its first spell of
    // seven standing as the second figure and
    // classing it stand longer. Fails under
    // NN-5, the exchange classing it stand
    // longer. Fails under NN-7, its longest
    // run of three standing as the first
    // figure and its figures standing apart
    // there. Fails under NN-8, its longest
    // stand of three standing as the second
    // figure and classing it matched. Passes
    // under NN-6, the entry standing outside
    // the report's sections.
    let championship = load_example("constructed-crossclash.json");
    let series = &championship.series[1];
    assert_eq!(
        crossclash_class(series),
        Some((CrossclashClass::StrikeLonger, 2, 1))
    );
    assert_eq!(first_strike_of(series), 2);
    assert_eq!(last_stand_of(series), 1);
    assert_eq!(first_reign_of(series), 1);
    assert_eq!(first_spell_of(series), 7);
}

#[test]
fn the_championship_examples_first_series_stands_strike_longer_at_two_and_one() {
    // CC-9. The championship example's first
    // series seat, the series standing strike
    // longer at a first strike of two and a
    // last stand of one, its closing run at
    // one, its first stand at one, its first
    // reign at four, its first spell at none,
    // and its longest runs at two and one.
    // Fails under NN-1, its closing run of one
    // standing as the first figure and
    // classing it matched. Fails under NN-3,
    // its first reign of four standing as the
    // first figure and its figures standing
    // apart there. Fails under NN-4, its first
    // spell of none standing as the second
    // figure and its figures standing apart
    // there. Fails under NN-5, the exchange
    // classing it stand longer. Passes under
    // NN-2, its first stand standing at one as
    // its last stand does. Passes under NN-6,
    // the entry standing outside the report's
    // sections. Passes under NN-7, its longest
    // run standing at two as its first strike
    // does. Passes under NN-8, its longest
    // stand standing at one as its last stand
    // does.
    let championship = load_example("championship.json");
    let series = &championship.series[0];
    assert_eq!(
        crossclash_class(series),
        Some((CrossclashClass::StrikeLonger, 2, 1))
    );
    assert_eq!(first_strike_of(series), 2);
    assert_eq!(last_stand_of(series), 1);
    assert_eq!(closing_run_of(series), 1);
    assert_eq!(first_stand_of(series), 1);
    assert_eq!(first_reign_of(series), 4);
    assert_eq!(first_spell_of(series), 0);
    assert_eq!(longest_winner_run_of(series), 2);
    assert_eq!(longest_loser_run_of(series), 1);
}

#[test]
fn no_series_standing_in_a_run_stands_stand_longer_or_matched() {
    // CC-10. The stopping rule census of
    // DH-89 over the enrolled eighty one
    // series, the series standing in a run
    // under DH-64, the winner's race wins
    // standing in a single run over the
    // decided record, standing at thirteen
    // series, and no series among them
    // standing stand longer or matched under
    // DH-88, every one standing strike
    // longer. Fails under NN-3, the first
    // reigns classing five of them stand
    // longer and two of them matched there.
    // Fails under NN-4, the first spells
    // classing two of them stand longer and
    // three of them matched there. Fails under
    // NN-5, the exchange classing all thirteen
    // stand longer there. Passes under NN-1,
    // NN-2, NN-7, and NN-8, the closing runs,
    // the first stands, the longest runs, and
    // the longest stands classing all thirteen
    // strike longer there. Passes under NN-6,
    // the census reading the classes alone,
    // where the sections stand outside the
    // count.
    let mut in_a_run = 0;
    let mut stand_longer = 0;
    let mut matched = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((class, _, _)) = crossclash_class(series) else {
                continue;
            };
            let winner = winner_of(series).expect("a decided series");
            let runs = runs_of(&winner_flags(&decided_record(series), winner));
            if runs.len() == 1 {
                in_a_run += 1;
                if class == CrossclashClass::StandLonger {
                    stand_longer += 1;
                }
                if class == CrossclashClass::Matched {
                    matched += 1;
                }
            }
        }
    }
    assert_eq!(in_a_run, 13);
    assert_eq!(stand_longer, 0);
    assert_eq!(matched, 0);
}

#[test]
fn the_first_strike_stands_at_the_first_reign_at_forty_three_series() {
    // CC-11. The shadow census of DH-88 over
    // the enrolled eighty one series, the
    // first strike standing at the first reign
    // at exactly forty three series, the first
    // strike and the first reign of the winner
    // standing together at those series and
    // apart at the rest. Fails under NN-1, the
    // closing runs standing at the first
    // reigns at their own seats and the count
    // standing at sixteen there. Fails under
    // NN-3, the figure standing at the first
    // reign itself and the count rising to
    // the whole enrolment. Fails under NN-7,
    // the longest runs standing at the first
    // reigns at their own seats and the count
    // standing at ten there. Passes under
    // NN-2, NN-4, NN-5, NN-6, and NN-8, the
    // census reading the first figure alone at
    // the entry, where the second figures, the
    // classes, and the sections stand outside
    // the count.
    let mut whole = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (_, first_strike, _) = match crossclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if first_strike == first_reign_of(series) {
                whole += 1;
            }
        }
    }
    assert_eq!(whole, 43);
}

#[test]
fn a_series_at_a_wins_target_of_one_stands_strike_longer() {
    // CC-12. The wins target one fixture, a
    // series of one decided race at a target
    // of one, its winner winning the one race
    // the record holds before the decision,
    // standing strike longer at a first strike
    // of one and a last stand of none, its
    // only decided race being the deciding
    // race. Fails under NN-5 alone, the
    // exchange classing the series stand
    // longer. Passes under NN-1 and NN-3, the
    // closing run and the first reign standing
    // at one as the first strike does. Passes
    // under NN-2 and NN-4, the first stand and
    // the first spell standing at none as the
    // last stand does. Passes under NN-6, no
    // section standing for a series in no
    // stand longer class under either form.
    // Passes under NN-7, the longest run
    // standing at one as the first strike
    // does. Passes under NN-8, the longest
    // stand standing at none, the loser
    // holding no race of the record.
    let dir = temp_dir("crossclash-cc12");
    let task = "the hand target one series";
    let series = series_json(
        task,
        vec![ALPHA, BETA],
        1,
        vec![clear_win(task, ALPHA, BETA)],
    );
    write_json(&dir, "series.json", &series);
    write_json(
        &dir,
        "championship.json",
        &championship_json(vec!["series.json"]),
    );
    let championship = load(&dir);
    assert_eq!(
        crossclash_class(&championship.series[0]),
        Some((CrossclashClass::StrikeLonger, 1, 0))
    );
}

#[test]
fn a_series_holding_no_winner_takes_no_class_and_no_section() {
    // CC-13. The roster's characterization
    // pin of no posture. A series holding no
    // winner, its three races standing at two
    // wins against one at a target of three,
    // taking no class at the module's entry
    // and no section in the report, the report
    // over its championship standing in the
    // empty form with the series counted in
    // the no winner place alone. The pin falls
    // under no mutation of the eight, each
    // mutation reading a decided record the
    // series does not hold, and it stands in
    // the roster so the no winner place of
    // DH-88 and DH-89 stands pinned in words.
    let dir = temp_dir("crossclash-cc13");
    let task = "the hand undecided series";
    let series = series_json(
        task,
        vec![ALPHA, BETA],
        3,
        vec![
            clear_win(task, ALPHA, BETA),
            clear_win(task, BETA, ALPHA),
            clear_win(task, ALPHA, BETA),
        ],
    );
    write_json(&dir, "series.json", &series);
    write_json(
        &dir,
        "championship.json",
        &championship_json(vec!["series.json"]),
    );
    let championship = load(&dir);
    assert_eq!(crossclash_class(&championship.series[0]), None);
    assert_eq!(
        crossclash_report(&championship),
        vec![
            "crossclash".to_string(),
            "crossclash, 1 series, 0 strike longer, 0 stand longer, 0 matched, 1 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn a_championship_holding_no_series_stands_refused_at_the_load() {
    // CC-14. The empty report form pin. A
    // championship holding no series at all
    // stands refused at the load, the empty
    // series list drawing the one defect
    // field series holds no series files, so
    // no championship stands for a report to
    // stand over. The pin falls under no
    // mutation of the eight, no series
    // standing in the championship for any
    // mutation to read, and it stands in the
    // roster so the load boundary of DH-89
    // stands pinned in words.
    let dir = temp_dir("crossclash-cc14");
    write_json(&dir, "championship.json", &championship_json(vec![]));
    let (championship, defects) = load_championship_file(&dir.join("championship.json"));
    assert_eq!(championship, None);
    assert_eq!(
        defects,
        vec!["field series holds no series files".to_string()]
    );
}

#[test]
fn the_depths_report_carries_no_section_standing_for_either_series() {
    // CC-15. The depths sections pin. The
    // section form over the constructed
    // depths championship, neither of its two
    // series standing stand longer, both
    // standing matched, so no section stands
    // for either series and the report stands
    // at its header and its closing alone.
    // Fails under NN-2, its first series'
    // first stand of two standing as the
    // second figure and classing it stand
    // longer, its section standing there.
    // Fails under NN-4, its first series'
    // first spell of five standing as the
    // second figure and classing it stand
    // longer, its section standing there.
    // Fails under NN-8, its first series'
    // longest stand of two standing as the
    // second figure and classing it stand
    // longer, its section standing there.
    // Passes under NN-1, its closing runs
    // standing at three and two and classing
    // both series strike longer, no section
    // standing for a strike longer series.
    // Passes under NN-3, its first reigns
    // standing at one over both series and
    // classing both matched. Passes under
    // NN-5, matched standing unchanged under
    // the exchange. Passes under NN-6, the
    // sections standing for the strike longer
    // series and neither series standing
    // strike longer there. Passes under NN-7,
    // its longest runs standing at three and
    // two and classing both series strike
    // longer there.
    let championship = load_example("constructed-depths.json");
    let report = crossclash_report(&championship);
    assert_eq!(report.len(), 2);
    assert!(report.iter().all(|line| !line.starts_with("series ")));
}

#[test]
fn the_strike_longer_stand_at_thirty_six_series() {
    // CC-16. The strike longer census of
    // DH-88 over the enrolled eighty one
    // series, the series whose first strike
    // stands above their last stand standing
    // at exactly thirty six. Fails under
    // NN-1, NN-2, NN-3, NN-4, NN-5, NN-7, and
    // NN-8, the closing runs, the first
    // stands, the first reigns, the first
    // spells, the exchange, the longest runs,
    // and the longest stands classing the
    // enrolment's series apart from their
    // crossclash classes there. Passes under
    // NN-6, the census reading the classes
    // alone, where the sections stand outside
    // the count.
    let mut strike_longer = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match crossclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == CrossclashClass::StrikeLonger {
                strike_longer += 1;
            }
        }
    }
    assert_eq!(strike_longer, 36);
}

#[test]
fn the_enrolled_championships_close_at_thirty_six_strike_longer_twelve_stand_longer_and_thirty_three_matched(
) {
    // CC-17. The aggregate closing over the
    // enrolled eighty one series of the
    // thirty six championships, asserting
    // thirty six strike longer, twelve stand
    // longer, thirty three matched, and none
    // holding no winner, summed over the
    // closing line of each championship's
    // report. Fails under NN-1, NN-2, NN-3,
    // NN-4, NN-5, NN-7, and NN-8, the fields
    // of the enrolment moving under each.
    // Passes under NN-6, the closings standing
    // as before while their sections move.
    let mut totals = vec![0u64; 5];
    for championship in enrolled() {
        let report = crossclash_report(&championship);
        let counts = closing_counts(report.last().expect("a closing"));
        for (index, count) in counts.iter().enumerate() {
            totals[index] += count;
        }
    }
    assert_eq!(totals, vec![81, 36, 12, 33, 0]);
}

#[test]
fn the_surveys_first_series_section_spans_its_decided_races() {
    // CC-18. The span pin on the survey
    // championship's first series, one of the
    // two stand longer series of that
    // championship, its fellow standing at
    // its third series at a first strike of
    // one and a last stand of three over
    // record places one through nine whole.
    // Its section's race lines stand numbered
    // by the counting walk's place among the
    // decided races at the record places one,
    // three, four, five, and six, the second
    // place standing skipped inside the span
    // where a race of the record holds no
    // winner, and its figure line stands at a
    // first strike of one and a last stand of
    // two. Fails under NN-1, its closing run
    // of two standing as the first figure and
    // the series classing matched there, its
    // section falling away. Fails under NN-4,
    // its first spell of one standing as the
    // second figure and the series classing
    // matched there, its section falling
    // away. Fails under NN-5, the series
    // classing strike longer under the
    // exchange and its section falling away.
    // Fails under NN-6, the sections standing
    // for the strike longer series and this
    // series losing its section. Fails under
    // NN-7, its longest run of two standing
    // as the first figure and the series
    // classing matched there, its section
    // falling away. Passes under NN-2, its
    // first stand standing at two as its last
    // stand does and the section standing as
    // before. Passes under NN-3, its first
    // reign standing at one as its first
    // strike does. Passes under NN-8, its
    // longest stand standing at two as its
    // last stand does.
    let championship = load_example("survey-championship.json");
    let report = crossclash_report(&championship);
    let start = report
        .iter()
        .position(|line| line.starts_with("series 1,"))
        .expect("the first series' section");
    let places: Vec<u64> = report[start..]
        .iter()
        .skip_while(|line| !line.starts_with("race "))
        .take_while(|line| line.starts_with("race "))
        .map(|line| {
            line.trim_start_matches("race ")
                .split(',')
                .next()
                .expect("a place")
                .parse::<u64>()
                .expect("a place number")
        })
        .collect();
    assert_eq!(places, vec![1, 3, 4, 5, 6]);
    assert!(report.contains(&"first strike 1, last stand 2 over the decided record".to_string()));
}

#[test]
fn the_matched_stand_at_thirty_three_series() {
    // CC-19. The matched census of DH-88 over
    // the enrolled eighty one series, the
    // series whose first strike and last stand
    // stand equal standing at exactly thirty
    // three. Fails under NN-1, NN-2, NN-3,
    // NN-4, NN-7, and NN-8, the closing runs,
    // the last stands, the first reigns, the
    // first spells, the longest runs, and the
    // longest stands standing at the two
    // figures at other series there. Passes
    // under NN-5, matched standing unchanged
    // under the exchange. Passes under NN-6,
    // the census reading the classes alone,
    // where the sections stand outside the
    // count.
    let mut matched = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match crossclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == CrossclashClass::Matched {
                matched += 1;
            }
        }
    }
    assert_eq!(matched, 33);
}

#[test]
fn the_stand_longer_stand_at_twelve_series() {
    // CC-20. The stand longer census of DH-88
    // over the enrolled eighty one series,
    // the series whose last stand stands
    // above their first strike standing at
    // exactly twelve. Fails under NN-1, NN-2,
    // NN-3, NN-4, NN-5, NN-7, and NN-8, the
    // closing runs, the first stands, the
    // first reigns, the first spells, the
    // exchange, the longest runs, and the
    // longest stands classing the enrolment's
    // series apart there. Passes under NN-6,
    // the census reading the classes alone,
    // where the sections stand outside the
    // count.
    let mut stand_longer = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match crossclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == CrossclashClass::StandLonger {
                stand_longer += 1;
            }
        }
    }
    assert_eq!(stand_longer, 12);
}
