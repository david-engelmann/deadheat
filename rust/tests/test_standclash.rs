//! Pins for DH-96 and DH-97 in the Round 49
//! section of CONTRACT.md. The discrimination
//! record of this file stands pin by pin, and
//! no blanket claim stands over it. The
//! standclash reading, its library function,
//! and its command do not stand on the pre
//! round tree, so every pin in this file that
//! names the standclash reading is absent
//! there at compile time. That absence is
//! recorded once here and is not a
//! discrimination claim. The discrimination
//! each pin carries is against the stated
//! mutation of DH-96 beside it. Eight
//! mutations are named for the whole file.
//! RR-1, the closing run standing as the
//! first figure in the first stand's place.
//! RR-2, the first strike of DH-64 standing
//! as the second figure in the last stand's
//! place. RR-3, the last reign of DH-68
//! standing as the first figure. RR-4, the
//! first spell of DH-80 standing as the
//! second figure. RR-5, the classes
//! exchanged, a series whose first stand
//! stands above its last stand standing last
//! longer and a series whose last stand
//! stands above its first stand standing
//! first longer, matched standing unchanged.
//! RR-6, the report carrying its sections
//! for the first longer series instead of
//! the last longer. RR-7, the longest run of
//! race wins of the loser standing as the
//! first figure. RR-8, the longest run of
//! race wins of the loser standing as the
//! second figure.

mod shared;

use std::path::{Path, PathBuf};

use deadheat::championship::{load_championship_file, Championship};
use deadheat::json::JsonValue;
use deadheat::races::decide_winner;
use deadheat::series::Series;
use deadheat::standclash::{standclash_class, standclash_report, StandclashClass};
use num_bigint::BigInt;
use shared::*;

const ALPHA: &str = "alpha-1";
const BETA: &str = "beta-1";

const ENROLLED: [&str; 39] = [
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
    "constructed-standclash.json",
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

fn last_reign_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&ahead_flags(&decided_record(series), winner))
        .into_iter()
        .last()
        .unwrap_or(0)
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
    // SC-1. The pair classification pin over
    // the constructed standclash championship.
    // Drill A seats birch as champion at a wins
    // target of five, winning five races to
    // four over the sequence WLLWWLWLW from the
    // winner's seat, its first stand at two and
    // its last stand at one, first longer.
    // Drill B seats ash as champion at the same
    // target and split over WLWLLWWLW, its
    // first stand at one and its last stand at
    // one, matched. The pair shares its tally
    // family whole and parts at the first stand
    // alone within that family. Fails under
    // RR-1, the closing runs standing at one
    // over both drills in the first stands'
    // place and drill A classing matched there.
    // Fails under RR-3, the last reigns standing
    // at one over both drills and drill A
    // classing matched there. Fails under RR-5,
    // the exchange classing drill A last
    // longer. Fails under RR-7, the longest
    // stands standing at two over both drills
    // in the first stands' place and drill B
    // classing first longer there. Fails under
    // RR-8, the longest stands standing at two
    // in the last stands' place and drill A
    // classing matched and drill B last longer
    // there. Passes under RR-2, the first
    // strikes standing at one over both drills
    // as their last stands do. Passes under
    // RR-4, the first spells standing at one
    // over both drills as their last stands do.
    // Passes under RR-6, the entries standing
    // outside the report's sections.
    let championship = load_example("constructed-standclash.json");
    let first = &championship.series[0];
    let second = &championship.series[1];
    assert_eq!(
        standclash_class(first),
        Some((StandclashClass::FirstLonger, 2, 1))
    );
    assert_eq!(
        standclash_class(second),
        Some((StandclashClass::Matched, 1, 1))
    );
}

#[test]
fn the_survey_championship_closes_at_one_last_longer_and_five_matched() {
    // SC-2. The survey championship's closing
    // line, asserting one last longer and five
    // matched over its six series. Fails under
    // RR-1, the closing standing at two first
    // longer, two last longer, and two matched
    // there. Fails under RR-2, the closing
    // standing at one, three, and two there.
    // Fails under RR-3, the closing standing at
    // four, two, and none there. Fails under
    // RR-4, the closing standing at three,
    // none, and three there. Fails under RR-5,
    // the exchange standing the closing at one
    // first longer, no last longer, and five
    // matched. Fails under RR-7, the longest
    // stands classing every series matched
    // there. Passes under RR-6, the closing
    // standing as before while its sections
    // move. Passes under RR-8, the longest
    // stands classing the survey series as
    // their last stands do and the closing
    // standing as before.
    let championship = load_example("survey-championship.json");
    let report = standclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("standclash, 6 series, 0 first longer, 1 last longer, 5 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![6, 0, 1, 5, 0]
    );
}

