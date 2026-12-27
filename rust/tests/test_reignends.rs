//! Pins for DH-100 and DH-101 in the Round 51
//! section of CONTRACT.md. The discrimination
//! record of this file stands pin by pin, and
//! no blanket claim stands over it. The
//! reignends reading, its library function,
//! and its command do not stand on the pre
//! round tree, so every pin in this file that
//! names the reignends reading is absent
//! there at compile time. That absence is
//! recorded once here and is not a
//! discrimination claim. The discrimination
//! each pin carries is against the stated
//! mutation of DH-100 beside it. Eight
//! mutations are named for the whole file.
//! TT-1, the closing run standing as the
//! first figure in the first reign's place.
//! TT-2, the first spell of DH-80 standing
//! as the second figure in the last reign's
//! place. TT-3, the longest reign standing
//! as the first figure. TT-4, the longest
//! spell standing as the second figure.
//! TT-5, the classes exchanged, a series
//! whose first reign stands above its last
//! reign standing last longer and a series
//! whose last reign stands above its first
//! reign standing first longer, matched
//! standing unchanged. TT-6, the report
//! carrying its sections for the first
//! longer series instead of the last
//! longer. TT-7, the first strike of DH-64
//! standing as the first figure. TT-8, the
//! last spell of DH-82 standing as the
//! second figure.

mod shared;

use std::path::{Path, PathBuf};

use deadheat::championship::{load_championship_file, Championship};
use deadheat::json::JsonValue;
use deadheat::races::decide_winner;
use deadheat::reignends::{reignends_class, reignends_report, ReignendsClass};
use deadheat::series::Series;
use num_bigint::BigInt;
use shared::*;

const ALPHA: &str = "alpha-1";
const BETA: &str = "beta-1";

const ENROLLED: [&str; 41] = [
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
    "constructed-reignends.json",
    "constructed-reigns.json",
    "constructed-runbalance.json",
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

fn first_reign_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&ahead_flags(&decided_record(series), winner))
        .into_iter()
        .next()
        .unwrap_or(0)
}

fn last_reign_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&ahead_flags(&decided_record(series), winner))
        .into_iter()
        .last()
        .unwrap_or(0)
}

fn longest_reign_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&ahead_flags(&decided_record(series), winner))
        .into_iter()
        .max()
        .unwrap_or(0)
}

fn first_spell_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&behind_flags(&decided_record(series), winner))
        .into_iter()
        .next()
        .unwrap_or(0)
}

fn longest_spell_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&behind_flags(&decided_record(series), winner))
        .into_iter()
        .max()
        .unwrap_or(0)
}

fn last_spell_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&behind_flags(&decided_record(series), winner))
        .into_iter()
        .last()
        .unwrap_or(0)
}

