//! Pins for DH-98 and DH-99 in the Round 50
//! section of CONTRACT.md. The discrimination
//! record of this file stands pin by pin, and
//! no blanket claim stands over it. The
//! runbalance reading, its library function,
//! and its command do not stand on the pre
//! round tree, so every pin in this file that
//! names the runbalance reading is absent
//! there at compile time. That absence is
//! recorded once here and is not a
//! discrimination claim. The discrimination
//! each pin carries is against the stated
//! mutation of DH-98 beside it. Eight
//! mutations are named for the whole file.
//! SS-1, the closing run standing as the
//! first figure in the longest run's place.
//! SS-2, the first strike of DH-64 standing
//! as the second figure in the longest
//! stand's place. SS-3, the last reign of
//! DH-68 standing as the first figure. SS-4,
//! the first spell of DH-80 standing as the
//! second figure. SS-5, the classes
//! exchanged, a series whose longest run
//! stands above its longest stand standing
//! cluster longer and a series whose longest
//! stand stands above its longest run
//! standing streak longer, matched standing
//! unchanged. SS-6, the report carrying its
//! sections for the streak longer series
//! instead of the cluster longer. SS-7, the
//! longest reign standing as the first
//! figure. SS-8, the longest spell standing
//! as the second figure.

mod shared;

use std::path::{Path, PathBuf};

use deadheat::championship::{load_championship_file, Championship};
use deadheat::json::JsonValue;
use deadheat::races::decide_winner;
use deadheat::runbalance::{runbalance_class, runbalance_report, RunbalanceClass};
use deadheat::series::Series;
use num_bigint::BigInt;
use shared::*;

const ALPHA: &str = "alpha-1";
const BETA: &str = "beta-1";