#[test]
fn the_league_championship_closes_at_one_first_longer_and_nine_matched() {
    // SC-3. The league championship's closing
    // line, asserting one first longer and
    // nine matched over its ten series. Fails
    // under RR-1, the closing standing at six
    // first longer, one last longer, and three
    // matched there. Fails under RR-2, the
    // closing standing at one, five, and four
    // there. Fails under RR-3, the closing
    // standing at five, one, and four there.
    // Fails under RR-4, the closing standing at
    // four, one, and five there. Fails under
    // RR-5, the exchange standing the closing
    // at no first longer, one last longer, and
    // nine matched. Fails under RR-8, the
    // longest stands classing every series
    // matched there. Passes under RR-6, the
    // closing standing as before while its
    // sections move. Passes under RR-7, the
    // longest stands classing the league
    // series as their first stands do and the
    // closing standing as before.
    let championship = load_example("league-championship.json");
    let report = standclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("standclash, 10 series, 1 first longer, 0 last longer, 9 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![10, 1, 0, 9, 0]
    );
}

#[test]
fn the_championship_example_closes_at_two_matched_with_no_section() {
    // SC-4. The championship example's closing
    // line and its sections, asserting two
    // matched over its two series, with no
    // section standing for either series,
    // neither standing last longer. Fails
    // under RR-1, its second series' closing
    // run of three standing as the first
    // figure and classing it first longer.
    // Fails under RR-2, the first strikes
    // classing both series last longer and
    // drawing their sections there. Fails
    // under RR-3, the last reigns classing
    // both series first longer there. Fails
    // under RR-4, its first series' first
    // spell of none standing as the second
    // figure and classing it first longer.
    // Passes under RR-5, the exchange leaving
    // both series matched and no section
    // standing. Passes under RR-6, no series
    // standing first longer for a section to
    // stand for under either form. Passes
    // under RR-7 and RR-8, the longest stands
    // standing at the first stands and the
    // last stands at both series.
    let championship = load_example("championship.json");
    let report = standclash_report(&championship);
    assert_eq!(
        report,
        vec![
            "standclash".to_string(),
            "standclash, 2 series, 0 first longer, 0 last longer, 2 matched, 0 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn the_constructed_depths_championship_closes_at_one_first_longer_and_one_matched() {
    // SC-5. The constructed depths
    // championship's closing line, asserting
    // one first longer and one matched over
    // its two series. Fails under RR-1, its
    // closing runs standing at three and two
    // and both series classing first longer
    // there. Fails under RR-3, its last reigns
    // standing at one over both series and
    // both classing matched there. Fails
    // under RR-4, its first series' first
    // spell of five standing in the last
    // stand's place and classing it last
    // longer. Fails under RR-5, the exchange
    // classing its first series last longer.
    // Fails under RR-8, its longest stands
    // standing at two and one and both series
    // classing matched there. Passes under
    // RR-2, its first strikes standing at one
    // over both series as their last stands
    // do. Passes under RR-6, the closing
    // standing as before while its sections
    // move. Passes under RR-7, its longest
    // stands standing at two and one as their
    // first stands do.
    let championship = load_example("constructed-depths.json");
    let report = standclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("standclash, 2 series, 1 first longer, 0 last longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 1, 0, 1, 0]
    );
}

#[test]
fn the_constructed_standclash_championship_closes_at_one_first_longer_and_one_matched() {
    // SC-6. The constructed standclash
    // championship's closing line, asserting
    // one first longer and one matched over
    // its two series, the pair standing built
    // for this reading. Fails under RR-1,
    // RR-3, RR-5, RR-7, and RR-8, the closing
    // runs, the last reigns, the exchange, and
    // the longest stands in either seat
    // classing the two drills apart from their
    // standclash classes there. Passes under
    // RR-2, the first strikes standing at one
    // over both drills as their last stands
    // do. Passes under RR-4, the first spells
    // standing at one over both drills as
    // their last stands do. Passes under RR-6,
    // the closing standing as before while
    // its sections move.
    let championship = load_example("constructed-standclash.json");
    let report = standclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("standclash, 2 series, 1 first longer, 0 last longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 1, 0, 1, 0]
    );
}

#[test]
fn the_first_drill_stands_first_longer_at_a_first_stand_of_two_and_a_last_stand_of_one() {
    // SC-7. The first drill's entry assertion.
    // The drill stands first longer at a first
    // stand of two and a last stand of one, its
    // closing run standing at one, its first
    // strike at one, its last reign at one, its
    // first spell at one, and its longest stand
    // at two. Fails under RR-1, its closing run
    // of one standing as the first figure and
    // classing it matched. Fails under RR-3,
    // its last reign of one standing as the
    // first figure and classing it matched.
    // Fails under RR-5, the exchange classing
    // it last longer. Fails under RR-8, its
    // longest stand of two standing as the
    // second figure and classing it matched.
    // Passes under RR-2, its first strike
    // standing at one as its last stand does.
    // Passes under RR-4, its first spell
    // standing at one as its last stand does.
    // Passes under RR-6, the entry standing
    // outside the report's sections. Passes
    // under RR-7, its longest stand standing
    // at two as its first stand does.
    let championship = load_example("constructed-standclash.json");
    let series = &championship.series[0];
    assert_eq!(
        standclash_class(series),
        Some((StandclashClass::FirstLonger, 2, 1))
    );
    assert_eq!(first_stand_of(series), 2);
    assert_eq!(last_stand_of(series), 1);
}

#[test]
fn the_second_drill_stands_matched_at_a_first_stand_of_one_and_a_last_stand_of_one() {
    // SC-8. The second drill's entry
    // assertion, the series standing matched
    // at a first stand of one and a last stand
    // of one, its closing run at one, its
    // first strike at one, its last reign at
    // one, its first spell at one, and its
    // longest stand at two. Fails under RR-7,
    // its longest stand of two standing as the
    // first figure and classing it first
    // longer. Fails under RR-8, its longest
    // stand of two standing as the second
    // figure and classing it last longer.
    // Passes under RR-1, its closing run
    // standing at one as its first stand does.
    // Passes under RR-2, its first strike
    // standing at one as its last stand does.
    // Passes under RR-3, its last reign
    // standing at one as its first stand does.
    // Passes under RR-4, its first spell
    // standing at one as its last stand does.
    // Passes under RR-5, matched standing
    // unchanged under the exchange. Passes
    // under RR-6, the entry standing outside
    // the report's sections.
    let championship = load_example("constructed-standclash.json");
    let series = &championship.series[1];
    assert_eq!(
        standclash_class(series),
        Some((StandclashClass::Matched, 1, 1))
    );
    assert_eq!(first_stand_of(series), 1);
    assert_eq!(last_stand_of(series), 1);
    assert_eq!(longest_loser_run_of(series), 2);
}

#[test]
fn the_championship_examples_first_series_stands_matched_at_one_and_one() {
    // SC-9. The championship example's first
    // series seat, the series standing matched
    // at a first stand of one and a last stand
    // of one, its first strike at two, its
    // closing run at one, its first reign at
    // four, its last reign at four, its first
    // spell at none, and its longest runs at
    // two and one. Fails under RR-2, its first
    // strike of two standing as the second
    // figure and classing it last longer.
    // Fails under RR-3, its last reign of four
    // standing as the first figure and
    // classing it first longer. Fails under
    // RR-4, its first spell of none standing
    // as the second figure and classing it
    // first longer. Passes under RR-1, its
    // closing run standing at one as its first
    // stand does. Passes under RR-5, matched
    // standing unchanged under the exchange.
    // Passes under RR-6, the entry standing
    // outside the report's sections. Passes
    // under RR-7, its longest stand standing
    // at one as its first stand does. Passes
    // under RR-8, its longest stand standing
    // at one as its last stand does.
    let championship = load_example("championship.json");
    let series = &championship.series[0];
    assert_eq!(
        standclash_class(series),
        Some((StandclashClass::Matched, 1, 1))
    );
    assert_eq!(closing_run_of(series), 1);
    assert_eq!(first_stand_of(series), 1);
    assert_eq!(first_strike_of(series), 2);
    assert_eq!(last_stand_of(series), 1);
    assert_eq!(first_reign_of(series), 4);
    assert_eq!(last_reign_of(series), 4);
    assert_eq!(first_spell_of(series), 0);
    assert_eq!(longest_winner_run_of(series), 2);
    assert_eq!(longest_loser_run_of(series), 1);
}

#[test]
fn no_series_standing_in_a_single_run_stands_first_longer_or_last_longer() {
    // SC-10. The stopping rule census of
    // DH-97 over the enrolled eighty seven
    // series, the series standing in a run
    // under DH-36 with the winner's race wins
    // standing in a single run over the
    // decided record, standing at thirteen
    // series, and no series among them
    // standing first longer or last longer
    // under DH-96, every one standing matched.
    // Fails under RR-1, the closing runs
    // classing all thirteen first longer
    // there. Fails under RR-2, the first
    // strikes classing all thirteen last
    // longer there. Fails under RR-3, the last
    // reigns classing six of them first
    // longer and five of them last longer
    // there. Fails under RR-4, the first
    // spells classing five of them last
    // longer there. Passes under RR-5, the
    // exchange leaving matched standing.
    // Passes under RR-6, the census reading
    // the classes alone, where the sections
    // stand outside the count. Passes under
    // RR-7 and RR-8, the longest stands
    // classing all thirteen matched there.
    let mut in_a_run = 0;
    let mut first_longer = 0;
    let mut last_longer = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((class, _, _)) = standclash_class(series) else {
                continue;
            };
            let winner = winner_of(series).expect("a decided series");
            let runs = runs_of(&winner_flags(&decided_record(series), winner));
            if runs.len() == 1 {
                in_a_run += 1;
                if class == StandclashClass::FirstLonger {
                    first_longer += 1;
                }
                if class == StandclashClass::LastLonger {
                    last_longer += 1;
                }
            }
        }
    }
    assert_eq!(in_a_run, 13);
    assert_eq!(first_longer, 0);
    assert_eq!(last_longer, 0);
}

