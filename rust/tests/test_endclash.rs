//! Pins for DH-92 and DH-93 in the Round 47
//! section of CONTRACT.md. The discrimination
//! record of this file stands pin by pin, and
//! no blanket claim stands over it. The
//! endclash reading, its library function,
//! and its command do not stand on the pre
//! round tree, so every pin in this file that
//! names the endclash reading is absent
//! there at compile time. That absence is
//! recorded once here and is not a
//! discrimination claim. The discrimination
//! each pin carries is against the stated
//! mutation of DH-92 beside it. Eight
//! mutations are named for the whole file.
//! PP-1, the first stand of DH-60 standing
//! in the first strike's place. PP-2, the
//! last stand of DH-60 standing in the
//! closing run's place. PP-3, the first
//! reign of DH-74 standing in the first
//! strike's place. PP-4, the first spell
//! of DH-72 standing in the closing run's
//! place. PP-5, the classes exchanged, a
//! series whose first strike stands above
//! its closing run standing closing longer
//! and a series whose closing run stands
//! above its first strike standing strike
//! longer, matched standing unchanged.
//! PP-6, the report carrying its sections
//! for the strike longer series instead of
//! the closing longer. PP-7, the longest
//! run of race wins of the winner standing
//! in the first strike's place. PP-8, the
//! longest run of race wins of the loser
//! standing in the closing run's place.

mod shared;

use std::path::{Path, PathBuf};

use deadheat::championship::{load_championship_file, Championship};
use deadheat::endclash::{endclash_class, endclash_report, EndclashClass};
use deadheat::json::JsonValue;
use deadheat::races::decide_winner;
use deadheat::series::Series;
use num_bigint::BigInt;
use shared::*;

const ALPHA: &str = "alpha-1";
const BETA: &str = "beta-1";

const ENROLLED: [&str; 38] = [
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
    "constructed-endclash.json",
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
    "constructed-tailclash.json",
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
    // PP-1. The pair classification pin over
    // the constructed endclash championship.
    // Drill A seats birch as champion at a
    // wins target of five, winning five
    // races to four over the sequence
    // WLLLWWWLW, its first strike at one and
    // its closing run at one, matched.
    // Drill B seats ash as champion at the
    // same target over WLWLLLWWW, its first
    // strike at one and its closing run at
    // three, closing longer. The pair parts
    // at the closing run alone within its
    // family. Fails under PP-1, drill A's
    // first stand of three standing in the
    // first strike's place and classing it
    // strike longer there. Fails under PP-4,
    // drill A's first spell of three
    // standing in the closing run's place
    // and classing it closing longer there.
    // Fails under PP-5, the exchange
    // classing drill B strike longer. Fails
    // under PP-7, drill A's longest run of
    // three standing in the first strike's
    // place and classing it strike longer
    // there. Fails under PP-8, drill A's
    // longest stand of three standing in
    // the closing run's place and classing
    // it closing longer there. Passes under
    // PP-2, the last stands standing at one
    // and three as the closing runs do.
    // Passes under PP-3, the first reigns
    // standing at one over both drills as
    // their first strikes do. Passes under
    // PP-6, the entries standing outside
    // the report's sections.
    let championship = load_example("constructed-endclash.json");
    let first = &championship.series[0];
    let second = &championship.series[1];
    assert_eq!(endclash_class(first), Some((EndclashClass::Matched, 1, 1)));
    assert_eq!(
        endclash_class(second),
        Some((EndclashClass::ClosingLonger, 1, 3))
    );
}

#[test]
fn the_survey_championship_closes_at_two_strike_longer_three_closing_longer_and_one_matched() {
    // PP-2. The survey championship's
    // closing line, asserting two strike
    // longer, three closing longer, and one
    // matched over its six series. Fails
    // under PP-1, the first stands classing
    // its first series matched and its
    // fifth matched there and the closing
    // standing at one, three, and two.
    // Fails under PP-2, the last stands
    // classing its fourth series matched
    // there and the closing standing at
    // three, two, and one. Fails under
    // PP-3, the first reigns classing its
    // sixth series closing longer there
    // and the closing standing at two,
    // four, and none. Fails under PP-4, the
    // first spells classing its first
    // series matched there and the closing
    // standing at four, none, and two.
    // Fails under PP-5, the exchange
    // standing the closing at three, two,
    // and one. Fails under PP-7, the
    // longest runs classing its fourth
    // series matched there and the closing
    // standing at two, none, and four.
    // Fails under PP-8, the longest stands
    // classing its fourth series matched
    // there and the closing standing at
    // three, two, and one. Passes under
    // PP-6, the closing standing as before
    // while its sections move.
    let championship = load_example("survey-championship.json");
    let report = endclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("endclash, 6 series, 2 strike longer, 3 closing longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![6, 2, 3, 1, 0]
    );
}

