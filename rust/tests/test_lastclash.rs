//! Pins for DH-86 and DH-87 in the Round 44
//! section of CONTRACT.md. The discrimination
//! record of this file stands pin by pin, and
//! no blanket claim stands over it. The
//! lastclash reading, its library function,
//! and its command do not stand on the pre
//! round tree, so every pin in this file that
//! names the lastclash reading is absent
//! there at compile time. That absence is
//! recorded once here and is not a
//! discrimination claim. The discrimination
//! each pin carries is against the stated
//! mutation of DH-86 beside it. Eight
//! mutations are named for the whole file.
//! MM-1, the first strike of DH-84 standing as
//! the first figure in the closing run's
//! place. MM-2, the first stand of DH-84
//! standing as the second figure in the last
//! stand's place. MM-3, the first reign of
//! DH-72 standing as the first figure. MM-4,
//! the first spell of DH-72 standing as the
//! second figure. MM-5, the classes exchanged,
//! a series whose closing run stands above
//! its last stand standing stand longer and
//! a series whose last stand stands above
//! its closing run standing closing longer,
//! matched standing unchanged. MM-6, the
//! report carrying its sections for the
//! closing longer series instead of the stand
//! longer. MM-7, the longest run of race wins
//! of the winner standing as the first figure.
//! MM-8, the longest run of race wins of the
//! loser standing as the second figure.

mod shared;

use std::path::{Path, PathBuf};

use deadheat::championship::{load_championship_file, Championship};
use deadheat::json::JsonValue;
use deadheat::lastclash::{lastclash_class, lastclash_report, LastclashClass};
use deadheat::races::decide_winner;
use deadheat::series::Series;
use num_bigint::BigInt;
use shared::*;

const ALPHA: &str = "alpha-1";
const BETA: &str = "beta-1";

