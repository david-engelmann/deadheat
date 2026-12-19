//! Pins for DH-90 and DH-91 in the Round 46
//! section of CONTRACT.md. The discrimination
//! record of this file stands pin by pin, and
//! no blanket claim stands over it. The
//! tailclash reading, its library function,
//! and its command do not stand on the pre
//! round tree, so every pin in this file that
//! names the tailclash reading is absent
//! there at compile time. That absence is
//! recorded once here and is not a
//! discrimination claim. The discrimination
//! each pin carries is against the stated
//! mutation of DH-90 beside it. Eight
//! mutations are named for the whole file.
//! OO-1, the first strike of DH-64 standing as
//! the first figure in the closing run's
//! place. OO-2, the last stand of DH-60
//! standing as the second figure in the first
//! stand's place. OO-3, the last reign of
//! DH-74 standing as the first figure. OO-4,
//! the first spell of DH-72 standing as the
//! second figure. OO-5, the classes exchanged,
//! a series whose closing run stands above
//! its first stand standing stand longer and
//! a series whose first stand stands above
//! its closing run standing closing longer,
//! matched standing unchanged. OO-6, the
//! report carrying its sections for the
//! closing longer series instead of the stand
//! longer. OO-7, the longest run of race wins
//! of the winner standing as the first figure.
//! OO-8, the longest run of race wins of the
//! loser standing as the second figure.

mod shared;

use std::path::{Path, PathBuf};

use deadheat::championship::{load_championship_file, Championship};
use deadheat::json::JsonValue;
use deadheat::races::decide_winner;
use deadheat::series::Series;
use deadheat::tailclash::{tailclash_class, tailclash_report, TailclashClass};
use num_bigint::BigInt;
use shared::*;

const ALPHA: &str = "alpha-1";
const BETA: &str = "beta-1";