#[test]
fn the_league_championship_closes_at_three_strike_longer_three_closing_longer_and_four_matched() {
    // PP-3. The league championship's
    // closing line, asserting three strike
    // longer, three closing longer, and
    // four matched over its ten series.
    // Fails under PP-1, the first stands
    // classing its first series matched
    // there. Fails under PP-2, the last
    // stands classing its fifth series
    // matched there. Fails under PP-3, the
    // first reigns classing its first
    // series matched there. Fails under
    // PP-4, the first spells classing its
    // second series matched there. Fails
    // under PP-7, the longest runs classing
    // its second series matched there.
    // Fails under PP-8, the longest stands
    // classing its fifth series matched
    // there. Passes under PP-5, the
    // exchange standing the closing as
    // before, the strike longer and closing
    // longer counts standing equal at three
    // and three so the exchanged closing
    // reads the same. Passes under PP-6,
    // the closing standing as before while
    // its sections move.
    let championship = load_example("league-championship.json");
    let report = endclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("endclash, 10 series, 3 strike longer, 3 closing longer, 4 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![10, 3, 3, 4, 0]
    );
}

#[test]
fn the_championship_example_closes_at_one_strike_longer_and_one_matched_with_no_section() {
    // PP-4. The championship example's
    // closing line and its sections,
    // asserting one strike longer and one
    // matched over its two series, with no
    // section standing for either series,
    // neither standing closing longer.
    // Fails under PP-1, its first series'
    // first stand of one standing in the
    // first strike's place and classing it
    // matched, the closing standing at none
    // strike longer and two matched there.
    // Fails under PP-2, its second series'
    // last stand of none standing in the
    // closing run's place and classing it
    // strike longer. Fails under PP-4, its
    // second series' first spell of none
    // standing as the second figure and
    // classing it strike longer. Fails
    // under PP-5, the exchange classing its
    // first series closing longer and
    // drawing its section. Fails under
    // PP-6, the sections standing for the
    // strike longer series and its first
    // series drawing a section there.
    // Fails under PP-8, its second series'
    // longest stand of none standing as
    // the second figure and classing it
    // strike longer. Passes under PP-3, the
    // first reigns standing at four and
    // three and classing both series as
    // their first strikes do. Passes under
    // PP-7, the longest runs standing at
    // the first strikes at both series.
    let championship = load_example("championship.json");
    let report = endclash_report(&championship);
    assert_eq!(
        report,
        vec![
            "endclash".to_string(),
            "endclash, 2 series, 1 strike longer, 0 closing longer, 1 matched, 0 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn the_constructed_depths_championship_closes_at_two_closing_longer() {
    // PP-5. The constructed depths
    // championship's closing line,
    // asserting two closing longer over
    // its two series. Fails under PP-2,
    // its first series' last stand of one
    // standing in the closing run's place
    // and classing it matched. Fails under
    // PP-4, its second series' first spell
    // of one standing as the second figure
    // and classing it matched. Fails under
    // PP-5, the exchange classing both
    // series strike longer. Fails under
    // PP-7, its first series' longest run
    // of three standing in the first
    // strike's place and classing it
    // matched. Fails under PP-8, its second
    // series' longest stand of one
    // standing as the second figure and
    // classing it matched. Passes under
    // PP-1, its first stands standing at
    // two and one and both standing
    // closing longer there. Passes under
    // PP-3, its first reigns standing at
    // one over both series as their first
    // strikes do. Passes under PP-6, the
    // closing standing as before while its
    // sections move.
    let championship = load_example("constructed-depths.json");
    let report = endclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("endclash, 2 series, 0 strike longer, 2 closing longer, 0 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 0, 2, 0, 0]
    );
}

#[test]
fn the_constructed_endclash_championship_closes_at_one_closing_longer_and_one_matched() {
    // PP-6. The constructed endclash
    // championship's closing line,
    // asserting one closing longer and one
    // matched over its two series, the pair
    // standing built for this reading.
    // Fails under PP-1, PP-4, PP-5, PP-7,
    // and PP-8, the first stands, the first
    // spells, the exchange, the longest
    // runs, and the longest stands classing
    // the two drills apart from their
    // endclash classes there. Passes under
    // PP-2, the last stands standing at the
    // closing runs at both drills. Passes
    // under PP-3, the first reigns standing
    // at the first strikes at both drills.
    // Passes under PP-6, the closing
    // standing as before while its sections
    // move.
    let championship = load_example("constructed-endclash.json");
    let report = endclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("endclash, 2 series, 0 strike longer, 1 closing longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 0, 1, 1, 0]
    );
}

#[test]
fn the_first_drill_stands_matched_at_a_first_strike_of_one_and_a_closing_run_of_one() {
    // PP-7. The first drill's entry
    // assertion. The drill stands matched
    // at a first strike of one and a
    // closing run of one, its first stand
    // standing at three, its last stand at
    // one, its first reign at one, its
    // first spell at three, and its longest
    // run and longest stand at three and
    // three. Fails under PP-1, its first
    // stand of three standing in the first
    // strike's place and classing it strike
    // longer. Fails under PP-4, its first
    // spell of three standing in the
    // closing run's place and classing it
    // closing longer. Fails under PP-7, its
    // longest run of three standing in the
    // first strike's place and classing it
    // strike longer. Fails under PP-8, its
    // longest stand of three standing in
    // the closing run's place and classing
    // it closing longer. Passes under PP-2,
    // its last stand standing at one as its
    // closing run does. Passes under PP-3,
    // its first reign standing at one as
    // its first strike does. Passes under
    // PP-5, matched standing unchanged
    // under the exchange. Passes under
    // PP-6, the entry standing outside the
    // report's sections.
    let championship = load_example("constructed-endclash.json");
    let series = &championship.series[0];
    assert_eq!(endclash_class(series), Some((EndclashClass::Matched, 1, 1)));
    assert_eq!(first_strike_of(series), 1);
    assert_eq!(closing_run_of(series), 1);
}

#[test]
fn the_second_drill_stands_closing_longer_at_a_first_strike_of_one_and_a_closing_run_of_three() {
    // PP-8. The second drill's entry
    // assertion, the series standing
    // closing longer at a first strike of
    // one and a closing run of three, its
    // first stand at one, its last stand at
    // three, its first reign at one, its
    // first spell at three, and its longest
    // run and longest stand at three and
    // three. Fails under PP-5, the exchange
    // classing it strike longer. Fails
    // under PP-7, its longest run of three
    // standing in the first strike's place
    // and classing it matched. Passes under
    // PP-1, its first stand standing at one
    // as its first strike does. Passes
    // under PP-2, its last stand standing
    // at three as its closing run does.
    // Passes under PP-3, its first reign
    // standing at one as its first strike
    // does. Passes under PP-4, its first
    // spell standing at three as its
    // closing run does. Passes under PP-6,
    // the entry standing outside the
    // report's sections. Passes under PP-8,
    // its longest stand standing at three
    // as its closing run does.
    let championship = load_example("constructed-endclash.json");
    let series = &championship.series[1];
    assert_eq!(
        endclash_class(series),
        Some((EndclashClass::ClosingLonger, 1, 3))
    );
    assert_eq!(first_strike_of(series), 1);
    assert_eq!(closing_run_of(series), 3);
    assert_eq!(first_stand_of(series), 1);
    assert_eq!(last_stand_of(series), 3);
}

#[test]
fn the_championship_examples_first_series_stands_strike_longer_at_two_and_one() {
    // PP-9. The championship example's
    // first series seat, the series
    // standing strike longer at a first
    // strike of two and a closing run of
    // one, its first stand at one, its last
    // stand at one, its first reign at
    // four, its first spell at none, and
    // its longest runs at two and one.
    // Fails under PP-1, its first stand of
    // one standing in the first strike's
    // place and classing it matched. Fails
    // under PP-3, its first reign of four
    // standing in the first strike's place
    // and its figures standing apart there.
    // Fails under PP-4, its first spell of
    // none standing as the second figure
    // and its figures standing apart there.
    // Fails under PP-5, the exchange
    // classing it closing longer. Passes
    // under PP-2, its last stand standing
    // at one as its closing run does.
    // Passes under PP-6, the entry standing
    // outside the report's sections. Passes
    // under PP-7, its longest run standing
    // at two as its first strike does.
    // Passes under PP-8, its longest stand
    // standing at one as its closing run
    // does.
    let championship = load_example("championship.json");
    let series = &championship.series[0];
    assert_eq!(
        endclash_class(series),
        Some((EndclashClass::StrikeLonger, 2, 1))
    );
    assert_eq!(first_strike_of(series), 2);
    assert_eq!(closing_run_of(series), 1);
    assert_eq!(first_stand_of(series), 1);
    assert_eq!(last_stand_of(series), 1);
    assert_eq!(first_reign_of(series), 4);
    assert_eq!(first_spell_of(series), 0);
    assert_eq!(longest_winner_run_of(series), 2);
    assert_eq!(longest_loser_run_of(series), 1);
}

#[test]
fn no_series_standing_in_a_run_stands_strike_longer_or_closing_longer() {
    // PP-10. The stopping rule census of
    // DH-93 over the enrolled eighty five
    // series, the series standing in a run
    // under DH-36, the winner's race wins
    // standing in a single run over the
    // decided record, standing at thirteen
    // series, and every one of them
    // standing matched under DH-92, none
    // standing strike longer and none
    // closing longer, this round's parting
    // from the clash form, where the
    // carried subset of DH-91 stands
    // closing longer whole. Fails under
    // PP-1, the first stands classing all
    // thirteen closing longer there. Fails
    // under PP-2, the last stands classing
    // all thirteen strike longer there.
    // Fails under PP-3, the first reigns
    // classing nine of them closing longer
    // and four matched there. Fails under
    // PP-4, the first spells classing eight
    // of them strike longer, three
    // matched, and two closing longer
    // there. Fails under PP-8, the longest
    // stands classing all thirteen strike
    // longer there. Passes under PP-5,
    // matched standing unchanged under the
    // exchange. Passes under PP-6, the
    // census reading the classes alone,
    // where the sections stand outside the
    // count. Passes under PP-7, the longest
    // run standing at the first strike at
    // every member, the single run standing
    // both first and longest there.
    let mut in_a_run = 0;
    let mut strike_longer = 0;
    let mut closing_longer = 0;
    let mut matched = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((class, _, _)) = endclash_class(series) else {
                continue;
            };
            let winner = winner_of(series).expect("a decided series");
            let runs = runs_of(&winner_flags(&decided_record(series), winner));
            if runs.len() == 1 {
                in_a_run += 1;
                if class == EndclashClass::StrikeLonger {
                    strike_longer += 1;
                }
                if class == EndclashClass::ClosingLonger {
                    closing_longer += 1;
                }
                if class == EndclashClass::Matched {
                    matched += 1;
                }
            }
        }
    }
    assert_eq!(in_a_run, 13);
    assert_eq!(strike_longer, 0);
    assert_eq!(closing_longer, 0);
    assert_eq!(matched, 13);
}