const ENROLLED: [&str; 40] = [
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

fn loser_flags(decided: &[usize], winner: usize) -> Vec<bool> {
    decided.iter().map(|side| *side != winner).collect()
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
fn the_constructed_pair_classes_its_drills_at_their_longest_figures() {
    // RB-1. The pair classification pin over
    // the constructed runbalance championship.
    // Drill A seats birch as champion at a wins
    // target of five, winning five races to
    // four over the sequence WWLLLWWLW from the
    // winner's seat, its longest run at two and
    // its longest stand at three, cluster
    // longer. Drill B seats ash as champion at
    // the same target and split over WWLLWLLWW,
    // its longest run at two and its longest
    // stand at two, matched. The pair shares
    // its tally family whole and parts at the
    // longest stand alone within that family.
    // Fails under SS-1, the closing runs
    // standing at one and two in the longest
    // runs' place and drill A's first figure
    // moving to one there. Fails under SS-2,
    // the first strikes standing at two over
    // both drills in the longest stands' place
    // and drill A classing matched there.
    // Fails under SS-3, the last reigns
    // standing at one over both drills and
    // drill A standing at one and three and
    // drill B classing cluster longer there.
    // Fails under SS-4, the first spells
    // standing at one over both drills and both
    // classing streak longer there. Fails
    // under SS-5, the exchange classing drill A
    // streak longer. Fails under SS-7, the
    // longest reigns standing at three over
    // both drills and drill A classing matched
    // and drill B streak longer there. Fails
    // under SS-8, the longest spells standing
    // at one over both drills and both classing
    // streak longer there. Passes under SS-6,
    // the entries standing outside the report's
    // sections.
    let championship = load_example("constructed-runbalance.json");
    let first = &championship.series[0];
    let second = &championship.series[1];
    assert_eq!(
        runbalance_class(first),
        Some((RunbalanceClass::ClusterLonger, 2, 3))
    );
    assert_eq!(
        runbalance_class(second),
        Some((RunbalanceClass::Matched, 2, 2))
    );
}

#[test]
fn the_survey_championship_closes_at_four_streak_longer_one_cluster_longer_and_one_matched() {
    // RB-2. The survey championship's closing
    // line, asserting four streak longer, one
    // cluster longer, and one matched over its
    // six series. Fails under SS-1, the closing
    // standing at two streak longer, two
    // cluster longer, and two matched there.
    // Fails under SS-2, the closing standing at
    // three, none, and three there. Fails under
    // SS-3, the closing standing at four, two,
    // and none there. Fails under SS-4, the
    // closing standing at six, none, and none
    // there. Fails under SS-5, the exchange
    // standing the closing at one streak
    // longer, four cluster longer, and one
    // matched. Fails under SS-8, the closing
    // standing at six, none, and none there.
    // Passes under SS-6, the closing standing
    // as before while its sections move.
    // Passes under SS-7, the longest reigns
    // classing the survey series as their
    // longest runs do and the closing standing
    // as before.
    let championship = load_example("survey-championship.json");
    let report = runbalance_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("runbalance, 6 series, 4 streak longer, 1 cluster longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![6, 4, 1, 1, 0]
    );
}

#[test]
fn the_league_championship_closes_at_eight_streak_longer_and_two_matched() {
    // RB-3. The league championship's closing
    // line, asserting eight streak longer and
    // two matched over its ten series. Fails
    // under SS-1, the closing standing at six
    // streak longer, one cluster longer, and
    // three matched there. Fails under SS-2,
    // the closing standing at three, none, and
    // seven there. Fails under SS-3, the
    // closing standing at four, one, and five
    // there. Fails under SS-4, the closing
    // standing at nine, none, and one there.
    // Fails under SS-5, the exchange standing
    // the closing at no streak longer, eight
    // cluster longer, and two matched. Fails
    // under SS-7, the closing standing at five,
    // none, and five there. Fails under SS-8,
    // the closing standing at nine, none, and
    // one there. Passes under SS-6, the closing
    // standing as before while its sections
    // move.
    let championship = load_example("league-championship.json");
    let report = runbalance_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("runbalance, 10 series, 8 streak longer, 0 cluster longer, 2 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![10, 8, 0, 2, 0]
    );
}

#[test]
fn the_championship_example_closes_at_two_streak_longer_with_no_section() {
    // RB-4. The championship example's closing
    // line and its sections, asserting two
    // streak longer over its two series, with
    // no section standing for either series,
    // neither standing cluster longer. Fails
    // under SS-1, its first series' closing
    // run of one standing as the first figure
    // and classing it matched. Fails under
    // SS-2, the first strikes classing both
    // series matched there. Fails under SS-5,
    // the exchange classing both series cluster
    // longer and drawing their sections there.
    // Fails under SS-6, the sections standing
    // for the streak longer series and both
    // drawing there. Passes under SS-3, the
    // last reigns standing at four and three
    // and classing both series streak longer
    // as their longest runs do. Passes under
    // SS-4, the first spells standing at none
    // over both series and both standing
    // streak longer. Passes under SS-7, the
    // longest reigns standing at four and
    // three as the last reigns do. Passes
    // under SS-8, the longest spells standing
    // at none over both series.
    let championship = load_example("championship.json");
    let report = runbalance_report(&championship);
    assert_eq!(
        report,
        vec![
            "runbalance".to_string(),
            "runbalance, 2 series, 2 streak longer, 0 cluster longer, 0 matched, 0 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn the_constructed_depths_championship_closes_at_two_streak_longer() {
    // RB-5. The constructed depths
    // championship's closing line, asserting
    // two streak longer over its two series.
    // Fails under SS-3, its last reigns
    // standing at one over both series and the
    // closing standing at no streak longer, one
    // cluster longer, and one matched there.
    // Fails under SS-4, its first series' first
    // spell of five standing in the longest
    // stand's place and the closing standing at
    // one streak longer and one cluster longer
    // there. Fails under SS-5, the exchange
    // standing the closing at no streak
    // longer and two cluster longer. Fails
    // under SS-7, its longest reigns standing
    // at one over both series and the closing
    // standing as under SS-3 there. Fails under
    // SS-8, its longest spells standing at five
    // and one and the closing standing as
    // under SS-4 there. Passes under SS-1, its
    // closing runs standing at three and two
    // as their longest runs do. Passes under
    // SS-2, its first strikes standing at one
    // over both series and both standing
    // streak longer. Passes under SS-6, the
    // closing standing as before while its
    // sections move.
    let championship = load_example("constructed-depths.json");
    let report = runbalance_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("runbalance, 2 series, 2 streak longer, 0 cluster longer, 0 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 2, 0, 0, 0]
    );
}

#[test]
fn the_constructed_runbalance_championship_closes_at_one_cluster_longer_and_one_matched() {
    // RB-6. The constructed runbalance
    // championship's closing line, asserting
    // one cluster longer and one matched over
    // its two series, the pair standing built
    // for this reading. Fails under SS-2, the
    // first strikes standing at two over both
    // drills and the closing standing at no
    // streak longer, no cluster longer, and
    // two matched there. Fails under SS-3, the
    // last reigns standing at one over both
    // drills and the closing standing at two
    // cluster longer there. Fails under SS-4,
    // the first spells standing at one over
    // both drills and the closing standing at
    // two streak longer there. Fails under
    // SS-5, the exchange standing the closing
    // at one streak longer, no cluster longer,
    // and one matched. Fails under SS-7, the
    // longest reigns standing at three over
    // both drills and the closing standing as
    // under SS-5 there. Fails under SS-8, the
    // longest spells standing at one over both
    // drills and the closing standing at two
    // streak longer there. Passes under SS-1,
    // the closing runs standing at one and two
    // and drill A standing cluster longer at
    // one and three and drill B matched at two
    // and two, the closing standing as before.
    // Passes under SS-6, the closing standing
    // as before while its sections move.
    let championship = load_example("constructed-runbalance.json");
    let report = runbalance_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("runbalance, 2 series, 0 streak longer, 1 cluster longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 0, 1, 1, 0]
    );
}

#[test]
fn the_first_drill_stands_cluster_longer_at_a_longest_run_of_two_and_a_longest_stand_of_three() {
    // RB-7. The first drill's entry assertion.
    // The drill stands cluster longer at a
    // longest run of two and a longest stand of
    // three, its closing run standing at one,
    // its first strike at two, its last reign
    // at one, its first spell at one, its
    // longest reign at three, and its longest
    // spell at one. Fails under SS-1, its
    // closing run of one standing as the first
    // figure and the entry standing at one and
    // three there. Fails under SS-2, its first
    // strike of two standing as the second
    // figure and classing it matched. Fails
    // under SS-3, its last reign of one
    // standing as the first figure. Fails under
    // SS-4, its first spell of one standing as
    // the second figure and classing it streak
    // longer. Fails under SS-5, the exchange
    // classing it streak longer. Fails under
    // SS-7, its longest reign of three standing
    // as the first figure and classing it
    // matched. Fails under SS-8, its longest
    // spell of one standing as the second
    // figure and classing it streak longer.
    // Passes under SS-6, the entry standing
    // outside the report's sections.
    let championship = load_example("constructed-runbalance.json");
    let series = &championship.series[0];
    assert_eq!(
        runbalance_class(series),
        Some((RunbalanceClass::ClusterLonger, 2, 3))
    );
    assert_eq!(longest_winner_run_of(series), 2);
    assert_eq!(longest_loser_run_of(series), 3);
}

#[test]
fn the_second_drill_stands_matched_at_a_longest_run_of_two_and_a_longest_stand_of_two() {
    // RB-8. The second drill's entry
    // assertion, the series standing matched
    // at a longest run of two and a longest
    // stand of two, its closing run at two, its
    // first strike at two, its last reign at
    // one, its first spell at one, its longest
    // reign at three, and its longest spell at
    // one. Fails under SS-3, its last reign of
    // one standing as the first figure and
    // classing it cluster longer. Fails under
    // SS-4, its first spell of one standing as
    // the second figure and classing it streak
    // longer. Fails under SS-7, its longest
    // reign of three standing as the first
    // figure and classing it streak longer.
    // Fails under SS-8, its longest spell of
    // one standing as the second figure and
    // classing it streak longer. Passes under
    // SS-1, its closing run standing at two as
    // its longest run does. Passes under SS-2,
    // its first strike standing at two as its
    // longest stand does. Passes under SS-5,
    // matched standing unchanged under the
    // exchange. Passes under SS-6, the entry
    // standing outside the report's sections.
    let championship = load_example("constructed-runbalance.json");
    let series = &championship.series[1];
    assert_eq!(
        runbalance_class(series),
        Some((RunbalanceClass::Matched, 2, 2))
    );
    assert_eq!(longest_winner_run_of(series), 2);
    assert_eq!(longest_loser_run_of(series), 2);
}

#[test]
fn the_championship_examples_first_series_stands_streak_longer_at_two_and_one() {
    // RB-9. The championship example's first
    // series seat, the series standing streak
    // longer at a longest run of two and a
    // longest stand of one, its first strike at
    // two, its closing run at one, its first
    // reign at four, its last reign at four,
    // its first spell at none, its longest
    // reign at four, and its longest spell at
    // none. Fails under SS-1, its closing run
    // of one standing as the first figure and
    // classing it matched. Fails under SS-2,
    // its first strike of two standing as the
    // second figure and classing it matched.
    // Fails under SS-3, its last reign of four
    // standing as the first figure and the
    // entry standing at four and one there.
    // Fails under SS-4, its first spell of
    // none standing as the second figure and
    // the entry standing at two and none there.
    // Fails under SS-5, the exchange classing
    // it cluster longer. Fails under SS-7, its
    // longest reign of four standing as the
    // first figure as under SS-3. Fails under
    // SS-8, its longest spell of none standing
    // as the second figure as under SS-4.
    // Passes under SS-6, the entry standing
    // outside the report's sections.
    let championship = load_example("championship.json");
    let series = &championship.series[0];
    assert_eq!(
        runbalance_class(series),
        Some((RunbalanceClass::StreakLonger, 2, 1))
    );
    assert_eq!(closing_run_of(series), 1);
    assert_eq!(longest_winner_run_of(series), 2);
    assert_eq!(first_strike_of(series), 2);
    assert_eq!(longest_loser_run_of(series), 1);
    assert_eq!(first_reign_of(series), 4);
    assert_eq!(last_reign_of(series), 4);
    assert_eq!(first_spell_of(series), 0);
    assert_eq!(longest_reign_of(series), 4);
    assert_eq!(longest_spell_of(series), 0);
}

#[test]
fn every_series_standing_in_a_single_run_stands_streak_longer() {
    // RB-10. The stopping rule census of
    // DH-99 over the enrolled eighty nine
    // series, the series standing in a run
    // under DH-36 with the winner's race wins
    // standing in a single run over the
    // decided record, the closing run at two
    // or more, standing at thirteen series,
    // and every series among them standing
    // streak longer under DH-98. Fails under
    // SS-2, the first strikes classing all
    // thirteen matched there. Fails under
    // SS-3, the last reigns classing six of
    // them streak longer, five cluster longer,
    // and two matched there. Fails under SS-4,
    // the first spells classing eight streak
    // longer, two cluster longer, and three
    // matched there. Fails under SS-5, the
    // exchange classing all thirteen cluster
    // longer there. Fails under SS-7, the
    // longest reigns classing them as the last
    // reigns do there. Fails under SS-8, the
    // longest spells classing them as the
    // first spells do there. Passes under
    // SS-1, the closing runs standing at the
    // longest runs over the subset, the single
    // run standing as both. Passes under SS-6,
    // the census reading the classes alone,
    // where the sections stand outside the
    // count.
    let mut in_a_run = 0;
    let mut not_streak = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((class, _, _)) = runbalance_class(series) else {
                continue;
            };
            let winner = winner_of(series).expect("a decided series");
            let runs = runs_of(&winner_flags(&decided_record(series), winner));
            if runs.len() == 1 && runs[0] >= 2 {
                in_a_run += 1;
                if class != RunbalanceClass::StreakLonger {
                    not_streak += 1;
                }
            }
        }
    }
    assert_eq!(in_a_run, 13);
    assert_eq!(not_streak, 0);
}

#[test]
fn the_longest_run_stands_at_the_longest_reign_at_sixteen_series() {
    // RB-11. The shadow census of DH-99 over
    // the enrolled eighty nine series, the
    // longest run standing at the longest
    // reign of DH-68 at sixteen series. Fails
    // under SS-1, the closing runs standing at
    // the longest reigns at twenty three
    // series there. Fails under SS-3, the
    // figure standing at the last reign and
    // the count standing at eighty series
    // there. Fails under SS-7, the figure
    // standing at the longest reign itself and
    // the count rising to the whole enrolment
    // of eighty nine series. Passes under
    // SS-2, the longest stands standing outside
    // the count. Passes under SS-4, the second
    // figures standing outside the count.
    // Passes under SS-5, the classes standing
    // outside the count. Passes under SS-6,
    // the report standing outside the count.
    // Passes under SS-8, the second figures
    // standing outside the count.
    let mut shadowed = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((_, longest_run, _)) = runbalance_class(series) else {
                continue;
            };
            total += 1;
            if longest_run == longest_reign_of(series) {
                shadowed += 1;
            }
        }
    }
    assert_eq!(total, 89);
    assert_eq!(shadowed, 16);
}