const ENROLLED: [&str; 37] = [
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
fn the_constructed_pair_classes_its_drills_at_their_last_and_first_figures() {
    // TC-1. The pair classification pin over
    // the constructed tailclash championship.
    // Drill A seats birch as champion at a wins
    // target of five, winning five races to
    // four over the sequence LWWLLWWLW, its
    // closing run at one and its first stand
    // at one, matched. Drill B seats ash as
    // champion at the same target and split
    // over LWWLWLLWW, its closing run at two
    // and its first stand at one, closing
    // longer. The pair shares its tally family
    // whole and parts at the closing run alone
    // within that family. Fails under OO-1,
    // the first strikes standing at two over
    // both drills in the closing runs' place
    // and drill A classing closing longer
    // there. Fails under OO-2, the last stands
    // standing at one and two in the first
    // stands' place and drill B classing
    // matched there. Fails under OO-3, the
    // last reigns standing at one over both
    // drills and drill B classing matched
    // there. Fails under OO-5, the exchange
    // classing drill B stand longer. Fails
    // under OO-7, the longest runs standing at
    // two over both drills and drill A
    // classing closing longer there. Fails
    // under OO-8, the longest stands standing
    // at two over both drills and drill A
    // classing stand longer there. Passes
    // under OO-4, the first spells standing at
    // one over both drills as their first
    // stands do. Passes under OO-6, the
    // entries standing outside the report's
    // sections.
    let championship = load_example("constructed-tailclash.json");
    let first = &championship.series[0];
    let second = &championship.series[1];
    assert_eq!(
        tailclash_class(first),
        Some((TailclashClass::Matched, 1, 1))
    );
    assert_eq!(
        tailclash_class(second),
        Some((TailclashClass::ClosingLonger, 2, 1))
    );
}

#[test]
fn the_survey_championship_closes_at_three_closing_longer_one_stand_longer_and_two_matched() {
    // TC-2. The survey championship's closing
    // line, asserting three closing longer, one
    // stand longer, and two matched over its
    // six series. Fails under OO-2, the last
    // stands classing its third series stand
    // longer there and the closing standing at
    // three, two, and one. Fails under OO-3,
    // the last reigns classing its second
    // series closing longer there. Fails under
    // OO-4, the first spells classing its
    // second series closing longer there.
    // Fails under OO-5, the exchange standing
    // the closing at one, three, and two.
    // Fails under OO-7, the longest runs
    // classing its second series closing
    // longer there. Fails under OO-8, the
    // longest stands classing its third series
    // stand longer there. Passes under OO-1,
    // the first strikes classing the survey
    // series as their closing runs do and the
    // closing standing as before. Passes under
    // OO-6, the closing standing as before
    // while its sections move.
    let championship = load_example("survey-championship.json");
    let report = tailclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("tailclash, 6 series, 3 closing longer, 1 stand longer, 2 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![6, 3, 1, 2, 0]
    );
}

#[test]
fn the_league_championship_closes_at_six_closing_longer_one_stand_longer_and_three_matched() {
    // TC-3. The league championship's closing
    // line, asserting six closing longer, one
    // stand longer, and three matched over its
    // ten series. Fails under OO-1, the first
    // strikes classing its second series stand
    // longer there. Fails under OO-3, the last
    // reigns classing its fifth series matched
    // there. Fails under OO-4, the first
    // spells classing its seventh series
    // matched there. Fails under OO-5, the
    // exchange standing the closing apart.
    // Fails under OO-7, the longest runs
    // classing its third series closing
    // longer there. Passes under OO-2, the
    // last stands classing the league series
    // as their first stands do and the closing
    // standing as before. Passes under OO-6,
    // the closing standing as before while its
    // sections move. Passes under OO-8, the
    // longest stands classing the league
    // series as their first stands do.
    let championship = load_example("league-championship.json");
    let report = tailclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("tailclash, 10 series, 6 closing longer, 1 stand longer, 3 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![10, 6, 1, 3, 0]
    );
}

#[test]
fn the_championship_example_closes_at_one_closing_longer_and_one_matched_with_no_section() {
    // TC-4. The championship example's closing
    // line and its sections, asserting one
    // closing longer and one matched over its
    // two series, with no section standing for
    // either series, neither standing stand
    // longer. Fails under OO-1, the first
    // strike of two at its first series
    // standing in the closing run's place and
    // classing it closing longer. Fails under
    // OO-3, its first series' last reign of
    // four standing as the first figure and
    // classing it closing longer. Fails under
    // OO-4, its first series' first spell of
    // none standing as the second figure and
    // classing it closing longer. Fails under
    // OO-5, the exchange classing its second
    // series stand longer and drawing its
    // section. Fails under OO-6, the sections
    // standing for the closing longer series
    // and its second series drawing a section
    // there. Fails under OO-7, its first
    // series' longest run of two standing as
    // the first figure and classing it closing
    // longer. Passes under OO-2, the last
    // stands standing at the first stands at
    // both series. Passes under OO-8, the
    // longest stands standing at the first
    // stands at both series.
    let championship = load_example("championship.json");
    let report = tailclash_report(&championship);
    assert_eq!(
        report,
        vec![
            "tailclash".to_string(),
            "tailclash, 2 series, 1 closing longer, 0 stand longer, 1 matched, 0 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn the_constructed_depths_championship_closes_at_two_closing_longer() {
    // TC-5. The constructed depths
    // championship's closing line, asserting
    // two closing longer over its two series.
    // Fails under OO-1, its first strikes
    // standing at one over both series and
    // classing the first stand longer and the
    // second matched. Fails under OO-3, its
    // last reigns standing at one over both
    // series in the same seats. Fails under
    // OO-4, its first series' first spell of
    // five standing in the first stand's place
    // and classing it stand longer. Fails
    // under OO-5, the exchange classing both
    // series stand longer. Passes under OO-2,
    // its last stands standing at one over
    // both series and both standing closing
    // longer there. Passes under OO-6, the
    // closing standing as before while its
    // sections move. Passes under OO-7, its
    // longest runs standing at three and two
    // as their closing runs do. Passes under
    // OO-8, its longest stands standing at two
    // and one and both standing closing longer
    // there.
    let championship = load_example("constructed-depths.json");
    let report = tailclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("tailclash, 2 series, 2 closing longer, 0 stand longer, 0 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 2, 0, 0, 0]
    );
}

#[test]
fn the_constructed_tailclash_championship_closes_at_one_closing_longer_and_one_matched() {
    // TC-6. The constructed tailclash
    // championship's closing line, asserting
    // one closing longer and one matched over
    // its two series, the pair standing built
    // for this reading. Fails under OO-1,
    // OO-2, OO-3, OO-5, OO-7, and OO-8, the
    // first strikes, the last stands, the last
    // reigns, the exchange, the longest runs,
    // and the longest stands classing the two
    // drills apart from their tailclash
    // classes there. Passes under OO-4, the
    // first spells standing at one over both
    // drills as their first stands do. Passes
    // under OO-6, the closing standing as
    // before while its sections move.
    let championship = load_example("constructed-tailclash.json");
    let report = tailclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("tailclash, 2 series, 1 closing longer, 0 stand longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 1, 0, 1, 0]
    );
}

#[test]
fn the_first_drill_stands_matched_at_a_closing_run_of_one_and_a_first_stand_of_one() {
    // TC-7. The first drill's entry assertion.
    // The drill stands matched at a closing
    // run of one and a first stand of one, its
    // first strike standing at two, its last
    // stand at one, and its longest run and
    // longest stand at two and two. Fails
    // under OO-1, its first strike of two
    // standing as the first figure and
    // classing it closing longer. Fails under
    // OO-7, its longest run of two standing as
    // the first figure and classing it closing
    // longer. Fails under OO-8, its longest
    // stand of two standing as the second
    // figure and classing it stand longer.
    // Passes under OO-2, its last stand
    // standing at one as its first stand does.
    // Passes under OO-3, its last reign
    // standing at one as its closing run does.
    // Passes under OO-4, its first spell
    // standing at one as its first stand does.
    // Passes under OO-5, matched standing
    // unchanged under the exchange. Passes
    // under OO-6, the entry standing outside
    // the report's sections.
    let championship = load_example("constructed-tailclash.json");
    let series = &championship.series[0];
    assert_eq!(
        tailclash_class(series),
        Some((TailclashClass::Matched, 1, 1))
    );
    assert_eq!(closing_run_of(series), 1);
    assert_eq!(first_stand_of(series), 1);
}

#[test]
fn the_second_drill_stands_closing_longer_at_a_closing_run_of_two_and_a_first_stand_of_one() {
    // TC-8. The second drill's entry
    // assertion, the series standing closing
    // longer at a closing run of two and a
    // first stand of one, its first strike at
    // two, its last stand at two, its last
    // reign at one, its first spell at one,
    // and its longest stand at two. Fails
    // under OO-2, its last stand of two
    // standing as the second figure and
    // classing it matched. Fails under OO-3,
    // its last reign of one standing as the
    // first figure and classing it matched.
    // Fails under OO-5, the exchange classing
    // it stand longer. Fails under OO-8, its
    // longest stand of two standing as the
    // second figure and classing it matched.
    // Passes under OO-1, its first strike
    // standing at two as its closing run does.
    // Passes under OO-4, its first spell
    // standing at one as its first stand does.
    // Passes under OO-6, the entry standing
    // outside the report's sections. Passes
    // under OO-7, its longest run standing at
    // two as its closing run does.
    let championship = load_example("constructed-tailclash.json");
    let series = &championship.series[1];
    assert_eq!(
        tailclash_class(series),
        Some((TailclashClass::ClosingLonger, 2, 1))
    );
    assert_eq!(closing_run_of(series), 2);
    assert_eq!(first_stand_of(series), 1);
    assert_eq!(first_strike_of(series), 2);
    assert_eq!(last_stand_of(series), 2);
}

#[test]
fn the_championship_examples_first_series_stands_matched_at_one_and_one() {
    // TC-9. The championship example's first
    // series seat, the series standing matched
    // at a closing run of one and a first
    // stand of one, its first strike at two,
    // its last stand at one, its first reign
    // at four, its last reign at four, its
    // first spell at none, and its longest
    // runs at two and one. Fails under OO-1,
    // its first strike of two standing as the
    // first figure and classing it closing
    // longer. Fails under OO-3, its last reign
    // of four standing as the first figure and
    // its figures standing apart there. Fails
    // under OO-4, its first spell of none
    // standing as the second figure and its
    // figures standing apart there. Fails
    // under OO-7, its longest run of two
    // standing as the first figure and
    // classing it closing longer. Passes under
    // OO-2, its last stand standing at one as
    // its first stand does. Passes under OO-5,
    // matched standing unchanged under the
    // exchange. Passes under OO-6, the entry
    // standing outside the report's sections.
    // Passes under OO-8, its longest stand
    // standing at one as its first stand does.
    let championship = load_example("championship.json");
    let series = &championship.series[0];
    assert_eq!(
        tailclash_class(series),
        Some((TailclashClass::Matched, 1, 1))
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
fn no_series_standing_in_a_run_stands_stand_longer_or_matched() {
    // TC-10. The stopping rule census of
    // DH-91 over the enrolled eighty three
    // series, the series standing in a run
    // under DH-36, the winner's race wins
    // standing in a single run over the
    // decided record, standing at thirteen
    // series, and no series among them
    // standing stand longer or matched under
    // DH-90, every one standing closing
    // longer. Fails under OO-3, the last
    // reigns classing five of them stand
    // longer and two of them matched there.
    // Fails under OO-4, the first spells
    // classing two of them stand longer and
    // three of them matched there. Fails under
    // OO-5, the exchange classing all thirteen
    // stand longer there. Passes under OO-1,
    // OO-2, OO-7, and OO-8, the first strikes,
    // the last stands, the longest runs, and
    // the longest stands classing all thirteen
    // closing longer there. Passes under OO-6,
    // the census reading the classes alone,
    // where the sections stand outside the
    // count.
    let mut in_a_run = 0;
    let mut stand_longer = 0;
    let mut matched = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((class, _, _)) = tailclash_class(series) else {
                continue;
            };
            let winner = winner_of(series).expect("a decided series");
            let runs = runs_of(&winner_flags(&decided_record(series), winner));
            if runs.len() == 1 {
                in_a_run += 1;
                if class == TailclashClass::StandLonger {
                    stand_longer += 1;
                }
                if class == TailclashClass::Matched {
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
fn the_closing_run_stands_at_the_last_reign_at_twenty_four_series() {
    // TC-11. The shadow census of DH-90 over
    // the enrolled eighty three series, the
    // closing run standing at the last reign
    // at exactly twenty four series, the
    // closing run and the last reign of the
    // winner standing together at those series
    // and apart at the rest. Fails under OO-1,
    // the first strikes standing at the last
    // reigns at thirty three series there.
    // Fails under OO-3, the figure standing at
    // the last reign itself and the count
    // rising to the whole enrolment. Fails
    // under OO-7, the longest runs standing at
    // the last reigns at fourteen series
    // there. Passes under OO-2, OO-4, OO-5,
    // OO-6, and OO-8, the census reading the
    // first figure alone at the entry, where
    // the second figures, the classes, and the
    // sections stand outside the count.
    let mut whole = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (_, closing_run, _) = match tailclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if closing_run == last_reign_of(series) {
                whole += 1;
            }
        }
    }
    assert_eq!(whole, 24);
}

#[test]
fn a_series_at_a_wins_target_of_one_stands_closing_longer() {
    // TC-12. The wins target one fixture, a
    // series of one decided race at a target
    // of one, its winner winning the one race
    // the record holds before the decision,
    // standing closing longer at a closing run
    // of one and a first stand of none, its
    // only decided race being the deciding
    // race. Fails under OO-5 alone, the
    // exchange classing the series stand
    // longer. Passes under OO-1 and OO-3, the
    // first strike and the last reign standing
    // at one as the closing run does. Passes
    // under OO-2 and OO-4, the last stand and
    // the first spell standing at none as the
    // first stand does. Passes under OO-6, no
    // section standing for a series in no
    // stand longer class under either form.
    // Passes under OO-7, the longest run
    // standing at one as the closing run does.
    // Passes under OO-8, the longest stand
    // standing at none, the loser holding no
    // race of the record.
    let dir = temp_dir("tailclash-tc12");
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
        tailclash_class(&championship.series[0]),
        Some((TailclashClass::ClosingLonger, 1, 0))
    );
}

#[test]
fn a_series_holding_no_winner_takes_no_class_and_no_section() {
    // TC-13. The roster's characterization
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
    // DH-90 and DH-91 stands pinned in words.
    let dir = temp_dir("tailclash-tc13");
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
    assert_eq!(tailclash_class(&championship.series[0]), None);
    assert_eq!(
        tailclash_report(&championship),
        vec![
            "tailclash".to_string(),
            "tailclash, 1 series, 0 closing longer, 0 stand longer, 0 matched, 1 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn a_championship_holding_no_series_stands_refused_at_the_load() {
    // TC-14. The empty report form pin. A
    // championship holding no series at all
    // stands refused at the load, the empty
    // series list drawing the one defect
    // field series holds no series files, so
    // no championship stands for a report to
    // stand over. The pin falls under no
    // mutation of the eight, no series
    // standing in the championship for any
    // mutation to read, and it stands in the
    // roster so the load boundary of DH-91
    // stands pinned in words.
    let dir = temp_dir("tailclash-tc14");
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
    // TC-15. The depths sections pin. The
    // section form over the constructed
    // depths championship, neither of its two
    // series standing stand longer, both
    // standing closing longer, so no section
    // stands for either series and the report
    // stands at its header and its closing
    // alone. Fails under OO-1, its first
    // series' first strike of one standing as
    // the first figure and classing it stand
    // longer, its section standing there.
    // Fails under OO-3, its first series' last
    // reign of one standing in the same seat.
    // Fails under OO-4, its first series'
    // first spell of five standing as the
    // second figure and classing it stand
    // longer, its section standing there.
    // Fails under OO-5, the exchange classing
    // both series stand longer and their
    // sections standing there. Fails under
    // OO-6, the sections standing for the
    // closing longer series and both series
    // drawing sections there. Passes under
    // OO-2, its last stands standing at one
    // over both series and both standing
    // closing longer there. Passes under OO-7,
    // its longest runs standing at three and
    // two as their closing runs do and both
    // standing closing longer there. Passes
    // under OO-8, its longest stands standing
    // at two and one and both standing closing
    // longer there.
    let championship = load_example("constructed-depths.json");
    let report = tailclash_report(&championship);
    assert_eq!(report.len(), 2);
    assert!(report.iter().all(|line| !line.starts_with("series ")));
}

#[test]
fn the_closing_longer_stand_at_fifty_series() {
    // TC-16. The closing longer census of
    // DH-90 over the enrolled eighty three
    // series, the series whose closing run
    // stands above their first stand standing
    // at exactly fifty. Fails under OO-1,
    // OO-2, OO-3, OO-4, OO-5, OO-7, and OO-8,
    // the first strikes, the last stands, the
    // last reigns, the first spells, the
    // exchange, the longest runs, and the
    // longest stands classing the enrolment's
    // series apart from their tailclash
    // classes there. Passes under OO-6, the
    // census reading the classes alone, where
    // the sections stand outside the count.
    let mut closing_longer = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match tailclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == TailclashClass::ClosingLonger {
                closing_longer += 1;
            }
        }
    }
    assert_eq!(closing_longer, 50);
}

#[test]
fn the_enrolled_championships_close_at_fifty_closing_longer_six_stand_longer_and_twenty_seven_matched(
) {
    // TC-17. The aggregate closing over the
    // enrolled eighty three series of the
    // thirty seven championships, asserting
    // fifty closing longer, six stand longer,
    // twenty seven matched, and none holding
    // no winner, summed over the closing line
    // of each championship's report. Fails
    // under OO-1, OO-2, OO-3, OO-4, OO-5,
    // OO-7, and OO-8, the fields of the
    // enrolment moving under each. Passes
    // under OO-6, the closings standing as
    // before while their sections move.
    let mut totals = vec![0u64; 5];
    for championship in enrolled() {
        let report = tailclash_report(&championship);
        let counts = closing_counts(report.last().expect("a closing"));
        for (index, count) in counts.iter().enumerate() {
            totals[index] += count;
        }
    }
    assert_eq!(totals, vec![83, 50, 6, 27, 0]);
}

#[test]
fn the_surveys_second_series_section_spans_its_decided_races() {
    // TC-18. The span pin on the survey
    // championship's second series, the one
    // stand longer series of that championship,
    // standing alone in its class there. Its
    // section's race lines stand numbered by
    // the counting walk's place among the
    // decided races at the record places one
    // through six whole, no place standing
    // skipped inside the span, every race of
    // its record holding a winner, and its
    // figure line stands at a closing run of
    // one and a first stand of two. Fails
    // under OO-1, its first strike of three
    // standing as the first figure and the
    // series classing closing longer there,
    // its section falling away. Fails under
    // OO-3, its last reign of six standing as
    // the first figure and the series classing
    // closing longer there, its section
    // falling away. Fails under OO-4, its
    // first spell of none standing as the
    // second figure and the series classing
    // closing longer there, its section
    // falling away. Fails under OO-5, the
    // series classing closing longer under the
    // exchange and its section falling away.
    // Fails under OO-6, the sections standing
    // for the closing longer series and this
    // series losing its section. Fails under
    // OO-7, its longest run of three standing
    // as the first figure and the series
    // classing closing longer there, its
    // section falling away. Passes under OO-2,
    // its last stand standing at two as its
    // first stand does and the section
    // standing as before. Passes under OO-8,
    // its longest stand standing at two as its
    // first stand does.
    let championship = load_example("survey-championship.json");
    let report = tailclash_report(&championship);
    let start = report
        .iter()
        .position(|line| line.starts_with("series 2,"))
        .expect("the second series' section");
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
    assert_eq!(places, vec![1, 2, 3, 4, 5, 6]);
    assert!(report.contains(&"closing run 1, first stand 2 over the decided record".to_string()));
}

#[test]
fn the_matched_stand_at_twenty_seven_series() {
    // TC-19. The matched census of DH-90 over
    // the enrolled eighty three series, the
    // series whose closing run and first stand
    // stand equal standing at exactly twenty
    // seven. Fails under OO-1, OO-2, OO-3,
    // OO-4, OO-7, and OO-8, the first strikes,
    // the last stands, the last reigns, the
    // first spells, the longest runs, and the
    // longest stands standing at the two
    // figures at other series there. Passes
    // under OO-5, matched standing unchanged
    // under the exchange. Passes under OO-6,
    // the census reading the classes alone,
    // where the sections stand outside the
    // count.
    let mut matched = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match tailclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == TailclashClass::Matched {
                matched += 1;
            }
        }
    }
    assert_eq!(matched, 27);
}

#[test]
fn the_stand_longer_stand_at_six_series() {
    // TC-20. The stand longer census of DH-90
    // over the enrolled eighty three series,
    // the series whose first stand stands
    // above their closing run standing at
    // exactly six. Fails under OO-1, OO-3,
    // OO-4, OO-5, OO-7, and OO-8, the first
    // strikes, the last reigns, the first
    // spells, the exchange, the longest runs,
    // and the longest stands classing the
    // enrolment's series apart there. Passes
    // under OO-2, the last stands classing the
    // enrolment's series to the same six
    // there. Passes under OO-6, the census
    // reading the classes alone, where the
    // sections stand outside the count.
    let mut stand_longer = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match tailclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == TailclashClass::StandLonger {
                stand_longer += 1;
            }
        }
    }
    assert_eq!(stand_longer, 6);
}
