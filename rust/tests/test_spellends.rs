//! Pins for DH-102 and DH-103 in the Round 52
//! section of CONTRACT.md. The discrimination
//! record of this file stands pin by pin, and
//! no blanket claim stands over it. The
//! spellends reading, its library function,
//! and its command do not stand on the pre
//! round tree, so every pin in this file that
//! names the spellends reading is absent
//! there at compile time. That absence is
//! recorded once here and is not a
//! discrimination claim. The discrimination
//! each pin carries is against the stated
//! mutation of DH-102 beside it. Eight
//! mutations are named for the whole file.
//! UU-1, the closing run standing as the
//! first figure in the first spell's place.
//! UU-2, the first reign of DH-66 standing
//! as the second figure in the last spell's
//! place. UU-3, the longest spell standing
//! as the first figure. UU-4, the longest
//! reign standing as the second figure.
//! UU-5, the classes exchanged, a series
//! whose first spell stands above its last
//! spell standing last longer and a series
//! whose last spell stands above its first
//! spell standing first longer, matched
//! standing unchanged. UU-6, the report
//! carrying its sections for the first
//! longer series instead of the last
//! longer. UU-7, the first strike of DH-64
//! standing as the first figure. UU-8, the
//! last reign of DH-68 standing as the
//! second figure.

mod shared;

use std::path::{Path, PathBuf};

use deadheat::championship::{load_championship_file, Championship};
use deadheat::json::JsonValue;
use deadheat::races::decide_winner;
use deadheat::series::Series;
use deadheat::spellends::{spellends_class, spellends_report, SpellendsClass};
use num_bigint::BigInt;
use shared::*;

const ALPHA: &str = "alpha-1";
const BETA: &str = "beta-1";