#[test]
fn the_first_stand_stands_at_the_last_reign_at_thirty_three_series() {
    // SC-11. The shadow census of DH-97 over
    // the enrolled eighty seven series, the
    // first stand standing at the last reign
    // of DH-68 at thirty three series. Fails
    // under RR-1, the closing runs standing at
    // the last reigns at twenty seven series
    // there. Fails under RR-3, the figure
    // standing at the last reign itself and
    // the count rising to the whole enrolment
    // of eighty seven series. Fails under
    // RR-7, the longest stands standing at the
    // last reigns at eighteen series there.
    // Passes under RR-2, the last stands
    // standing outside the count. Passes under
    // RR-4, the first spells standing outside
    // the count. Passes under RR-5, the
    // classes standing outside the count.
    // Passes under RR-6, the report standing
    // outside the count. Passes under RR-8,
    // the second figures standing outside the
    // count.
    let mut shadowed = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((_, first_stand, _)) = standclash_class(series) else {
                continue;
            };
            total += 1;
            if first_stand == last_reign_of(series) {
                shadowed += 1;
            }
        }
    }
    assert_eq!(total, 87);
    assert_eq!(shadowed, 33);
}

#[test]
fn a_series_at_a_wins_target_of_one_stands_matched() {
    // SC-12. The wins target one characterization
    // of DH-97. A series at a wins target of
    // one stands matched, the loser holding no
    // decided race and its first stand and its
    // last stand both standing at none. Fails
    // under RR-1, its closing run of one
    // standing as the first figure and
    // classing it first longer. Fails under
    // RR-2, its first strike of one standing
    // as the second figure and classing it
    // last longer. Fails under RR-3, its last
    // reign of one standing as the first
    // figure and classing it first longer.
    // Passes under RR-4, its first spell
    // standing at none as its last stand does,
    // the loser holding no race and the winner
    // standing behind at no place. Passes
    // under RR-5, matched standing unchanged
    // under the exchange. Passes under RR-6,
    // no section standing for a matched series
    // under either form. Passes under RR-7,
    // its longest stand standing at none as
    // its first stand does. Passes under
    // RR-8, its longest stand standing at none
    // as its last stand does.
    let dir = temp_dir("standclash_target_one");
    let _ = std::fs::remove_dir_all(&dir);
    let series = series_json(
        "task one",
        vec![ALPHA, BETA],
        1,
        vec![clear_win("race one", ALPHA, BETA)],
    );
    write_json(&dir, "series.json", &series);
    write_json(
        &dir,
        "championship.json",
        &championship_json(vec!["series.json"]),
    );
    let championship = load(&dir);
    assert_eq!(
        standclash_class(&championship.series[0]),
        Some((StandclashClass::Matched, 0, 0))
    );
}