fn first_strike_of(series: &Series) -> u64 {
    let winner = winner_of(series).expect("a decided series");
    runs_of(&winner_flags(&decided_record(series), winner))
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

#[test]
fn the_constructed_pair_classes_its_drills_at_their_first_and_last_reigns() {
    // RE-1. The pair classification pin over
    // the constructed reignends championship.
    // Drill A seats birch as champion at a wins
    // target of five, winning five races to
    // three over the sequence WLWWLLWW from the
    // winner's seat, its first reign at one and
    // its last reign at two, last longer. Drill
    // B seats ash as champion at the same
    // target and split over WWLLWLWW, its first
    // reign at three and its last reign at two,
    // first longer. The pair shares its tally
    // family whole less the compared figures
    // and parts at the first reign alone within
    // that family. Fails under TT-1, the
    // closing runs standing at two over both
    // drills in the first reigns' place and
    // both classing matched there. Fails under
    // TT-2, the first spells standing at none
    // over both drills in the last reigns'
    // place and both classing first longer
    // there. Fails under TT-3, the longest
    // reigns standing at three over both drills
    // and drill A classing first longer there.
    // Fails under TT-4, the longest spells
    // standing at none over both drills and
    // both classing first longer there. Fails
    // under TT-5, the exchange classing drill A
    // first longer and drill B last longer.
    // Fails under TT-7, the first strikes
    // standing at one and two in the first
    // reigns' place and drill B classing
    // matched there. Fails under TT-8, the
    // last spells standing at none over both
    // drills and both classing first longer
    // there. Passes under TT-6, the entries
    // standing outside the report's sections.
    let championship = load_example("constructed-reignends.json");
    let first = &championship.series[0];
    let second = &championship.series[1];
    assert_eq!(
        reignends_class(first),
        Some((ReignendsClass::LastLonger, 1, 2))
    );
    assert_eq!(
        reignends_class(second),
        Some((ReignendsClass::FirstLonger, 3, 2))
    );
}

#[test]
fn the_survey_championship_closes_at_one_last_longer_and_five_matched() {
    // RE-2. The survey championship's closing
    // line, asserting one last longer and five
    // matched over its six series. Fails under
    // TT-1, the closing standing at three first
    // longer, two last longer, and one matched
    // there. Fails under TT-2, the closing
    // standing at four, none, and two there.
    // Fails under TT-3, the closing standing at
    // one, none, and five there. Fails under
    // TT-4, the closing standing as under TT-2
    // there. Fails under TT-5, the exchange
    // standing the closing at one first
    // longer, no last longer, and five matched.
    // Fails under TT-7, the closing standing at
    // one, three, and two there. Fails under
    // TT-8, the closing standing as under TT-2
    // there. Passes under TT-6, the closing
    // standing as before while its sections
    // move.
    let championship = load_example("survey-championship.json");
    let report = reignends_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("reignends, 6 series, 0 first longer, 1 last longer, 5 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![6, 0, 1, 5, 0]
    );
}

#[test]
fn the_league_championship_closes_at_one_first_longer_two_last_longer_and_seven_matched() {
    // RE-3. The league championship's closing
    // line, asserting one first longer, two
    // last longer, and seven matched over its
    // ten series. Fails under TT-1, the closing
    // standing at three first longer, one last
    // longer, and six matched there. Fails
    // under TT-2, the closing standing at six,
    // one, and three there. Fails under TT-3,
    // the closing standing at one, none, and
    // nine there. Fails under TT-4, the closing
    // standing as under TT-2 there. Fails under
    // TT-5, the exchange standing the closing
    // at two first longer, one last longer, and
    // seven matched. Fails under TT-7, the
    // closing standing at three, three, and
    // four there. Fails under TT-8, the closing
    // standing at seven, none, and three there.
    // Passes under TT-6, the closing standing
    // as before while its sections move.
    let championship = load_example("league-championship.json");
    let report = reignends_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("reignends, 10 series, 1 first longer, 2 last longer, 7 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![10, 1, 2, 7, 0]
    );
}

#[test]
fn the_championship_example_closes_at_two_matched_with_no_section() {
    // RE-4. The championship example's closing
    // line and its sections, asserting two
    // matched over its two series, with no
    // section standing for either series,
    // neither standing last longer. Fails under
    // TT-1, its first series' closing run of
    // one standing as the first figure and
    // classing it last longer, drawing its
    // section there. Fails under TT-2, the
    // first spells standing at none over both
    // series and both classing first longer
    // there. Fails under TT-4, the longest
    // spells standing at none over both series
    // as under TT-2 there. Fails under TT-7,
    // its first series' first strike of two
    // standing as the first figure and classing
    // it last longer, drawing its section
    // there. Fails under TT-8, the last spells
    // standing at none over both series as
    // under TT-2 there. Passes under TT-3, the
    // longest reigns standing at the first
    // reigns over both series and both standing
    // matched there. Passes under TT-5, matched
    // standing unchanged under the exchange.
    // Passes under TT-6, no series standing
    // first longer for a section to stand for.
    let championship = load_example("championship.json");
    let report = reignends_report(&championship);
    assert_eq!(
        report,
        vec![
            "reignends".to_string(),
            "reignends, 2 series, 0 first longer, 0 last longer, 2 matched, 0 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn the_constructed_depths_championship_closes_at_two_matched() {
    // RE-5. The constructed depths
    // championship's closing line, asserting
    // two matched over its two series. Fails
    // under TT-1, the closing runs standing at
    // three and two in the first reigns' place
    // and the closing standing at two first
    // longer there. Fails under TT-2, its first
    // series' first spell of five standing in
    // the last reign's place and the closing
    // standing at one last longer and one
    // matched there. Fails under TT-4, its
    // first series' longest spell of five
    // standing as under TT-2 there. Fails under
    // TT-8, its first series' last spell of
    // five standing as under TT-2 there.
    // Passes under TT-3, its longest reigns
    // standing at one over both series as their
    // first reigns do. Passes under TT-5,
    // matched standing unchanged under the
    // exchange. Passes under TT-6, the closing
    // standing as before while its sections
    // move. Passes under TT-7, its first
    // strikes standing at one over both series
    // as their first reigns do.
    let championship = load_example("constructed-depths.json");
    let report = reignends_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("reignends, 2 series, 0 first longer, 0 last longer, 2 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 0, 0, 2, 0]
    );
}

#[test]
fn the_constructed_reignends_championship_closes_at_one_first_longer_and_one_last_longer() {
    // RE-6. The constructed reignends
    // championship's closing line, asserting
    // one first longer and one last longer over
    // its two series, the pair standing built
    // for this reading. Fails under TT-1, the
    // closing runs standing at two over both
    // drills and the closing standing at two
    // matched there. Fails under TT-2, the
    // first spells standing at none over both
    // drills and the closing standing at two
    // first longer there. Fails under TT-3, the
    // longest reigns standing at three over
    // both drills and the closing standing as
    // under TT-2 there. Fails under TT-4, the
    // longest spells standing at none over both
    // drills and the closing standing as under
    // TT-2 there. Fails under TT-7, the first
    // strikes standing at one and two and the
    // closing standing at one last longer and
    // one matched there. Fails under TT-8, the
    // last spells standing at none over both
    // drills and the closing standing as under
    // TT-2 there. Passes under TT-5, the
    // exchange swapping the two drills'
    // classes and the closing standing as
    // before. Passes under TT-6, the closing
    // standing as before while its sections
    // move.
    let championship = load_example("constructed-reignends.json");
    let report = reignends_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("reignends, 2 series, 1 first longer, 1 last longer, 0 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 1, 1, 0, 0]
    );
}

#[test]
fn the_first_drill_stands_last_longer_at_a_first_reign_of_one_and_a_last_reign_of_two() {
    // RE-7. The first drill's entry assertion.
    // The drill stands last longer at a first
    // reign of one and a last reign of two, its
    // closing run standing at two, its first
    // strike at one, its first spell at none,
    // its longest reign at three, and its
    // longest spell at none. Fails under TT-1,
    // its closing run of two standing as the
    // first figure and classing it matched.
    // Fails under TT-2, its first spell of none
    // standing as the second figure and classing
    // it first longer. Fails under TT-3, its
    // longest reign of three standing as the
    // first figure and classing it first
    // longer. Fails under TT-4, its longest
    // spell of none standing as the second
    // figure and classing it first longer.
    // Fails under TT-5, the exchange classing
    // it first longer. Fails under TT-8, its
    // last spell of none standing as the second
    // figure and classing it first longer.
    // Passes under TT-6, the entry standing
    // outside the report's sections. Passes
    // under TT-7, its first strike of one
    // standing as its first reign does.
    let championship = load_example("constructed-reignends.json");
    let series = &championship.series[0];
    assert_eq!(
        reignends_class(series),
        Some((ReignendsClass::LastLonger, 1, 2))
    );
    assert_eq!(first_reign_of(series), 1);
    assert_eq!(last_reign_of(series), 2);
}

#[test]
fn the_second_drill_stands_first_longer_at_a_first_reign_of_three_and_a_last_reign_of_two() {
    // RE-8. The second drill's entry
    // assertion, the series standing first
    // longer at a first reign of three and a
    // last reign of two, its closing run at
    // two, its first strike at two, its first
    // spell at none, its longest reign at
    // three, and its longest spell at none.
    // Fails under TT-1, its closing run of two
    // standing as the first figure and classing
    // it matched. Fails under TT-2, its first
    // spell of none standing as the second
    // figure and the entry standing at three
    // and none there. Fails under TT-4, its
    // longest spell of none standing as under
    // TT-2 there. Fails under TT-5, the
    // exchange classing it last longer. Fails
    // under TT-7, its first strike of two
    // standing as the first figure and classing
    // it matched. Fails under TT-8, its last
    // spell of none standing as under TT-2
    // there. Passes under TT-3, its longest
    // reign of three standing as its first
    // reign does. Passes under TT-6, the entry
    // standing outside the report's sections.
    let championship = load_example("constructed-reignends.json");
    let series = &championship.series[1];
    assert_eq!(
        reignends_class(series),
        Some((ReignendsClass::FirstLonger, 3, 2))
    );
    assert_eq!(first_reign_of(series), 3);
    assert_eq!(last_reign_of(series), 2);
}

#[test]
fn the_championship_examples_first_series_stands_matched_at_four_and_four() {
    // RE-9. The championship example's first
    // series seat, the series standing matched
    // at a first reign of four and a last reign
    // of four, its first strike at two, its
    // closing run at one, its first spell at
    // none, its longest reign at four, and its
    // longest spell at none. Fails under TT-1,
    // its closing run of one standing as the
    // first figure and classing it last longer.
    // Fails under TT-2, its first spell of none
    // standing as the second figure and classing
    // it first longer. Fails under TT-4, its
    // longest spell of none standing as the
    // second figure as under TT-2 there. Fails
    // under TT-7, its first strike of two
    // standing as the first figure and classing
    // it last longer. Fails under TT-8, its
    // last spell of none standing as the second
    // figure as under TT-2 there. Passes under
    // TT-3, its longest reign of four standing
    // as its first reign does. Passes under
    // TT-5, matched standing unchanged under
    // the exchange. Passes under TT-6, the
    // entry standing outside the report's
    // sections.
    let championship = load_example("championship.json");
    let series = &championship.series[0];
    assert_eq!(
        reignends_class(series),
        Some((ReignendsClass::Matched, 4, 4))
    );
    assert_eq!(closing_run_of(series), 1);
    assert_eq!(first_reign_of(series), 4);
    assert_eq!(first_strike_of(series), 2);
    assert_eq!(last_reign_of(series), 4);
    assert_eq!(first_spell_of(series), 0);
    assert_eq!(longest_reign_of(series), 4);
    assert_eq!(longest_spell_of(series), 0);
    assert_eq!(last_spell_of(series), 0);
}

#[test]
fn every_series_standing_in_a_single_run_stands_matched() {
    // RE-10. The stopping rule census of
    // DH-101 over the enrolled ninety one
    // series, the series standing in a run
    // under DH-36 with the winner's race wins
    // standing in a single run over the
    // decided record, the closing run at two
    // or more, standing at thirteen series,
    // and every series among them standing
    // matched under DH-100, neither direction
    // standing above the other at any of them.
    // Fails under TT-1, the closing runs
    // classing nine of them first longer and
    // four matched there. Fails under TT-2,
    // the first spells classing six first
    // longer, five last longer, and two matched
    // there. Fails under TT-4, the longest
    // spells classing them as the first spells
    // do there. Fails under TT-7, the first
    // strikes classing them as the closing runs
    // do there. Fails under TT-8, the last
    // spells classing them as the first spells
    // do there. Passes under TT-3, the longest
    // reigns classing all thirteen matched
    // there. Passes under TT-5, matched
    // standing unchanged under the exchange.
    // Passes under TT-6, the census reading
    // the classes alone, where the sections
    // stand outside the count.
    let mut in_a_run = 0;
    let mut not_matched = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((class, _, _)) = reignends_class(series) else {
                continue;
            };
            let winner = winner_of(series).expect("a decided series");
            let runs = runs_of(&winner_flags(&decided_record(series), winner));
            if runs.len() == 1 && runs[0] >= 2 {
                in_a_run += 1;
                if class != ReignendsClass::Matched {
                    not_matched += 1;
                }
            }
        }
    }
    assert_eq!(in_a_run, 13);
    assert_eq!(not_matched, 0);
}

#[test]
fn the_first_reign_stands_at_the_first_spell_at_twenty_nine_series() {
    // RE-11. The shadow census of DH-101 over
    // the enrolled ninety one series, the first
    // reign standing at the first spell of
    // DH-80 at twenty nine series. Fails under
    // TT-1, the closing runs standing at the
    // first spells at twenty one series there.
    // Fails under TT-3, the figure standing at
    // the longest reign and the count standing
    // at twenty six series there. Fails under
    // TT-7, the first strikes standing at the
    // first spells at twenty three series
    // there. Passes under TT-2, the second
    // figures standing outside the count.
    // Passes under TT-4, the second figures
    // standing outside the count. Passes under
    // TT-5, the classes standing outside the
    // count. Passes under TT-6, the report
    // standing outside the count. Passes under
    // TT-8, the second figures standing outside
    // the count.
    let mut shadowed = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((_, first_reign, _)) = reignends_class(series) else {
                continue;
            };
            total += 1;
            if first_reign == first_spell_of(series) {
                shadowed += 1;
            }
        }
    }
    assert_eq!(total, 91);
    assert_eq!(shadowed, 29);
}