#[test]
fn the_first_strike_stands_at_the_first_reign_at_forty_five_series() {
    // PP-11. The shadow census of DH-92
    // over the enrolled eighty five series,
    // the first strike standing at the
    // first reign at exactly forty five
    // series, the first strike and the
    // first reign of the winner standing
    // together at those series and apart
    // at the rest. Fails under PP-1, the
    // first stands standing at the first
    // reigns at thirty seven series there.
    // Fails under PP-3, the figure standing
    // at the first reign itself and the
    // count rising to the whole enrolment.
    // Fails under PP-7, the longest runs
    // standing at the first reigns at ten
    // series there. Passes under PP-2,
    // PP-4, PP-5, PP-6, and PP-8, the
    // census reading the first figure alone
    // at the entry, where the second
    // figures, the classes, and the
    // sections stand outside the count.
    let mut whole = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (_, first_strike, _) = match endclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if first_strike == first_reign_of(series) {
                whole += 1;
            }
        }
    }
    assert_eq!(whole, 45);
}

#[test]
fn a_series_at_a_wins_target_of_one_stands_matched() {
    // PP-12. The wins target one fixture, a
    // series of one decided race at a
    // target of one, its winner winning the
    // one race the record holds before the
    // decision, standing matched at a first
    // strike of one and a closing run of
    // one, its only decided race being the
    // deciding race. Fails under PP-1, its
    // first stand of none standing in the
    // first strike's place and classing it
    // closing longer. Fails under PP-2, its
    // last stand of none standing in the
    // closing run's place and classing it
    // strike longer. Fails under PP-4, its
    // first spell of none standing in the
    // closing run's place and classing it
    // strike longer. Fails under PP-8, its
    // longest stand of none standing in
    // the closing run's place and classing
    // it strike longer. Passes under PP-3,
    // the first reign standing at one as
    // the first strike does. Passes under
    // PP-5, matched standing unchanged
    // under the exchange, the family's
    // parting, where the target one seat of
    // the tailclash form stands under the
    // exchange alone. Passes under PP-6,
    // no section standing for a series in
    // no closing longer class under either
    // form. Passes under PP-7, the longest
    // run standing at one as the first
    // strike does.
    let dir = temp_dir("endclash-pp12");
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
        endclash_class(&championship.series[0]),
        Some((EndclashClass::Matched, 1, 1))
    );
}