#[test]
fn a_series_holding_no_winner_takes_no_class_and_no_section() {
    // SC-13. The no winner characterization
    // of DH-97. A series holding no winner
    // takes no class, and its report carries
    // the championship under the closing line
    // at one series and one no winner, no
    // section standing for it. Fails under no
    // variant of the eight. The reading stands
    // None ahead of every mutation, its
    // figures standing unread where no winner
    // stands, and the report stands outside
    // every class at that series, the closing
    // carrying it under no winner under every
    // form of the eight.
    let dir = temp_dir("standclash_no_winner");
    let _ = std::fs::remove_dir_all(&dir);
    let series = series_json(
        "task one",
        vec![ALPHA, BETA],
        3,
        vec![clear_win("race one", ALPHA, BETA)],
    );
    write_json(&dir, "series.json", &series);
    write_json(
        &dir,
        "championship.json",
        &championship_json(vec!["series.json"]),
    );
    let championship = load(&dir);
    assert_eq!(standclash_class(&championship.series[0]), None);
    assert_eq!(
        standclash_report(&championship),
        vec![
            "standclash".to_string(),
            "standclash, 1 series, 0 first longer, 0 last longer, 0 matched, 1 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn a_championship_holding_no_series_stands_refused_at_the_load() {
    // SC-14. The load boundary. A championship
    // holding no series stands refused at the
    // load with the one defect named at
    // DH-97. Fails under no variant of the
    // eight. The refusal stands at the load,
    // ahead of the reading, so no mutation of
    // the reading reaches it.
    let dir = temp_dir("standclash_empty");
    let _ = std::fs::remove_dir_all(&dir);
    write_json(&dir, "championship.json", &championship_json(vec![]));
    let (championship, defects) = load_championship_file(&dir.join("championship.json"));
    assert!(championship.is_none());
    assert_eq!(
        defects,
        vec!["field series holds no series files".to_string()]
    );
}

#[test]
fn the_depths_report_carries_no_section_standing_for_either_series() {
    // SC-15. The depths report sections pin,
    // the report standing at its header and
    // its closing alone, neither series
    // standing last longer. Fails under RR-4,
    // its first series' first spell of five
    // standing in the last stand's place and
    // classing it last longer, drawing its
    // section. Fails under RR-5, the exchange
    // classing its first series last longer,
    // drawing its section. Fails under RR-6,
    // its first series standing first longer
    // and drawing the section the mutation
    // carries. Passes under RR-1, its closing
    // runs classing both series first longer,
    // neither standing last longer for a
    // section to stand for. Passes under
    // RR-2, its first strikes standing at one
    // over both series and both standing
    // matched or first longer, neither
    // standing last longer. Passes under
    // RR-3, its last reigns standing at one
    // over both series and both classing
    // matched. Passes under RR-7, its longest
    // stands standing at two and one as their
    // first stands do. Passes under RR-8, its
    // longest stands classing both series
    // matched.
    let championship = load_example("constructed-depths.json");
    let report = standclash_report(&championship);
    assert_eq!(report.len(), 2);
    assert!(!report.iter().any(|line| line.starts_with("series ")));
}

#[test]
fn the_first_longer_stand_at_seventeen_series() {
    // SC-16. The first longer census of DH-97
    // over the enrolled eighty seven series,
    // the series standing first longer
    // standing at seventeen series. Fails
    // under RR-1, RR-3, RR-4, RR-5, RR-7, and
    // RR-8, the closing runs, the last
    // reigns, the first spells, the exchange,
    // and the longest stands in either seat
    // each moving the count there. Passes
    // under RR-2, the first strikes standing
    // in the last stands' place and classing
    // seventeen series first longer as the
    // first stands do. Passes under RR-6, the
    // classes standing outside the report's
    // sections.
    let mut first_longer = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            if let Some((class, _, _)) = standclash_class(series) {
                total += 1;
                if class == StandclashClass::FirstLonger {
                    first_longer += 1;
                }
            }
        }
    }
    assert_eq!(total, 87);
    assert_eq!(first_longer, 17);
}

