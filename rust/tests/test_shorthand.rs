//! Pins for DH-94 and DH-95 in the Round 48
//! section of CONTRACT.md. The discrimination
//! record of this file stands pin by pin, and
//! no blanket claim stands over it. The
//! shorthand cure renders no golden and seats
//! no sweep arm, so no pin of this file stands
//! in a golden census, and the parting from
//! the clash record files' shape stands stated
//! in DH-95 itself. The discrimination each
//! pin carries is against the stated reversion
//! of DH-94 beside it. Five reversions are
//! named for the whole file. QQ-1, the DH-87
//! sentence reverted to its shorthand form at
//! its obligation seat. QQ-2, the DH-89
//! sentence reverted. QQ-3, the DH-91 sentence
//! reverted. QQ-4, one restated pin name
//! reverted to its shorthand form in one clash
//! file. QQ-5, the conjunction clause struck
//! from the three sentences at their
//! obligation seats.

mod shared;

use std::path::{Path, PathBuf};

use deadheat::championship::{load_championship_file, Championship};
use deadheat::crossclash::{crossclash_class, CrossclashClass};
use deadheat::json::JsonValue;
use deadheat::lastclash::{lastclash_class, LastclashClass};
use deadheat::races::decide_winner;
use deadheat::series::Series;
use deadheat::tailclash::{tailclash_class, TailclashClass};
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

const RESTATED_87: &str = "The last stand of a series stands above the closing run of the series at no series standing in a run under DH-36 with the winner's race wins standing in a single run over the enrolment the generated step renders.";
const SHORTHAND_87: &str = "The last stand of a series stands above the closing run of the series at no series standing in a run under DH-36 over the enrolment the generated step renders.";
const RESTATED_89: &str = "The last stand of a series stands above the first strike of the series at no series standing in a run under DH-64 with the winner's race wins standing in a single run over the enrolment the generated step renders.";
const SHORTHAND_89: &str = "The last stand of a series stands above the first strike of the series at no series standing in a run under DH-64 over the enrolment the generated step renders.";
const RESTATED_91: &str = "The first stand of a series stands above the closing run of the series at no series standing in a run under DH-36 with the winner's race wins standing in a single run over the enrolment the generated step renders.";
const SHORTHAND_91: &str = "The first stand of a series stands above the closing run of the series at no series standing in a run under DH-36 over the enrolment the generated step renders.";

const RESTATED_NAME: &str = "no_series_standing_in_a_single_run_stands_stand_longer_or_matched";
const SHORTHAND_NAME: &str = "no_series_standing_in_a_run_stands_stand_longer_or_matched";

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

fn lastclash_figures(series: &Series) -> Option<(u64, u64)> {
    let winner = winner_of(series)?;
    let decided = decided_record(series);
    let winner_runs = runs_of(&winner_flags(&decided, winner));
    let loser_runs = runs_of(&winner_flags(&decided, 1 - winner));
    let closing_run = *winner_runs.last()?;
    let last_stand = loser_runs.last().copied().unwrap_or(0);
    Some((closing_run, last_stand))
}

fn crossclash_figures(series: &Series) -> Option<(u64, u64)> {
    let winner = winner_of(series)?;
    let decided = decided_record(series);
    let winner_runs = runs_of(&winner_flags(&decided, winner));
    let loser_runs = runs_of(&winner_flags(&decided, 1 - winner));
    let first_strike = *winner_runs.first()?;
    let last_stand = loser_runs.last().copied().unwrap_or(0);
    Some((first_strike, last_stand))
}

fn tailclash_figures(series: &Series) -> Option<(u64, u64)> {
    let winner = winner_of(series)?;
    let decided = decided_record(series);
    let winner_runs = runs_of(&winner_flags(&decided, winner));
    let loser_runs = runs_of(&winner_flags(&decided, 1 - winner));
    let closing_run = *winner_runs.last()?;
    let first_stand = loser_runs.first().copied().unwrap_or(0);
    Some((closing_run, first_stand))
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).expect("a text file")
}

#[test]
fn the_restated_lastclash_sentence_stands_whole_with_its_shorthand_form_absent() {
    // SH-1. The DH-87 sentence seat. The
    // restated sentence stands whole in the
    // contract and its shorthand form stands
    // at no place in it. Fails under QQ-1,
    // the sentence reverted at its seat, and
    // under QQ-5, the clause struck there.
    // Passes under QQ-2, QQ-3, and QQ-4, the
    // other sentences and the pin names
    // standing outside this seat.
    let text = read(&repo_root().join("CONTRACT.md"));
    assert!(text.contains(RESTATED_87));
    assert_eq!(text.matches(SHORTHAND_87).count(), 0);
}

#[test]
fn the_restated_crossclash_sentence_stands_whole_with_its_shorthand_form_absent() {
    // SH-2. The DH-89 sentence seat. The
    // restated sentence stands whole in the
    // contract and its shorthand form stands
    // at no place in it. Fails under QQ-2,
    // the sentence reverted at its seat, and
    // under QQ-5, the clause struck there.
    // Passes under QQ-1, QQ-3, and QQ-4, the
    // other sentences and the pin names
    // standing outside this seat.
    let text = read(&repo_root().join("CONTRACT.md"));
    assert!(text.contains(RESTATED_89));
    assert_eq!(text.matches(SHORTHAND_89).count(), 0);
}