const ENROLLED: [&str; 42] = [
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
    "constructed-spellends.json",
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
fn spellends_pair_classification() {
    // SE-1. The pair classification pin over
    // the constructed spellends championship.
    // Drill A seats birch as champion at a wins
    // target of six, winning six races to five
    // over the sequence LLWWLWLLWWW from the
    // winner's seat, its first spell at three
    // and its last spell at three, matched.
    // Drill B seats ash as champion at the same
    // target and split over LWLLWWLLWWW, its
    // first spell at one and its last spell at
    // three, last longer. The pair shares its
    // tally family whole less the compared
    // figures and parts at the first spell
    // alone within that family. Fails under
    // UU-1, the closing runs standing at three
    // over both drills and drill B classing
    // matched there. Fails under UU-2, the
    // first reigns standing at one over both
    // drills in the last spells' place and
    // drill A classing first longer there.
    // Fails under UU-3, the longest spells
    // standing at three over both drills and
    // drill B classing matched there. Fails
    // under UU-4, the longest reigns standing
    // at one over both drills as under UU-2
    // there. Fails under UU-5, the exchange
    // classing drill B first longer. Fails
    // under UU-7, drill A's first strike of
    // two standing as the first figure and
    // classing it last longer there. Fails
    // under UU-8, the last reigns standing at
    // one over both drills as under UU-2
    // there. Passes under UU-6, the entries
    // standing outside the report's sections.
    let championship = load_example("constructed-spellends.json");
    let first = &championship.series[0];
    let second = &championship.series[1];
    assert_eq!(
        spellends_class(first),
        Some((SpellendsClass::Matched, 3, 3))
    );
    assert_eq!(
        spellends_class(second),
        Some((SpellendsClass::LastLonger, 1, 3))
    );
}

#[test]
fn spellends_survey_closing() {
    // SE-2. The survey championship's closing
    // line, asserting six matched over its six
    // series. Fails under UU-1, the closing
    // standing at five first longer, no last
    // longer, and one matched there. Fails
    // under UU-2, the closing standing at no
    // first longer, four last longer, and two
    // matched there. Fails under UU-4, the
    // closing standing at no first longer,
    // five last longer, and one matched there.
    // Fails under UU-7, the closing standing
    // at four, none, and two there. Fails
    // under UU-8, the closing standing as
    // under UU-2 there. Passes under UU-3, the
    // longest spells standing at the first
    // spells over the survey six. Passes under
    // UU-5, matched standing unchanged under
    // the exchange. Passes under UU-6, the
    // closing standing as before while its
    // sections move.
    let championship = load_example("survey-championship.json");
    let report = spellends_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("spellends, 6 series, 0 first longer, 0 last longer, 6 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![6, 0, 0, 6, 0]
    );
}

#[test]
fn spellends_league_closing() {
    // SE-3. The league championship's closing
    // line, asserting one first longer, no
    // last longer, and nine matched over its
    // ten series. Fails under UU-1, the
    // closing standing at eight first longer,
    // no last longer, and two matched there.
    // Fails under UU-2, the closing standing
    // at one, six, and three there. Fails
    // under UU-4, the closing standing at one,
    // seven, and two there. Fails under UU-5,
    // the exchange standing the closing at no
    // first longer, one last longer, and nine
    // matched. Fails under UU-7, the closing
    // standing at nine, none, and one there.
    // Fails under UU-8, the closing standing
    // as under UU-4 there. Passes under UU-3,
    // the longest spells standing at the first
    // spells over the league ten. Passes under
    // UU-6, the closing standing as before
    // while its sections move.
    let championship = load_example("league-championship.json");
    let report = spellends_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("spellends, 10 series, 1 first longer, 0 last longer, 9 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![10, 1, 0, 9, 0]
    );
}

#[test]
fn spellends_championship_closing_and_sections() {
    // SE-4. The championship example's closing
    // line and its sections, asserting two
    // matched over its two series, with no
    // section standing for either series,
    // neither standing last longer. Fails
    // under UU-1, the closing runs standing as
    // the first figures and both series
    // classing first longer there. Fails under
    // UU-2, the first reigns standing as the
    // second figures and both series classing
    // last longer there, drawing their
    // sections. Fails under UU-4, the longest
    // reigns standing as under UU-2 there.
    // Fails under UU-7, the first strikes
    // standing as under UU-1 there. Fails
    // under UU-8, the last reigns standing as
    // under UU-2 there. Passes under UU-3, the
    // longest spells standing at none over
    // both series as their first spells do.
    // Passes under UU-5, matched standing
    // unchanged under the exchange. Passes
    // under UU-6, no series standing first
    // longer for a section to stand for.
    let championship = load_example("championship.json");
    let report = spellends_report(&championship);
    assert_eq!(
        report,
        vec![
            "spellends".to_string(),
            "spellends, 2 series, 0 first longer, 0 last longer, 2 matched, 0 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn spellends_depths_closing() {
    // SE-5. The constructed depths
    // championship's closing line, asserting
    // two matched over its two series. Fails
    // under UU-1, the closing standing at one
    // first longer, one last longer, and no
    // matched there. Fails under UU-2, the
    // closing standing at one, none, and one
    // there. Fails under UU-4, the closing
    // standing as under UU-2 there. Fails
    // under UU-7, the closing standing at no
    // first longer, one last longer, and one
    // matched there. Fails under UU-8, the
    // closing standing as under UU-2 there.
    // Passes under UU-3, the longest spells
    // standing at the first spells over both
    // series. Passes under UU-5, matched
    // standing unchanged under the exchange.
    // Passes under UU-6, the closing standing
    // as before while its sections move.
    let championship = load_example("constructed-depths.json");
    let report = spellends_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("spellends, 2 series, 0 first longer, 0 last longer, 2 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 0, 0, 2, 0]
    );
}

#[test]
fn spellends_pair_closing() {
    // SE-6. The constructed spellends
    // championship's closing line, asserting
    // one last longer and one matched over its
    // two series, the pair standing built for
    // this reading. Fails under UU-1, the
    // closing runs standing at three over both
    // drills and the closing standing at two
    // matched there. Fails under UU-2, the
    // first reigns standing at one over both
    // drills and the closing standing at one
    // first longer and one matched there.
    // Fails under UU-3, the longest spells
    // standing at three over both drills and
    // the closing standing as under UU-1
    // there. Fails under UU-4, the longest
    // reigns standing at one over both drills
    // as under UU-2 there. Fails under UU-5,
    // the exchange classing drill B first
    // longer and the closing standing as
    // under UU-2 there. Fails under UU-7,
    // drill B's first strike of one standing
    // as its first spell does and drill A's
    // first strike of two standing below its
    // last spell, the closing standing at two
    // last longer there. Fails under UU-8,
    // the last reigns standing at one over
    // both drills as under UU-2 there. Passes
    // under UU-6, the closing standing as
    // before while its sections move.
    let championship = load_example("constructed-spellends.json");
    let report = spellends_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("spellends, 2 series, 0 first longer, 1 last longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 0, 1, 1, 0]
    );
}

#[test]
fn spellends_drill_a_state() {
    // SE-7. The first drill's entry assertion.
    // The drill stands matched at a first
    // spell of three and a last spell of
    // three, its closing run standing at
    // three, its first strike at two, its
    // first reign at one, its longest reign
    // at one, its longest spell at three, and
    // its last reign at one. Fails under UU-2,
    // its first reign of one standing as the
    // second figure and classing it first
    // longer. Fails under UU-4, its longest
    // reign of one standing as under UU-2
    // there. Fails under UU-7, its first
    // strike of two standing as the first
    // figure and classing it last longer.
    // Fails under UU-8, its last reign of one
    // standing as under UU-2 there. Passes
    // under UU-1, its closing run of three
    // standing as its first spell does.
    // Passes under UU-3, its longest spell of
    // three standing as its first spell does.
    // Passes under UU-5, matched standing
    // unchanged under the exchange. Passes
    // under UU-6, the entry standing outside
    // the report's sections.
    let championship = load_example("constructed-spellends.json");
    let series = &championship.series[0];
    assert_eq!(
        spellends_class(series),
        Some((SpellendsClass::Matched, 3, 3))
    );
    assert_eq!(first_spell_of(series), 3);
    assert_eq!(last_spell_of(series), 3);
}

#[test]
fn spellends_drill_b_state() {
    // SE-8. The second drill's entry
    // assertion, the series standing last
    // longer at a first spell of one and a
    // last spell of three, its closing run at
    // three, its first strike at one, its
    // first reign at one, its longest reign
    // at one, its longest spell at three, and
    // its last reign at one. Fails under UU-1,
    // its closing run of three standing as
    // the first figure and classing it
    // matched. Fails under UU-2, its first
    // reign of one standing as the second
    // figure and classing it matched. Fails
    // under UU-3, its longest spell of three
    // standing as the first figure and
    // classing it matched. Fails under UU-4,
    // its longest reign of one standing as
    // under UU-2 there. Fails under UU-5, the
    // exchange classing it first longer.
    // Fails under UU-8, its last reign of one
    // standing as under UU-2 there. Passes
    // under UU-6, the entry standing outside
    // the report's sections. Passes under
    // UU-7, its first strike of one standing
    // as its first spell does.
    let championship = load_example("constructed-spellends.json");
    let series = &championship.series[1];
    assert_eq!(
        spellends_class(series),
        Some((SpellendsClass::LastLonger, 1, 3))
    );
    assert_eq!(first_spell_of(series), 1);
    assert_eq!(last_spell_of(series), 3);
}

#[test]
fn spellends_championship_first_series_state() {
    // SE-9. The championship example's first
    // series seat, the series standing matched
    // at a first spell of none and a last
    // spell of none, its first strike at two,
    // its closing run at one, its first reign
    // at four, its longest reign at four, its
    // longest spell at none, and its last
    // reign at four. Fails under UU-1, its
    // closing run of one standing as the
    // first figure and classing it first
    // longer. Fails under UU-2, its first
    // reign of four standing as the second
    // figure and classing it last longer.
    // Fails under UU-4, its longest reign of
    // four standing as under UU-2 there.
    // Fails under UU-7, its first strike of
    // two standing as the first figure and
    // classing it first longer. Fails under
    // UU-8, its last reign of four standing as
    // under UU-2 there. Passes under UU-3, its
    // longest spell of none standing as its
    // first spell does. Passes under UU-5,
    // matched standing unchanged under the
    // exchange. Passes under UU-6, the entry
    // standing outside the report's sections.
    let championship = load_example("championship.json");
    let series = &championship.series[0];
    assert_eq!(
        spellends_class(series),
        Some((SpellendsClass::Matched, 0, 0))
    );
    assert_eq!(closing_run_of(series), 1);
    assert_eq!(first_spell_of(series), 0);
    assert_eq!(first_strike_of(series), 2);
    assert_eq!(first_reign_of(series), 4);
    assert_eq!(last_spell_of(series), 0);
    assert_eq!(longest_reign_of(series), 4);
    assert_eq!(longest_spell_of(series), 0);
    assert_eq!(last_reign_of(series), 4);
}

#[test]
fn spellends_stopping_rule_census() {
    // SE-10. The stopping rule census of
    // DH-103 over the enrolled ninety three
    // series, the series standing in a run
    // under DH-36 with the winner's race wins
    // standing in a single run over the
    // decided record, the closing run at two
    // or more, standing at thirteen series,
    // and every series among them standing
    // matched under DH-102, neither end
    // standing above the other at any of
    // them. Fails under UU-1, the closing runs
    // classing eight of them first longer,
    // two last longer, and three matched
    // there. Fails under UU-2, the first
    // reigns classing five first longer, six
    // last longer, and two matched there.
    // Fails under UU-4, the longest reigns
    // classing them as the first reigns do
    // there. Fails under UU-7, the first
    // strikes classing them as the closing
    // runs do there. Fails under UU-8, the
    // last reigns classing them as the first
    // reigns do there. Passes under UU-3, the
    // longest spells classing all thirteen
    // matched there. Passes under UU-5,
    // matched standing unchanged under the
    // exchange. Passes under UU-6, the census
    // reading the classes alone, where the
    // sections stand outside the count.
    let mut in_a_run = 0;
    let mut not_matched = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((class, _, _)) = spellends_class(series) else {
                continue;
            };
            let winner = winner_of(series).expect("a decided series");
            let runs = runs_of(&winner_flags(&decided_record(series), winner));
            if runs.len() == 1 && runs[0] >= 2 {
                in_a_run += 1;
                if class != SpellendsClass::Matched {
                    not_matched += 1;
                }
            }
        }
    }
    assert_eq!(in_a_run, 13);
    assert_eq!(not_matched, 0);
}

#[test]
fn spellends_shadow_census() {
    // SE-11. The shadow census of DH-103 over
    // the enrolled ninety three series, the
    // first spell standing at the first reign
    // of DH-66 at thirty series, the nearest
    // standing seat to the longest spell
    // threshold partition of DH-80, DH-82, and
    // DH-84, whose own standing partition the
    // first spell's matches at eighty four of
    // the ninety one head series. Fails under
    // UU-1, the closing runs standing at the
    // first reigns at twenty series there.
    // Fails under UU-3, the longest spells
    // standing at the first reigns at twenty
    // five series there. Fails under UU-7, the
    // first strikes standing at the first
    // reigns at forty nine series there.
    // Passes under UU-2, the second figures
    // standing outside the count. Passes under
    // UU-4, the second figures standing
    // outside the count. Passes under UU-5,
    // the classes standing outside the count.
    // Passes under UU-6, the report standing
    // outside the count. Passes under UU-8,
    // the second figures standing outside the
    // count.
    let mut shadowed = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((_, first_spell, _)) = spellends_class(series) else {
                continue;
            };
            total += 1;
            if first_spell == first_reign_of(series) {
                shadowed += 1;
            }
        }
    }
    assert_eq!(total, 93);
    assert_eq!(shadowed, 30);
}