const ENROLLED: [&str; 35] = [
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

#[test]
fn the_constructed_pair_classes_its_drills_at_their_closing_and_last_figures() {
    // LC-1. The pair classification pin over
    // the constructed lastclash championship.
    // Drill A seats birch as champion at a wins
    // target of five, winning five races to
    // four over the sequence WLLWLWWLW, its
    // closing run at one and its last stand
    // at one, matched. Drill B seats ash as
    // champion at the same target and split
    // over WLWLLWLWW, its closing run at two
    // and its last stand at one, closing
    // longer. The pair shares its tally family
    // whole and parts at the closing run alone
    // within that family. Fails under MM-1,
    // the first strikes standing at one over
    // both drills in the closing runs' place
    // and drill B classing matched there.
    // Fails under MM-2, the first stands
    // standing at two and one in the last
    // stands' place and drill A classing stand
    // longer there. Fails under MM-3, the
    // first reigns standing at one over both
    // drills and drill B classing matched
    // there. Fails under MM-5, the exchange
    // classing drill B stand longer. Fails
    // under MM-7, the longest runs standing at
    // two over both drills and drill A
    // classing closing longer there. Fails
    // under MM-8, the longest stands standing
    // at two and one and drill A classing
    // stand longer there. Passes under MM-4,
    // the first spells standing at one over
    // both drills as their last stands do.
    // Passes under MM-6, the entry standing
    // outside the report's sections.
    let championship = load_example("constructed-lastclash.json");
    let first = &championship.series[0];
    let second = &championship.series[1];
    assert_eq!(
        lastclash_class(first),
        Some((LastclashClass::Matched, 1, 1))
    );
    assert_eq!(
        lastclash_class(second),
        Some((LastclashClass::ClosingLonger, 2, 1))
    );
}

#[test]
fn the_survey_championship_closes_at_two_closing_longer_two_stand_longer_and_two_matched() {
    // LC-2. The survey championship's closing
    // line, asserting two closing longer, two
    // stand longer, and two matched over its
    // six series. Fails under MM-1, MM-2,
    // MM-3, MM-4, and MM-7, the first strikes,
    // the first stands, the first reigns, the
    // first spells, and the longest runs
    // classing the survey series apart from
    // their lastclash classes there. Passes
    // under MM-5, the exchange standing the
    // two closing longer and the two stand
    // longer series in each other's places
    // and the closing standing as before.
    // Passes under MM-6, the closing standing
    // as before while its sections move.
    // Passes under MM-8, the longest stands
    // classing the survey series as their
    // last stands do.
    let championship = load_example("survey-championship.json");
    let report = lastclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("lastclash, 6 series, 2 closing longer, 2 stand longer, 2 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![6, 2, 2, 2, 0]
    );
}

#[test]
fn the_league_championship_closes_at_six_closing_longer_one_stand_longer_and_three_matched() {
    // LC-3. The league championship's closing
    // line, asserting six closing longer, one
    // stand longer, and three matched over its
    // ten series. Fails under MM-3, MM-4,
    // MM-5, and MM-7, the first reigns, the
    // first spells, the exchange, and the
    // longest runs classing the league series
    // apart from their lastclash classes
    // there. Passes under MM-1, the first
    // strikes classing the league series as
    // their closing runs do. Passes under
    // MM-2, the first stands classing them as
    // their last stands do. Passes under
    // MM-6, the closing standing as before
    // while its sections move. Passes under
    // MM-8, the longest stands classing the
    // league series as their last stands do.
    let championship = load_example("league-championship.json");
    let report = lastclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("lastclash, 10 series, 6 closing longer, 1 stand longer, 3 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![10, 6, 1, 3, 0]
    );
}

#[test]
fn the_championship_example_closes_at_one_closing_longer_and_one_matched_with_no_section() {
    // LC-4. The championship example's closing
    // line and its sections, asserting one
    // closing longer and one matched over its
    // two series, with no section standing for
    // either series, neither standing stand
    // longer. Fails under MM-1, the first
    // strike of two at its first series
    // standing in the closing run's place and
    // classing it closing longer. Fails under
    // MM-3, its first reign of four standing
    // there. Fails under MM-4, its first spell
    // of none standing in the last stand's
    // place and classing it closing longer.
    // Fails under MM-5, the exchange classing
    // its second series stand longer and
    // drawing its section. Fails under MM-6,
    // the sections standing for the closing
    // longer series and its second series
    // drawing one there. Fails under MM-7, its
    // first series' longest run of two
    // standing in the closing run's place.
    // Passes under MM-2, the first stands
    // standing at the last stands at both
    // series. Passes under MM-8, the longest
    // stands standing at the last stands at
    // both series.
    let championship = load_example("championship.json");
    let report = lastclash_report(&championship);
    assert_eq!(
        report,
        vec![
            "lastclash".to_string(),
            "lastclash, 2 series, 1 closing longer, 0 stand longer, 1 matched, 0 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn the_constructed_depths_championship_closes_at_two_closing_longer() {
    // LC-5. The constructed depths
    // championship's closing line, asserting
    // two closing longer over its two series.
    // Fails under MM-1, its first series'
    // first strike of one standing in the
    // closing run's place and classing it
    // matched. Fails under MM-3, its first
    // reigns standing at one over both series
    // and classing both matched. Fails under
    // MM-4, its first series' first spell of
    // five standing in the last stand's place
    // and classing it stand longer. Fails
    // under MM-5, the exchange classing both
    // series stand longer. Passes under MM-2,
    // its first stands standing at two and
    // one and both series standing closing
    // longer there. Passes under MM-6, the
    // closing standing as before. Passes under
    // MM-7, its longest runs standing at three
    // and two as their closing runs do.
    // Passes under MM-8, its longest stands
    // standing at two and one and both series
    // standing closing longer there.
    let championship = load_example("constructed-depths.json");
    let report = lastclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("lastclash, 2 series, 2 closing longer, 0 stand longer, 0 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 2, 0, 0, 0]
    );
}

#[test]
fn the_constructed_lastclash_championship_closes_at_one_closing_longer_and_one_matched() {
    // LC-6. The constructed lastclash
    // championship's closing line, asserting
    // one closing longer and one matched over
    // its two series, the pair standing built
    // for this reading. Fails under MM-1,
    // MM-2, MM-3, MM-5, MM-7, and MM-8, the
    // first strikes, the first stands, the
    // first reigns, the exchange, the longest
    // runs, and the longest stands classing
    // the two drills apart from their
    // lastclash classes there. Passes under
    // MM-4, the first spells standing at one
    // over both drills as their last stands
    // do. Passes under MM-6, the closing
    // standing as before while its sections
    // move.
    let championship = load_example("constructed-lastclash.json");
    let report = lastclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("lastclash, 2 series, 1 closing longer, 0 stand longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 1, 0, 1, 0]
    );
}

#[test]
fn the_first_drill_stands_matched_at_a_closing_run_of_one_and_a_last_stand_of_one() {
    // LC-7. The first drill's entry assertion.
    // The drill stands matched at a closing
    // run of one and a last stand of one, its
    // first stand standing at two and its
    // longest run and longest stand at two.
    // Fails under MM-2, its first stand of two
    // standing as the second figure and
    // classing it stand longer. Fails under
    // MM-7, its longest run of two standing as
    // the first figure and classing it closing
    // longer. Fails under MM-8, its longest
    // stand of two standing as the second
    // figure and classing it stand longer.
    // Passes under MM-1, its first strike
    // standing at one as its closing run does.
    // Passes under MM-3, its first reign
    // standing at one as its closing run does.
    // Passes under MM-4, its first spell
    // standing at one as its last stand does.
    // Passes under MM-5, matched standing
    // unchanged under the exchange. Passes
    // under MM-6, the entry standing outside
    // the report's sections.
    let championship = load_example("constructed-lastclash.json");
    let series = &championship.series[0];
    assert_eq!(
        lastclash_class(series),
        Some((LastclashClass::Matched, 1, 1))
    );
    assert_eq!(closing_run_of(series), 1);
    assert_eq!(last_stand_of(series), 1);
}

#[test]
fn the_second_drill_stands_closing_longer_at_a_closing_run_of_two_and_a_last_stand_of_one() {
    // LC-8. The second drill's entry
    // assertion, the series standing closing
    // longer at a closing run of two and a
    // last stand of one, its first reign at
    // one, its first spell at one, and its
    // longest stand at two. Fails under MM-1,
    // its first strike of one standing as the
    // first figure and classing it matched.
    // Fails under MM-3, its first reign of one
    // standing as the first figure and
    // classing it matched. Fails under MM-5,
    // the exchange classing it stand longer.
    // Fails under MM-8, its longest stand of
    // two standing as the second figure and
    // classing it matched. Passes under MM-2,
    // its first stand standing at one as its
    // last stand does. Passes under MM-4, its
    // first spell standing at one as its last
    // stand does. Passes under MM-6, the entry
    // standing outside the report's sections.
    // Passes under MM-7, its longest run
    // standing at two as its closing run does.
    let championship = load_example("constructed-lastclash.json");
    let series = &championship.series[1];
    assert_eq!(
        lastclash_class(series),
        Some((LastclashClass::ClosingLonger, 2, 1))
    );
    assert_eq!(closing_run_of(series), 2);
    assert_eq!(last_stand_of(series), 1);
    assert_eq!(first_reign_of(series), 1);
    assert_eq!(first_spell_of(series), 1);
}

#[test]
fn the_championship_examples_first_series_stands_matched_at_one_and_one() {
    // LC-9. The championship example's first
    // series seat, the series standing matched
    // at a closing run of one and a last stand
    // of one, its first strike at two, its
    // first reign at four, its first spell
    // at none, and its longest run at two.
    // Fails under MM-1, its first strike of
    // two standing as the first figure and
    // classing it closing longer. Fails under
    // MM-3, its first reign of four standing
    // as the first figure and its figures
    // standing apart there. Fails under MM-4,
    // its first spell of none standing as the
    // second figure and its figures standing
    // apart there. Fails under MM-7, its
    // longest run of two standing as the first
    // figure and classing it closing longer.
    // Passes under MM-2, its first stand
    // standing at one as its last stand does.
    // Passes under MM-5, matched standing
    // unchanged under the exchange. Passes
    // under MM-6, the entry standing outside
    // the report's sections. Passes under
    // MM-8, its longest stand standing at one
    // as its last stand does.
    let championship = load_example("championship.json");
    let series = &championship.series[0];
    assert_eq!(
        lastclash_class(series),
        Some((LastclashClass::Matched, 1, 1))
    );
    assert_eq!(closing_run_of(series), 1);
    assert_eq!(last_stand_of(series), 1);
    assert_eq!(first_reign_of(series), 4);
    assert_eq!(first_spell_of(series), 0);
}

#[test]
fn no_series_standing_in_a_run_stands_stand_longer_or_matched() {
    // LC-10. The stopping rule census of
    // DH-87 over the enrolled seventy nine
    // series, the series standing in a run
    // under DH-36, the winner's race wins
    // standing in a single run over the
    // decided record, standing at thirteen
    // series, and no series among them
    // standing stand longer or matched under
    // DH-86, every one standing closing
    // longer. Fails under MM-3, the first
    // reigns classing five of them stand
    // longer and two of them matched there.
    // Fails under MM-4, the first spells
    // classing two of them stand longer and
    // three of them matched there. Fails under
    // MM-5, the exchange classing all thirteen
    // stand longer there. Passes under MM-1,
    // MM-2, MM-7, and MM-8, the first strikes,
    // the first stands, the longest runs, and
    // the longest stands classing all thirteen
    // closing longer there. Passes under
    // MM-6, the census reading the classes
    // alone, where the sections stand outside
    // the count.
    let mut in_a_run = 0;
    let mut stand_longer = 0;
    let mut matched = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((class, _, _)) = lastclash_class(series) else {
                continue;
            };
            let winner = winner_of(series).expect("a decided series");
            let runs = runs_of(&winner_flags(&decided_record(series), winner));
            if runs.len() == 1 {
                in_a_run += 1;
                if class == LastclashClass::StandLonger {
                    stand_longer += 1;
                }
                if class == LastclashClass::Matched {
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
fn the_closing_run_stands_at_the_first_reign_at_sixteen_series() {
    // LC-11. The shadow census of DH-86 over
    // the enrolled seventy nine series, the
    // closing run standing at the first reign
    // at exactly sixteen series, the closing
    // run and the first reign of the winner
    // standing together at those series and
    // apart at the rest. Fails under MM-1, the
    // first strikes standing at the first
    // reigns at their own seats. Fails under
    // MM-3, the figure standing at the first
    // reign itself and the count rising to
    // the whole enrolment. Fails under MM-7,
    // the longest runs standing at the first
    // reigns at their own seats. Passes under
    // MM-2, MM-4, MM-5, MM-6, and MM-8, the
    // census reading the first figure alone at
    // the entry, where the second figures, the
    // classes, and the sections stand outside
    // the count.
    let mut whole = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (_, closing_run, _) = match lastclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if closing_run == first_reign_of(series) {
                whole += 1;
            }
        }
    }
    assert_eq!(whole, 16);
}

#[test]
fn a_series_at_a_wins_target_of_one_stands_closing_longer() {
    // LC-12. The wins target one fixture, a
    // series of one decided race at a target
    // of one, its winner winning the one race
    // the record holds before the decision,
    // standing closing longer at a closing run
    // of one and a last stand of none, its
    // only decided race being the deciding
    // race. Fails under MM-5 alone, the
    // exchange classing the series stand
    // longer. Passes under MM-1 and MM-3, the
    // first strike and the first reign standing
    // at one as the closing run does. Passes
    // under MM-2 and MM-4, the first stand and
    // the first spell standing at none as the
    // last stand does. Passes under MM-6, no
    // section standing for a series in no
    // stand longer class under either form.
    // Passes under MM-7, the longest run
    // standing at one as the closing run
    // does. Passes under MM-8, the longest
    // stand standing at none, the loser
    // holding no race of the record.
    let dir = temp_dir("lastclash-lc12");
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
        lastclash_class(&championship.series[0]),
        Some((LastclashClass::ClosingLonger, 1, 0))
    );
}

#[test]
fn a_series_holding_no_winner_takes_no_class_and_no_section() {
    // LC-13. The roster's characterization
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
    // DH-86 and DH-87 stands pinned in words.
    let dir = temp_dir("lastclash-lc13");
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
    assert_eq!(lastclash_class(&championship.series[0]), None);
    assert_eq!(
        lastclash_report(&championship),
        vec![
            "lastclash".to_string(),
            "lastclash, 1 series, 0 closing longer, 0 stand longer, 0 matched, 1 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn a_championship_holding_no_series_stands_refused_at_the_load() {
    // LC-14. The empty report form pin. A
    // championship holding no series at all
    // stands refused at the load, the empty
    // series list drawing the one defect
    // field series holds no series files, so
    // no championship stands for a report to
    // stand over. The pin falls under no
    // mutation of the eight, no series
    // standing in the championship for any
    // mutation to read, and it stands in the
    // roster so the load boundary of DH-87
    // stands pinned in words.
    let dir = temp_dir("lastclash-lc14");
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
    // LC-15. The depths sections pin. The
    // section form over the constructed
    // depths championship, neither of its two
    // series standing stand longer, both
    // standing closing longer, so no section
    // stands for either series and the report
    // stands at its header and its closing
    // alone. Fails under MM-4, its first
    // series' first spell of five standing as
    // the second figure and classing it stand
    // longer, its section standing there.
    // Fails under MM-5, the exchange classing
    // both series stand longer and drawing
    // their sections. Fails under MM-6, the
    // sections standing for the closing longer
    // series and both series drawing sections
    // there. Passes under MM-1, its first
    // strikes standing at one over both series
    // and classing both matched, no section
    // standing for a matched series. Passes
    // under MM-2, its first stands standing at
    // two and one and both series standing
    // closing longer there. Passes under MM-3,
    // its first reigns standing at one over
    // both series and classing both matched.
    // Passes under MM-7, its longest runs
    // standing at three and two as their
    // closing runs do. Passes under MM-8, its
    // longest stands standing at two and one
    // and both series standing closing longer
    // there.
    let championship = load_example("constructed-depths.json");
    let report = lastclash_report(&championship);
    assert_eq!(report.len(), 2);
    assert!(report.iter().all(|line| !line.starts_with("series ")));
}

#[test]
fn the_closing_longer_stand_at_forty_seven_series() {
    // LC-16. The closing longer census of
    // DH-86 over the enrolled seventy nine
    // series, the series whose closing run
    // stands above their last stand standing
    // at exactly forty seven. Fails under
    // MM-1, MM-2, MM-3, MM-4, MM-5, MM-7, and
    // MM-8, the first strikes, the first
    // stands, the first reigns, the first
    // spells, the exchange, the longest runs,
    // and the longest stands classing the
    // enrolment's series apart from their
    // lastclash classes there. Passes under
    // MM-6, the census reading the classes
    // alone, where the sections stand outside
    // the count.
    let mut closing_longer = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match lastclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == LastclashClass::ClosingLonger {
                closing_longer += 1;
            }
        }
    }
    assert_eq!(closing_longer, 47);
}

#[test]
fn the_enrolled_championships_close_at_forty_seven_closing_longer_six_stand_longer_and_twenty_six_matched(
) {
    // LC-17. The aggregate closing over the
    // enrolled seventy nine series of the
    // thirty five championships, asserting
    // forty seven closing longer, six stand
    // longer, twenty six matched, and none
    // holding no winner, summed over the
    // closing line of each championship's
    // report. Fails under MM-1, MM-2, MM-3,
    // MM-4, MM-5, MM-7, and MM-8, the fields
    // of the enrolment moving under each.
    // Passes under MM-6, the closings standing
    // as before while their sections move.
    let mut totals = vec![0u64; 5];
    for championship in enrolled() {
        let report = lastclash_report(&championship);
        let counts = closing_counts(report.last().expect("a closing"));
        for (index, count) in counts.iter().enumerate() {
            totals[index] += count;
        }
    }
    assert_eq!(totals, vec![79, 47, 6, 26, 0]);
}

#[test]
fn the_surveys_second_series_section_spans_its_decided_races() {
    // LC-18. The span pin on the survey
    // championship's second series, one of the
    // two stand longer series of that
    // championship. Its section's race lines
    // stand numbered by the counting walk's
    // place among the decided races at the
    // record places one through six whole, no
    // place skipped inside the span, and its
    // figure line stands at a closing run of
    // one and a last stand of two. Fails under
    // MM-1, its first strike of three standing
    // as the first figure and the series
    // classing closing longer there, its
    // section falling away. Fails under MM-3,
    // its first reign of six standing as the
    // first figure there. Fails under MM-4,
    // its first spell of none standing as the
    // second figure and its figure line
    // standing apart there. Fails under MM-5,
    // the series classing closing longer under
    // the exchange and its section falling
    // away. Fails under MM-6, the sections
    // standing for the closing longer series
    // and this series losing its section.
    // Fails under MM-7, its longest run of
    // three standing as the first figure and
    // its figure line standing apart there.
    // Passes under MM-2, its first stand
    // standing at two as its last stand does
    // and the section standing as before.
    // Passes under MM-8, its longest stand
    // standing at two as its last stand does.
    let championship = load_example("survey-championship.json");
    let report = lastclash_report(&championship);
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
    assert!(report.contains(&"closing run 1, last stand 2 over the decided record".to_string()));
}

#[test]
fn the_matched_stand_at_twenty_six_series() {
    // LC-19. The matched census of DH-86 over
    // the enrolled seventy nine series, the
    // series whose closing run and last stand
    // stand equal standing at exactly twenty
    // six. Fails under MM-1, MM-2, MM-3, MM-4,
    // MM-7, and MM-8, the closing runs, the
    // last stands, the first reigns, the first
    // spells, the longest runs, and the longest
    // stands standing at the two figures at
    // other series there. Passes under MM-5,
    // matched standing unchanged under the
    // exchange. Passes under MM-6, the census
    // reading the classes alone, where the
    // sections stand outside the count.
    let mut matched = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match lastclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == LastclashClass::Matched {
                matched += 1;
            }
        }
    }
    assert_eq!(matched, 26);
}

#[test]
fn the_stand_longer_stand_at_six_series() {
    // LC-20. The stand longer census of DH-86
    // over the enrolled seventy nine series,
    // the series whose last stand stands
    // above their closing run standing at
    // exactly six. Fails under MM-1, MM-3,
    // MM-4, MM-5, MM-7, and MM-8, the first
    // strikes, the first reigns, the first
    // spells, the exchange, the longest runs,
    // and the longest stands classing the
    // enrolment's series apart there. Passes
    // under MM-2, the first stands classing
    // the same six series stand longer there.
    // Passes under MM-6, the census reading
    // the classes alone, where the sections
    // stand outside the count.
    let mut stand_longer = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match lastclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == LastclashClass::StandLonger {
                stand_longer += 1;
            }
        }
    }
    assert_eq!(stand_longer, 6);
}