#[test]
fn the_enrolled_championships_close_at_seventeen_first_longer_eleven_last_longer_and_fifty_nine_matched(
) {
    // SC-17. The aggregate closing counts of
    // DH-97 over the enrolled eighty seven
    // series, asserting eighty seven series,
    // seventeen first longer, eleven last
    // longer, fifty nine matched, and no
    // series holding no winner. Fails under
    // RR-1, RR-2, RR-3, RR-4, RR-5, RR-7, and
    // RR-8, the closing runs, the first
    // strikes, the last reigns, the first
    // spells, the exchange, and the longest
    // stands in either seat moving the
    // closing counts there. Passes under
    // RR-6, the closing standing as before
    // while its sections move.
    let mut totals = vec![0u64; 5];
    for championship in enrolled() {
        let report = standclash_report(&championship);
        let counts = closing_counts(report.last().expect("a closing"));
        for (index, count) in counts.iter().enumerate() {
            totals[index] += count;
        }
    }
    assert_eq!(totals, vec![87, 17, 11, 59, 0]);
}

#[test]
fn the_surveys_third_series_section_spans_its_decided_races() {
    // SC-18. The section span pin over the
    // survey championship's third series, the
    // one last longer series over the whole
    // enrolment carrying a survey section,
    // the section standing at the series line
    // and spanning its decided record at
    // places one through nine, its figure
    // line reading first stand one and last
    // stand three over the decided record.
    // Fails under RR-1, its closing run of two
    // standing as the first figure and
    // classing it last longer, its section
    // standing, the pin falling at its
    // figure line alone. Fails under RR-2, its
    // first strike of one standing as the
    // second figure and classing it matched,
    // its section standing down. Fails under
    // RR-4, its first spell of one standing
    // as the second figure and classing it
    // matched, its section standing down.
    // Fails under RR-5, the exchange classing
    // it first longer, its section standing
    // down. Fails under RR-6, the sections
    // standing for the first longer series
    // and this series losing its section.
    // Fails under RR-7, its longest stand of
    // three standing as the first figure and
    // classing it matched, its section
    // standing down. Passes under RR-3, its
    // last reign of one standing as the first
    // figure as its first stand does, its
    // class and its section standing as
    // before. Passes under RR-8, its longest
    // stand of three standing as the second
    // figure as its last stand does, its
    // class and its section standing as
    // before.
    let championship = load_example("survey-championship.json");
    let report = standclash_report(&championship);
    let start = report
        .iter()
        .position(|line| line.starts_with("series 3, "))
        .expect("a section");
    assert!(report[start + 2].starts_with("race 1, "));
    assert!(report[start + 10].starts_with("race 9, "));
    assert_eq!(
        report[start + 11],
        "first stand 1, last stand 3 over the decided record"
    );
}