#[test]
fn a_series_at_a_wins_target_of_one_stands_streak_longer() {
    // RB-12. The wins target one boundary of
    // DH-99. A series at a wins target of one
    // stands streak longer at a longest run of
    // one and a longest stand of none, the
    // loser holding no decided race, a parting
    // from DH-96's matched at none and none at
    // this seat. Fails under SS-2, its first
    // strike of one standing as the second
    // figure and classing it matched. Fails
    // under SS-5, the exchange classing it
    // cluster longer. Passes under SS-1, its
    // closing run of one standing as the first
    // figure and the entry standing at one and
    // none there. Passes under SS-3, its last
    // reign of one standing as the first
    // figure there. Passes under SS-4, its
    // first spell standing at none as its
    // longest stand does, the loser holding no
    // race and the winner standing behind at
    // no place. Passes under SS-6, the entry
    // standing outside the report's sections.
    // Passes under SS-7,
    // its longest reign of one standing as the
    // first figure there. Passes under SS-8,
    // its longest spell standing at none as
    // its longest stand does.
    let dir = temp_dir("runbalance_target_one");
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
        runbalance_class(&championship.series[0]),
        Some((RunbalanceClass::StreakLonger, 1, 0))
    );
}

#[test]
fn a_series_holding_no_winner_takes_no_class_and_no_section() {
    // RB-13. The no winner characterization
    // of DH-99. A series holding no winner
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
    let dir = temp_dir("runbalance_no_winner");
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
    assert_eq!(runbalance_class(&championship.series[0]), None);
    assert_eq!(
        runbalance_report(&championship),
        vec![
            "runbalance".to_string(),
            "runbalance, 1 series, 0 streak longer, 0 cluster longer, 0 matched, 1 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn a_championship_holding_no_series_stands_refused_at_the_load() {
    // RB-14. The load boundary. A championship
    // holding no series stands refused at the
    // load with the one defect named at
    // DH-99. Fails under no variant of the
    // eight. The refusal stands at the load,
    // ahead of the reading, so no mutation of
    // the reading reaches it.
    let dir = temp_dir("runbalance_empty");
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
    // RB-15. The depths report sections pin,
    // the report standing at its header and
    // its closing alone, neither series
    // standing cluster longer. Fails under
    // SS-3, its first series' last reign of
    // one standing as the first figure and
    // classing it cluster longer, drawing its
    // section. Fails under SS-4, its first
    // series' first spell of five standing in
    // the longest stand's place and classing
    // it cluster longer, drawing its section.
    // Fails under SS-5, the exchange classing
    // both series cluster longer, drawing
    // their sections. Fails under SS-6, the
    // sections standing for the streak longer
    // series and both drawing there. Fails
    // under SS-7, its first series' longest
    // reign of one standing as the first
    // figure and classing it cluster longer
    // there. Fails under SS-8, its first
    // series' longest spell of five standing
    // as the second figure and classing it
    // cluster longer there. Passes under SS-1,
    // its closing runs standing at three and
    // two and classing both series streak
    // longer, neither standing cluster longer
    // for a section to stand for. Passes under
    // SS-2, its first strikes standing at one
    // over both series and both standing
    // streak longer.
    let championship = load_example("constructed-depths.json");
    let report = runbalance_report(&championship);
    assert_eq!(report.len(), 2);
    assert!(!report.iter().any(|line| line.starts_with("series ")));
}

#[test]
fn the_streak_longer_stand_at_fifty_three_series() {
    // RB-16. The streak longer census of
    // DH-99 over the enrolled eighty nine
    // series, the series standing streak
    // longer standing at fifty three series.
    // Fails under SS-1, the closing runs
    // classing thirty nine series streak
    // longer there. Fails under SS-2, the
    // first strikes classing forty four there.
    // Fails under SS-3, the last reigns
    // classing twenty four there. Fails under
    // SS-4, the first spells classing sixty
    // six there. Fails under SS-5, the
    // exchange classing three there. Fails
    // under SS-7, the longest reigns classing
    // thirty there. Fails under SS-8, the
    // longest spells classing sixty there.
    // Passes under SS-6, the classes standing
    // outside the report's sections.
    let mut streak_longer = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            if let Some((class, _, _)) = runbalance_class(series) {
                total += 1;
                if class == RunbalanceClass::StreakLonger {
                    streak_longer += 1;
                }
            }
        }
    }
    assert_eq!(total, 89);
    assert_eq!(streak_longer, 53);
}