#[test]
fn spellends_target_one_boundary() {
    // SE-12. The wins target one boundary of
    // DH-103. A series at a wins target of one
    // stands matched at a first spell of none
    // and a last spell of none, its only
    // decided race being the deciding race,
    // the winner never standing behind, a
    // parting from DH-100's one and one at
    // this seat. Fails under UU-1, its closing
    // run of one standing as the first figure
    // and classing it first longer. Fails
    // under UU-2, its first reign of one
    // standing as the second figure and
    // classing it last longer. Fails under
    // UU-4, its longest reign of one standing
    // as under UU-2 there. Fails under UU-7,
    // its first strike of one standing as
    // under UU-1 there. Fails under UU-8, its
    // last reign of one standing as under
    // UU-2 there. Passes under UU-3, its
    // longest spell of none standing as its
    // first spell does. Passes under UU-5,
    // matched standing unchanged under the
    // exchange. Passes under UU-6, the entry
    // standing outside the report's sections.
    let dir = temp_dir("spellends_target_one");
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
        spellends_class(&championship.series[0]),
        Some((SpellendsClass::Matched, 0, 0))
    );
}

#[test]
fn spellends_no_winner_characterization() {
    // SE-13. The no winner characterization
    // of DH-103. A series holding no winner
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
    let dir = temp_dir("spellends_no_winner");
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
    assert_eq!(spellends_class(&championship.series[0]), None);
    assert_eq!(
        spellends_report(&championship),
        vec![
            "spellends".to_string(),
            "spellends, 1 series, 0 first longer, 0 last longer, 0 matched, 1 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn spellends_load_boundary() {
    // SE-14. The load boundary. A championship
    // holding no series stands refused at the
    // load with the one defect named at
    // DH-103. Fails under no variant of the
    // eight. The refusal stands at the load,
    // ahead of the reading, so no mutation of
    // the reading reaches it.
    let dir = temp_dir("spellends_empty");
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
fn spellends_depths_sections() {
    // SE-15. The depths report sections pin,
    // the report standing at its header and
    // its closing alone, neither series
    // standing last longer. Fails under UU-1,
    // its first series' closing run standing
    // below its last spell and classing it
    // last longer, drawing its section. Fails
    // under UU-7, its first series' first
    // strike standing as under UU-1 there.
    // Passes under UU-2, its first series'
    // first reign of one standing below its
    // first spell of five and classing it
    // first longer, neither series standing
    // last longer for a section to stand for.
    // Passes under UU-3, its longest spells
    // standing at the first spells over both
    // series and both standing matched.
    // Passes under UU-4, as under UU-2 there.
    // Passes under UU-5, matched standing
    // unchanged under the exchange. Passes
    // under UU-6, no series standing first
    // longer over the depths pair for a
    // section to stand for. Passes under UU-8,
    // as under UU-2 there.
    let championship = load_example("constructed-depths.json");
    let report = spellends_report(&championship);
    assert_eq!(report.len(), 2);
    assert!(!report.iter().any(|line| line.starts_with("series ")));
}

#[test]
fn spellends_first_longer_census() {
    // SE-16. The first longer census of
    // DH-103 over the enrolled ninety three
    // series, the series standing first
    // longer standing at five series. Fails
    // under UU-1, the closing runs classing
    // sixty series first longer there. Fails
    // under UU-2, the first reigns classing
    // twenty four there. Fails under UU-3,
    // the longest spells classing ten there.
    // Fails under UU-4, the longest reigns
    // classing twenty four there. Fails under
    // UU-5, the exchange classing three
    // there. Fails under UU-7, the first
    // strikes classing fifty two there. Fails
    // under UU-8, the last reigns classing
    // twenty five there. Passes under UU-6,
    // the classes standing outside the
    // report's sections.
    let mut first_longer = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            if let Some((class, _, _)) = spellends_class(series) {
                total += 1;
                if class == SpellendsClass::FirstLonger {
                    first_longer += 1;
                }
            }
        }
    }
    assert_eq!(total, 93);
    assert_eq!(first_longer, 5);
}

#[test]
fn spellends_aggregate_closing() {
    // SE-17. The aggregate closing counts of
    // DH-103 over the enrolled ninety three
    // series, asserting ninety three series,
    // five first longer, three last longer,
    // eighty five matched, and no series
    // holding no winner. Fails under UU-1,
    // UU-2, UU-3, UU-4, UU-5, UU-7, and UU-8,
    // the closing runs, the first reigns, the
    // longest spells, the longest reigns, the
    // exchange, the first strikes, and the
    // last reigns moving the closing counts
    // there. Passes under UU-6, the closing
    // standing as before while its sections
    // move.
    let mut totals = vec![0u64; 5];
    for championship in enrolled() {
        let report = spellends_report(&championship);
        let counts = closing_counts(report.last().expect("a closing"));
        for (index, count) in counts.iter().enumerate() {
            totals[index] += count;
        }
    }
    assert_eq!(totals, vec![93, 5, 3, 85, 0]);
}

#[test]
fn spellends_pair_section_span() {
    // SE-18. The section span pin over the
    // constructed spellends championship's
    // second series, the pair's one last
    // longer series, its section standing at
    // the series line and spanning its decided
    // record at places one through eleven,
    // its figure line reading first spell one
    // and last spell three over the decided
    // record. The seat stands on the pair's
    // own section, the survey championship
    // holding no last longer series under
    // DH-102 for a survey section to stand,
    // a parting from DH-101's survey seat
    // stated in the open in the design record.
    // Fails under UU-1, drill B's closing run
    // of three standing as the first figure
    // and classing it matched, its section
    // standing down. Fails under UU-2, its
    // first reign of one standing as the
    // second figure and classing it matched,
    // its section standing down. Fails under
    // UU-3, its longest spell of three
    // standing as the first figure as under
    // UU-1 there. Fails under UU-4, its
    // longest reign of one standing as under
    // UU-2 there. Fails under UU-5, the
    // exchange classing it first longer, its
    // section standing down. Fails under UU-6,
    // the sections standing for the first
    // longer series and this series losing
    // its section. Fails under UU-8, its last
    // reign of one standing as under UU-2
    // there. Passes under UU-7, drill B's
    // first strike of one standing as its
    // first spell does, its section and its
    // figure line standing as before.
    let championship = load_example("constructed-spellends.json");
    let report = spellends_report(&championship);
    let start = report
        .iter()
        .position(|line| line.starts_with("series 2, "))
        .expect("a section");
    assert!(report[start + 2].starts_with("race 1, "));
    assert!(report[start + 12].starts_with("race 11, "));
    assert_eq!(
        report[start + 13],
        "first spell 1, last spell 3 over the decided record"
    );
}

#[test]
fn spellends_matched_census() {
    // SE-19. The matched census of DH-103 over
    // the enrolled ninety three series, the
    // series standing matched standing at
    // eighty five series. Fails under UU-1,
    // the closing runs classing twenty two
    // series matched there. Fails under UU-2,
    // the first reigns classing thirty there.
    // Fails under UU-3, the longest spells
    // classing eighty three there. Fails
    // under UU-4, the longest reigns classing
    // twenty seven there. Fails under UU-7,
    // the first strikes classing twenty one
    // there. Fails under UU-8, the last reigns
    // classing thirty one there. Passes under
    // UU-5, the exchange leaving matched
    // standing. Passes under UU-6, the classes
    // standing outside the report's sections.
    let mut matched = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            if let Some((class, _, _)) = spellends_class(series) {
                total += 1;
                if class == SpellendsClass::Matched {
                    matched += 1;
                }
            }
        }
    }
    assert_eq!(total, 93);
    assert_eq!(matched, 85);
}

#[test]
fn spellends_last_longer_census() {
    // SE-20. The last longer census of DH-103
    // over the enrolled ninety three series,
    // the series standing last longer standing
    // at three series. Fails under UU-1, the
    // closing runs classing eleven series last
    // longer there. Fails under UU-2, the
    // first reigns classing thirty nine
    // there. Fails under UU-3, the longest
    // spells classing no series last longer
    // there. Fails under UU-4, the longest
    // reigns classing forty two there. Fails
    // under UU-5, the exchange classing five
    // there. Fails under UU-7, the first
    // strikes classing twenty there. Fails
    // under UU-8, the last reigns classing
    // thirty seven there. Passes under UU-6,
    // the classes standing outside the
    // report's sections.
    let mut last_longer = 0;
    let mut total = 0;
    for championship in enrolled() {
        for series in &championship.series {
            if let Some((class, _, _)) = spellends_class(series) {
                total += 1;
                if class == SpellendsClass::LastLonger {
                    last_longer += 1;
                }
            }
        }
    }
    assert_eq!(total, 93);
    assert_eq!(last_longer, 3);
}