#[test]
fn the_restated_tailclash_sentence_stands_whole_with_its_shorthand_form_absent() {
    // SH-3. The DH-91 sentence seat. The
    // restated sentence stands whole in the
    // contract and its shorthand form stands
    // at no place in it. Fails under QQ-3,
    // the sentence reverted at its seat, and
    // under QQ-5, the clause struck there.
    // Passes under QQ-1, QQ-2, and QQ-4, the
    // other sentences and the pin names
    // standing outside this seat.
    let text = read(&repo_root().join("CONTRACT.md"));
    assert!(text.contains(RESTATED_91));
    assert_eq!(text.matches(SHORTHAND_91).count(), 0);
}

#[test]
fn the_shorthand_sentences_stand_at_no_place_and_the_restated_at_one_place_each() {
    // SH-4. The shorthand census over the
    // whole contract. The three shorthand
    // sentences stand at no place and the
    // three restated sentences stand at one
    // place each. Fails under QQ-1, QQ-2,
    // QQ-3, and QQ-5, each reversion seating
    // a shorthand sentence at a seat or
    // striking a restated one there. Passes
    // under QQ-4, the pin names standing
    // outside the contract.
    let text = read(&repo_root().join("CONTRACT.md"));
    assert_eq!(text.matches(SHORTHAND_87).count(), 0);
    assert_eq!(text.matches(SHORTHAND_89).count(), 0);
    assert_eq!(text.matches(SHORTHAND_91).count(), 0);
    assert_eq!(text.matches(RESTATED_87).count(), 1);
    assert_eq!(text.matches(RESTATED_89).count(), 1);
    assert_eq!(text.matches(RESTATED_91).count(), 1);
}

#[test]
fn the_single_run_series_stand_at_thirteen_with_none_stand_longer_or_matched_under_dh_86() {
    // SH-5. The DH-87 subset census over the
    // enrolled eighty five series, the series
    // whose winner's race wins stand in a
    // single run standing at thirteen, and
    // none of them standing stand longer or
    // matched under DH-86, every one standing
    // closing longer, the last stand standing
    // above the closing run at none of them.
    // Falls under no QQ reversion, its
    // discrimination standing in the carried
    // MM family, falling under MM-3, MM-4,
    // and MM-5 where LC-10 falls and standing
    // under MM-1.
    let mut single_run = 0;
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
                single_run += 1;
                if class == LastclashClass::StandLonger {
                    stand_longer += 1;
                }
                if class == LastclashClass::Matched {
                    matched += 1;
                }
            }
        }
    }
    assert_eq!(single_run, 13);
    assert_eq!(stand_longer, 0);
    assert_eq!(matched, 0);
}

#[test]
fn the_single_run_series_stand_at_thirteen_with_none_stand_longer_or_matched_under_dh_88() {
    // SH-6. The DH-89 subset census over the
    // enrolled eighty five series, the series
    // whose winner's race wins stand in a
    // single run standing at thirteen, and
    // none of them standing stand longer or
    // matched under DH-88, every one standing
    // strike longer. Falls under no QQ
    // reversion, its discrimination standing
    // in the carried NN family, falling under
    // NN-3, NN-4, and NN-5 where CC-10 falls
    // and standing under NN-1.
    let mut single_run = 0;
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
                single_run += 1;
                if class == CrossclashClass::StandLonger {
                    stand_longer += 1;
                }
                if class == CrossclashClass::Matched {
                    matched += 1;
                }
            }
        }
    }
    assert_eq!(single_run, 13);
    assert_eq!(stand_longer, 0);
    assert_eq!(matched, 0);
}

#[test]
fn the_single_run_series_stand_at_thirteen_with_none_stand_longer_or_matched_under_dh_90() {
    // SH-7. The DH-91 subset census over the
    // enrolled eighty five series, the series
    // whose winner's race wins stand in a
    // single run standing at thirteen, and
    // none of them standing stand longer or
    // matched under DH-90, every one standing
    // closing longer. Falls under no QQ
    // reversion, its discrimination standing
    // in the carried OO family, falling under
    // OO-3, OO-4, and OO-5 where TC-10 falls
    // and standing under OO-1.
    let mut single_run = 0;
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
                single_run += 1;
                if class == TailclashClass::StandLonger {
                    stand_longer += 1;
                }
                if class == TailclashClass::Matched {
                    matched += 1;
                }
            }
        }
    }
    assert_eq!(single_run, 13);
    assert_eq!(stand_longer, 0);
    assert_eq!(matched, 0);
}