#[test]
fn a_series_holding_no_winner_takes_no_class_and_no_section() {
    // PP-13. The roster's characterization
    // pin of no posture. A series holding
    // no winner, its three races standing
    // at two wins against one at a target
    // of three, taking no class at the
    // module's entry and no section in the
    // report, the report over its
    // championship standing in the empty
    // form with the series counted in the
    // no winner place alone. The pin falls
    // under no mutation of the eight, each
    // mutation reading a decided record the
    // series does not hold, and it stands
    // in the roster so the no winner place
    // of DH-92 and DH-93 stands pinned in
    // words.
    let dir = temp_dir("endclash-pp13");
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
    assert_eq!(endclash_class(&championship.series[0]), None);
    assert_eq!(
        endclash_report(&championship),
        vec![
            "endclash".to_string(),
            "endclash, 1 series, 0 strike longer, 0 closing longer, 0 matched, 1 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn a_championship_holding_no_series_stands_refused_at_the_load() {
    // PP-14. The empty report form pin. A
    // championship holding no series at all
    // stands refused at the load, the empty
    // series list drawing the one defect
    // field series holds no series files,
    // so no championship stands for a
    // report to stand over. The pin falls
    // under no mutation of the eight, no
    // series standing in the championship
    // for any mutation to read, and it
    // stands in the roster so the load
    // boundary of DH-93 stands pinned in
    // words.
    let dir = temp_dir("endclash-pp14");
    write_json(&dir, "championship.json", &championship_json(vec![]));
    let (championship, defects) = load_championship_file(&dir.join("championship.json"));
    assert_eq!(championship, None);
    assert_eq!(
        defects,
        vec!["field series holds no series files".to_string()]
    );
}

#[test]
fn the_depths_report_carries_a_section_standing_for_each_series() {
    // PP-15. The depths sections pin. The
    // section form over the constructed
    // depths championship, both of its two
    // series standing closing longer, so a
    // section stands for each series and
    // the report carries both sections
    // beside its header and its closing,
    // the inverse seat of the tailclash
    // form, where no section stands over
    // that championship. Fails under PP-1,
    // its first series' first stand of two
    // standing in the first strike's place
    // and its figure line standing at two
    // and three there. Fails under PP-2,
    // its first series' last stand of one
    // standing in the closing run's place
    // and classing it matched, its section
    // falling away. Fails under PP-4, its
    // second series' first spell of one
    // standing as the second figure and
    // classing it matched, its section
    // falling away. Fails under PP-5, the
    // exchange classing both series strike
    // longer and their sections falling
    // away. Fails under PP-6, the sections
    // standing for the strike longer
    // series and both series losing their
    // sections. Fails under PP-7, its first
    // series' longest run of three
    // standing in the first strike's place
    // and classing it matched, its section
    // falling away. Fails under PP-8, its
    // second series' longest stand of one
    // standing as the second figure and
    // classing it matched, its section
    // falling away. Passes under PP-3, its
    // first reigns standing at one over
    // both series as their first strikes
    // do and both sections standing as
    // before.
    let championship = load_example("constructed-depths.json");
    let report = endclash_report(&championship);
    assert!(report.iter().any(|line| line.starts_with("series 1,")));
    assert!(report.iter().any(|line| line.starts_with("series 2,")));
    assert!(report.contains(&"first strike 1, closing run 3 over the decided record".to_string()));
    assert!(report.contains(&"first strike 1, closing run 2 over the decided record".to_string()));
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("endclash, 2 series, 0 strike longer, 2 closing longer, 0 matched, 0 no winner")
    );
}

#[test]
fn the_strike_longer_stand_at_nineteen_series() {
    // PP-16. The strike longer census of
    // DH-92 over the enrolled eighty five
    // series, the series whose first strike
    // stands above their closing run
    // standing at exactly nineteen. Fails
    // under PP-1, PP-2, PP-3, PP-4, PP-5,
    // PP-7, and PP-8, the first stands, the
    // last stands, the first reigns, the
    // first spells, the exchange, the
    // longest runs, and the longest stands
    // classing the enrolment's series apart
    // from their endclash classes there.
    // Passes under PP-6, the census reading
    // the classes alone, where the sections
    // stand outside the count.
    let mut strike_longer = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match endclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == EndclashClass::StrikeLonger {
                strike_longer += 1;
            }
        }
    }
    assert_eq!(strike_longer, 19);
}