#[test]
fn the_matched_stand_at_fifty_nine_series() {
    // SC-19. The matched census of DH-97 over
    // the enrolled eighty seven series, the
    // series standing matched standing at
    // fifty nine series. Fails under RR-1,
    // RR-2, RR-3, RR-4, RR-7, and RR-8, the
    // closing runs, the first strikes, the
    // last reigns, the first spells, and the
    // longest stands in either seat moving
    // the count there. Passes under RR-5, the
    // exchange leaving matched standing.
    // Passes under RR-6, the classes standing
    // outside the report's sections.
    let mut matched = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            if let Some((class, _, _)) = standclash_class(series) {
                total += 1;
                if class == StandclashClass::Matched {
                    matched += 1;
                }
            }
        }
    }
    assert_eq!(total, 87);
    assert_eq!(matched, 59);
}

#[test]
fn the_last_longer_stand_at_eleven_series() {
    // SC-20. The last longer census of DH-97
    // over the enrolled eighty seven series,
    // the series standing last longer standing
    // at eleven series. Fails under RR-1,
    // RR-2, RR-3, RR-4, RR-5, RR-7, and RR-8,
    // the closing runs, the first strikes, the
    // last reigns, the first spells, the
    // exchange, and the longest stands in
    // either seat each moving the count
    // there. Passes under RR-6, the classes
    // standing outside the report's sections.
    let mut last_longer = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            if let Some((class, _, _)) = standclash_class(series) {
                total += 1;
                if class == StandclashClass::LastLonger {
                    last_longer += 1;
                }
            }
        }
    }
    assert_eq!(total, 87);
    assert_eq!(last_longer, 11);
}