#[test]
fn the_enrolled_championships_close_at_fifty_three_streak_longer_three_cluster_longer_and_thirty_three_matched(
) {
    // RB-17. The aggregate closing counts of
    // DH-99 over the enrolled eighty nine
    // series, asserting eighty nine series,
    // fifty three streak longer, three cluster
    // longer, thirty three matched, and no
    // series holding no winner. Fails under
    // SS-1, SS-2, SS-3, SS-4, SS-5, SS-7, and
    // SS-8, the closing runs, the first
    // strikes, the last reigns, the first
    // spells, the exchange, the longest
    // reigns, and the longest spells moving
    // the closing counts there. Passes under
    // SS-6, the closing standing as before
    // while its sections move.
    let mut totals = vec![0u64; 5];
    for championship in enrolled() {
        let report = runbalance_report(&championship);
        let counts = closing_counts(report.last().expect("a closing"));
        for (index, count) in counts.iter().enumerate() {
            totals[index] += count;
        }
    }
    assert_eq!(totals, vec![89, 53, 3, 33, 0]);
}

#[test]
fn the_surveys_third_series_section_spans_its_decided_races() {
    // RB-18. The section span pin over the
    // survey championship's third series, the
    // one cluster longer series over the whole
    // enrolment carrying a survey section,
    // the section standing at the series line
    // and spanning its decided record at
    // places one through nine, its figure
    // line reading longest run two and
    // longest stand three over the decided
    // record. Fails under SS-2, its first
    // strike of one standing as the second
    // figure and classing it streak longer,
    // its section standing down. Fails under
    // SS-3, its last reign of one standing as
    // the first figure and classing it cluster
    // longer, its section standing, the pin
    // falling at its figure line alone. Fails
    // under SS-4, its first spell of one
    // standing as the second figure and
    // classing it streak longer, its section
    // standing down. Fails under SS-5, the
    // exchange classing it streak longer, its
    // section standing down. Fails under SS-6,
    // the sections standing for the streak
    // longer series and this series losing
    // its section. Fails under SS-7, its
    // longest reign of three standing as the
    // first figure and classing it matched,
    // its section standing down. Fails under
    // SS-8, its longest spell of one standing
    // as the second figure and classing it
    // streak longer, its section standing
    // down. Passes under SS-1, its closing run
    // of two standing as the first figure as
    // its longest run does, its class and its
    // section standing as before.
    let championship = load_example("survey-championship.json");
    let report = runbalance_report(&championship);
    let start = report
        .iter()
        .position(|line| line.starts_with("series 3, "))
        .expect("a section");
    assert!(report[start + 2].starts_with("race 1, "));
    assert!(report[start + 10].starts_with("race 9, "));
    assert_eq!(
        report[start + 11],
        "longest run 2, longest stand 3 over the decided record"
    );
}