#[test]
fn the_dh_87_falls_census_stands_at_two_series() {
    // SH-8. The DH-87 falls census over the
    // enrolled eighty five series. The series
    // standing in a run under DH-36, the
    // closing run standing at two or more,
    // with the last stand standing above the
    // closing run stand at two, the third
    // series of the survey championship and
    // the second series of the constructed
    // peak championship, at the figures DH-94
    // states. Falls under no variant of any
    // family, its figures standing counted in
    // the test species from the decided
    // record alone, failable against the
    // enrolment the generated step renders
    // and against nothing else.
    let mut falls = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((closing_run, last_stand)) = lastclash_figures(series) else {
                continue;
            };
            if closing_run >= 2 && last_stand > closing_run {
                falls += 1;
            }
        }
    }
    assert_eq!(falls, 2);
}

#[test]
fn the_dh_89_falls_census_stands_at_one_series() {
    // SH-9. The DH-89 falls census over the
    // enrolled eighty five series. The series
    // standing in a run under DH-64, the first
    // strike standing at two or more, with
    // the last stand standing above the first
    // strike stand at one, the second series
    // of the constructed peak championship,
    // at the figures DH-94 states. Falls
    // under no variant of any family, its
    // figures standing counted in the test
    // species from the decided record alone,
    // failable against the enrolment the
    // generated step renders and against
    // nothing else.
    let mut falls = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((first_strike, last_stand)) = crossclash_figures(series) else {
                continue;
            };
            if first_strike >= 2 && last_stand > first_strike {
                falls += 1;
            }
        }
    }
    assert_eq!(falls, 1);
}

#[test]
fn the_dh_91_falls_census_stands_at_two_series() {
    // SH-10. The DH-91 falls census over the
    // enrolled eighty five series. The series
    // standing in a run under DH-36, the
    // closing run standing at two or more,
    // with the first stand standing above the
    // closing run stand at two, the first
    // series of the constructed firstspell
    // championship and the second series of
    // the constructed peak championship, at
    // the figures DH-94 states. Falls under
    // no variant of any family, its figures
    // standing counted in the test species
    // from the decided record alone, failable
    // against the enrolment the generated
    // step renders and against nothing else.
    let mut falls = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((closing_run, first_stand)) = tailclash_figures(series) else {
                continue;
            };
            if closing_run >= 2 && first_stand > closing_run {
                falls += 1;
            }
        }
    }
    assert_eq!(falls, 2);
}

#[test]
fn the_single_run_pin_name_stands_at_one_place_in_each_clash_file_and_the_shorthand_name_at_none() {
    // SH-11. The restated names census. The
    // single run name stands at one place in
    // each of the three clash files, in
    // test_lastclash.rs at its LC-10
    // definition, in test_crossclash.rs at
    // its CC-10 definition, and in
    // test_tailclash.rs at its TC-10
    // definition, and the shorthand name
    // stands at no place in any of them.
    // Fails under QQ-4, one restated name
    // reverted to its shorthand form in one
    // clash file. Passes under QQ-1, QQ-2,
    // QQ-3, and QQ-5, the contract sentences
    // standing outside the clash files.
    for name in [
        "test_lastclash.rs",
        "test_crossclash.rs",
        "test_tailclash.rs",
    ] {
        let text = read(&repo_root().join("rust/tests").join(name));
        assert_eq!(text.matches(RESTATED_NAME).count(), 1);
        assert_eq!(text.matches(SHORTHAND_NAME).count(), 0);
    }
}

#[test]
fn the_series_standing_alone_under_dh_36_stand_at_twenty_four_with_the_first_stand_above_the_first_strike_at_two(
) {
    // SH-12. The DH-85 census of DH-94 over
    // the enrolled eighty five series. The
    // series standing alone under DH-36, the
    // closing run standing at one, stand at
    // twenty four, and the first stand stands
    // above the first strike at two of them,
    // the first series of the constructed
    // lastclash championship and the first
    // series of the constructed endclash
    // championship, the championships
    // constructed after DH-85's round. Falls
    // under no variant of any family, its
    // figures standing counted in the test
    // species from the decided record alone,
    // failable against the enrolment the
    // generated step renders and against
    // nothing else.
    let mut alone = 0;
    let mut above = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((closing_run, first_stand)) = tailclash_figures(series) else {
                continue;
            };
            let Some((first_strike, _)) = crossclash_figures(series) else {
                continue;
            };
            if closing_run == 1 {
                alone += 1;
                if first_stand > first_strike {
                    above += 1;
                }
            }
        }
    }
    assert_eq!(alone, 24);
    assert_eq!(above, 2);
}

#[test]
fn a_series_holding_no_winner_stands_in_no_class_and_no_population() {
    // SH-13. The no winner characterization.
    // A series holding no winner, its three
    // races standing at two wins against one
    // at a target of three, standing in no
    // class under DH-86, DH-88, or DH-90 and
    // in no population this record names, the
    // single run subset and the falls
    // censuses each reading a decided record
    // the series does not hold. Falls under
    // no variant of any family, each mutation
    // reading a decided record the series
    // does not hold, and it stands in the
    // roster so the no winner place of DH-94
    // stands pinned in words.
    let dir = temp_dir("shorthand-sh13");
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
    let series = &championship.series[0];
    assert_eq!(winner_of(series), None);
    assert_eq!(lastclash_figures(series), None);
    assert_eq!(crossclash_figures(series), None);
    assert_eq!(tailclash_figures(series), None);
}