#[test]
fn a_series_at_a_wins_target_of_one_stands_matched() {
    // RE-12. The wins target one boundary of
    // DH-101. A series at a wins target of one
    // stands matched at a first reign of one
    // and a last reign of one, its only decided
    // race being the deciding race, a parting
    // from DH-99's streak longer at one and
    // none at this seat. Fails under TT-2, its
    // first spell of none standing as the
    // second figure and classing it first
    // longer. Fails under TT-4, its longest
    // spell of none standing as under TT-2
    // there. Fails under TT-8, its last spell
    // of none standing as under TT-2 there.
    // Passes under TT-1, its closing run of one
    // standing as the first figure and the
    // entry standing at one and one there.
    // Passes under TT-3, its longest reign of
    // one standing as the first figure there.
    // Passes under TT-5, matched standing
    // unchanged under the exchange. Passes
    // under TT-6, the entry standing outside
    // the report's sections. Passes under TT-7,
    // its first strike of one standing as the
    // first figure there.
    let dir = temp_dir("reignends_target_one");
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
        reignends_class(&championship.series[0]),
        Some((ReignendsClass::Matched, 1, 1))
    );
}

#[test]
fn a_series_holding_no_winner_takes_no_class_and_no_section() {
    // RE-13. The no winner characterization
    // of DH-101. A series holding no winner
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
    let dir = temp_dir("reignends_no_winner");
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
    assert_eq!(reignends_class(&championship.series[0]), None);
    assert_eq!(
        reignends_report(&championship),
        vec![
            "reignends".to_string(),
            "reignends, 1 series, 0 first longer, 0 last longer, 0 matched, 1 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn a_championship_holding_no_series_stands_refused_at_the_load() {
    // RE-14. The load boundary. A championship
    // holding no series stands refused at the
    // load with the one defect named at
    // DH-101. Fails under no variant of the
    // eight. The refusal stands at the load,
    // ahead of the reading, so no mutation of
    // the reading reaches it.
    let dir = temp_dir("reignends_empty");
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
    // RE-15. The depths report sections pin,
    // the report standing at its header and
    // its closing alone, neither series
    // standing last longer. Fails under TT-2,
    // its first series' first spell of five
    // standing in the last reign's place and
    // classing it last longer, drawing its
    // section. Fails under TT-4, its first
    // series' longest spell of five standing
    // as under TT-2 there. Fails under TT-8,
    // its first series' last spell of five
    // standing as under TT-2 there. Passes
    // under TT-1, its closing runs standing at
    // three and two and classing both series
    // first longer, neither standing last
    // longer for a section to stand for. Passes
    // under TT-3, its longest reigns standing
    // at one over both series and both standing
    // matched. Passes under TT-5, matched
    // standing unchanged under the exchange.
    // Passes under TT-6, no series standing
    // first longer over the depths pair for a
    // section to stand for. Passes under TT-7,
    // its first strikes standing at one over
    // both series and both standing matched.
    let championship = load_example("constructed-depths.json");
    let report = reignends_report(&championship);
    assert_eq!(report.len(), 2);
    assert!(!report.iter().any(|line| line.starts_with("series ")));
}

#[test]
fn the_first_longer_stand_at_seven_series() {
    // RE-16. The first longer census of
    // DH-101 over the enrolled ninety one
    // series, the series standing first longer
    // standing at seven series. Fails under
    // TT-1, the closing runs classing forty
    // nine series first longer there. Fails
    // under TT-2, the first spells classing
    // thirty nine there. Fails under TT-3, the
    // longest reigns classing eleven there.
    // Fails under TT-4, the longest spells
    // classing thirty six there. Fails under
    // TT-5, the exchange classing ten there.
    // Fails under TT-7, the first strikes
    // classing twenty nine there. Fails under
    // TT-8, the last spells classing forty
    // there. Passes under TT-6, the classes
    // standing outside the report's sections.
    let mut first_longer = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            if let Some((class, _, _)) = reignends_class(series) {
                total += 1;
                if class == ReignendsClass::FirstLonger {
                    first_longer += 1;
                }
            }
        }
    }
    assert_eq!(total, 91);
    assert_eq!(first_longer, 7);
}