#[test]
fn the_matched_stand_at_thirty_three_series() {
    // RB-19. The matched census of DH-99 over
    // the enrolled eighty nine series, the
    // series standing matched standing at
    // thirty three series. Fails under SS-1,
    // the closing runs classing thirty four
    // series matched there. Fails under SS-2,
    // the first strikes classing forty five
    // there. Fails under SS-3, the last reigns
    // classing eighteen there. Fails under
    // SS-4, the first spells classing ten
    // there. Fails under SS-7, the longest
    // reigns classing twenty there. Fails
    // under SS-8, the longest spells classing
    // thirteen there. Passes under SS-5, the
    // exchange leaving matched standing.
    // Passes under SS-6, the classes standing
    // outside the report's sections.
    let mut matched = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            if let Some((class, _, _)) = runbalance_class(series) {
                total += 1;
                if class == RunbalanceClass::Matched {
                    matched += 1;
                }
            }
        }
    }
    assert_eq!(total, 89);
    assert_eq!(matched, 33);
}

#[test]
fn the_cluster_longer_stand_at_three_series() {
    // RB-20. The cluster longer census of
    // DH-99 over the enrolled eighty nine
    // series, the series standing cluster
    // longer standing at three series. Fails
    // under SS-1, the closing runs classing
    // sixteen series cluster longer there.
    // Fails under SS-2, the first strikes
    // classing no series cluster longer there.
    // Fails under SS-3, the last reigns
    // classing forty seven there. Fails under
    // SS-4, the first spells classing thirteen
    // there. Fails under SS-5, the exchange
    // classing fifty three there. Fails under
    // SS-7, the longest reigns classing thirty
    // nine there. Fails under SS-8, the longest
    // spells classing sixteen there. Passes
    // under SS-6, the classes standing outside
    // the report's sections.
    let mut cluster_longer = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            if let Some((class, _, _)) = runbalance_class(series) {
                total += 1;
                if class == RunbalanceClass::ClusterLonger {
                    cluster_longer += 1;
                }
            }
        }
    }
    assert_eq!(total, 89);
    assert_eq!(cluster_longer, 3);
}