#[test]
fn the_enrolled_championships_close_at_nineteen_strike_longer_thirty_eight_closing_longer_and_twenty_eight_matched(
) {
    // PP-17. The aggregate closing over
    // the enrolled eighty five series of
    // the thirty eight championships,
    // asserting nineteen strike longer,
    // thirty eight closing longer, twenty
    // eight matched, and none holding no
    // winner, summed over the closing line
    // of each championship's report. Fails
    // under PP-1, PP-2, PP-3, PP-4, PP-5,
    // PP-7, and PP-8, the fields of the
    // enrolment moving under each. Passes
    // under PP-6, the closings standing as
    // before while their sections move.
    let mut totals = vec![0u64; 5];
    for championship in enrolled() {
        let report = endclash_report(&championship);
        let counts = closing_counts(report.last().expect("a closing"));
        for (index, count) in counts.iter().enumerate() {
            totals[index] += count;
        }
    }
    assert_eq!(totals, vec![85, 19, 38, 28, 0]);
}

#[test]
fn the_surveys_first_series_section_spans_its_decided_races() {
    // PP-18. The span pin on the survey
    // championship's first series, the
    // first closing longer series of that
    // championship, standing first among
    // its sections. Its section's race
    // lines stand numbered by the counting
    // walk's place among the decided races
    // at the record places one, three,
    // four, five, and six, the second race
    // of the record holding no winner, so
    // no race line stands at the place
    // two, and its figure line stands at a
    // first strike of one and a closing
    // run of two. Fails under PP-1, its
    // first stand of two standing in the
    // first strike's place and the series
    // classing matched there, its section
    // falling away. Fails under PP-4, its
    // first spell of one standing as the
    // second figure and the series
    // classing matched there, its section
    // falling away. Fails under PP-5, the
    // series classing strike longer under
    // the exchange and its section falling
    // away. Fails under PP-6, the sections
    // standing for the strike longer
    // series and this series losing its
    // section. Fails under PP-7, its
    // longest run of two standing in the
    // first strike's place and the series
    // classing matched there, its section
    // falling away. Passes under PP-2, its
    // last stand standing at two as its
    // closing run does and the section
    // standing as before. Passes under
    // PP-3, its first reign standing at
    // one as its first strike does. Passes
    // under PP-8, its longest stand
    // standing at two as its closing run
    // does.
    let championship = load_example("survey-championship.json");
    let report = endclash_report(&championship);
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
    assert!(report.contains(&"first strike 1, closing run 2 over the decided record".to_string()));
}