#[test]
fn the_enrolled_championships_close_at_seven_first_longer_ten_last_longer_and_seventy_four_matched()
{
    // RE-17. The aggregate closing counts of
    // DH-101 over the enrolled ninety one
    // series, asserting ninety one series,
    // seven first longer, ten last longer,
    // seventy four matched, and no series
    // holding no winner. Fails under TT-1,
    // TT-2, TT-3, TT-4, TT-5, TT-7, and TT-8,
    // the closing runs, the first spells, the
    // longest reigns, the longest spells, the
    // exchange, the first strikes, and the
    // last spells moving the closing counts
    // there. Passes under TT-6, the closing
    // standing as before while its sections
    // move.
    let mut totals = vec![0u64; 5];
    for championship in enrolled() {
        let report = reignends_report(&championship);
        let counts = closing_counts(report.last().expect("a closing"));
        for (index, count) in counts.iter().enumerate() {
            totals[index] += count;
        }
    }
    assert_eq!(totals, vec![91, 7, 10, 74, 0]);
}

#[test]
fn the_surveys_fourth_series_section_spans_its_decided_races() {
    // RE-18. The section span pin over the
    // survey championship's fourth series, the
    // one last longer series over the whole
    // enrolment carrying a survey section, the
    // section standing at the series line and
    // spanning its decided record at places one
    // through five, its figure line reading
    // first reign one and last reign three over
    // the decided record. Fails under TT-1,
    // its closing run of three standing as the
    // first figure and classing it matched, its
    // section standing down. Fails under TT-2,
    // its first spell of none standing as the
    // second figure and classing it first
    // longer, its section standing down. Fails
    // under TT-3, its longest reign of three
    // standing as the first figure and classing
    // it matched, its section standing down.
    // Fails under TT-4, its longest spell of
    // none standing as the second figure as
    // under TT-2 there. Fails under TT-5, the
    // exchange classing it first longer, its
    // section standing down. Fails under TT-6,
    // the sections standing for the first
    // longer series and this series losing its
    // section. Fails under TT-8, its last spell
    // of none standing as the second figure as
    // under TT-2 there. Passes under TT-7, its
    // first strike of one standing as its first
    // reign does, its class and its section
    // standing as before.
    let championship = load_example("survey-championship.json");
    let report = reignends_report(&championship);
    let start = report
        .iter()
        .position(|line| line.starts_with("series 4, "))
        .expect("a section");
    assert!(report[start + 2].starts_with("race 1, "));
    assert!(report[start + 6].starts_with("race 5, "));
    assert_eq!(
        report[start + 7],
        "first reign 1, last reign 3 over the decided record"
    );
}