#[test]
fn the_matched_stand_at_twenty_eight_series() {
    // PP-19. The matched census of DH-92
    // over the enrolled eighty five
    // series, the series whose first
    // strike and closing run stand equal
    // standing at exactly twenty eight.
    // Fails under PP-1, PP-2, PP-3, PP-4,
    // and PP-7, the first stands, the last
    // stands, the first reigns, the first
    // spells, and the longest runs standing
    // at the two figures at other series
    // there. Passes under PP-5, matched
    // standing unchanged under the
    // exchange. Passes under PP-6, the
    // census reading the classes alone,
    // where the sections stand outside the
    // count. Passes under PP-8, the
    // longest stands classing the
    // enrolment's series to the same
    // twenty eight matched there.
    let mut matched = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match endclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == EndclashClass::Matched {
                matched += 1;
            }
        }
    }
    assert_eq!(matched, 28);
}

#[test]
fn the_closing_longer_stand_at_thirty_eight_series() {
    // PP-20. The closing longer census of
    // DH-92 over the enrolled eighty five
    // series, the series whose closing run
    // stands above their first strike
    // standing at exactly thirty eight.
    // Fails under PP-1, PP-2, PP-3, PP-4,
    // PP-5, PP-7, and PP-8, the first
    // stands, the last stands, the first
    // reigns, the first spells, the
    // exchange, the longest runs, and the
    // longest stands classing the
    // enrolment's series apart from their
    // endclash classes there. Passes under
    // PP-6, the census reading the classes
    // alone, where the sections stand
    // outside the count.
    let mut closing_longer = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match endclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == EndclashClass::ClosingLonger {
                closing_longer += 1;
            }
        }
    }
    assert_eq!(closing_longer, 38);
}