#[test]
fn the_matched_stand_at_seventy_four_series() {
    // RE-19. The matched census of DH-101 over
    // the enrolled ninety one series, the
    // series standing matched standing at
    // seventy four series. Fails under TT-1,
    // the closing runs classing thirty series
    // matched there. Fails under TT-2, the
    // first spells classing twenty nine there.
    // Fails under TT-3, the longest reigns
    // classing eighty there. Fails under TT-4,
    // the longest spells classing twenty five
    // there. Fails under TT-7, the first
    // strikes classing thirty eight there.
    // Fails under TT-8, the last spells
    // classing thirty one there. Passes under
    // TT-5, the exchange leaving matched
    // standing. Passes under TT-6, the classes
    // standing outside the report's sections.
    let mut matched = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            if let Some((class, _, _)) = reignends_class(series) {
                total += 1;
                if class == ReignendsClass::Matched {
                    matched += 1;
                }
            }
        }
    }
    assert_eq!(total, 91);
    assert_eq!(matched, 74);
}

#[test]
fn the_last_longer_stand_at_ten_series() {
    // RE-20. The last longer census of DH-101
    // over the enrolled ninety one series, the
    // series standing last longer standing at
    // ten series. Fails under TT-1, the closing
    // runs classing twelve series last longer
    // there. Fails under TT-2, the first spells
    // classing twenty three there. Fails under
    // TT-3, the longest reigns classing no
    // series last longer there. Fails under
    // TT-4, the longest spells classing thirty
    // there. Fails under TT-5, the exchange
    // classing seven there. Fails under TT-7,
    // the first strikes classing twenty four
    // there. Fails under TT-8, the last spells
    // classing twenty there. Passes under TT-6,
    // the classes standing outside the report's
    // sections.
    let mut last_longer = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            if let Some((class, _, _)) = reignends_class(series) {
                total += 1;
                if class == ReignendsClass::LastLonger {
                    last_longer += 1;
                }
            }
        }
    }
    assert_eq!(total, 91);
    assert_eq!(last_longer, 10);
}
