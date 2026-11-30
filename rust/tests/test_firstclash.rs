//! Pins for DH-84 and DH-85 in the Round 43
//! section of CONTRACT.md. The discrimination
//! record of this file stands pin by pin, and
//! no blanket claim stands over it. The
//! firstclash reading, its library function,
//! and its command do not stand on the pre
//! round tree, so every pin in this file that
//! names the firstclash reading is absent
//! there at compile time. That absence is
//! recorded once here and is not a
//! discrimination claim. The discrimination
//! each pin carries is against the stated
//! mutation of DH-84 beside it. Eight
//! mutations are named for the whole file.
//! LL-1, the closing run of DH-36 standing as
//! the first figure in the first strike's
//! place. LL-2, the last stand of DH-60
//! standing as the second figure in the first
//! stand's place. LL-3, the first reign of
//! DH-72 standing as the first figure. LL-4,
//! the first spell of DH-72 standing as the
//! second figure. LL-5, the classes exchanged,
//! a series whose first strike stands above
//! its first stand standing stand longer and
//! a series whose first stand stands above
//! its first strike standing strike longer,
//! matched standing unchanged. LL-6, the
//! report carrying its sections for the
//! strike longer series instead of the stand
//! longer. LL-7, the longest run of race wins
//! of the winner standing as the first figure.
//! LL-8, the longest run of race wins of the
//! loser standing as the second figure.

mod shared;

use std::path::{Path, PathBuf};

use deadheat::championship::{load_championship_file, Championship};
use deadheat::firstclash::{firstclash_class, firstclash_report, FirstclashClass};
use deadheat::json::JsonValue;
use deadheat::races::decide_winner;
use deadheat::series::Series;
use num_bigint::BigInt;
use shared::*;

const ALPHA: &str = "alpha-1";
const BETA: &str = "beta-1";

const ENROLLED: [&str; 34] = [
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
fn the_constructed_pair_classes_its_drills_at_their_first_runs() {
    // FC-1. The pair classification pin over
    // the constructed firstclash championship.
    // Drill A seats birch as champion at a wins
    // target of five, winning five races to
    // four over the sequence LWLWWLLWW, its
    // first strike at one and its first stand
    // at one, matched. Drill B seats ash as
    // champion at the same target and split
    // over LWWLLWLWW, its first strike at two
    // and its first stand at one, strike
    // longer. The pair shares its tally family
    // whole and parts at the first runs alone
    // within that family. Fails under LL-1,
    // the closing runs standing at two and two
    // in the first figures' place and drill A
    // classing strike longer there. Fails under
    // LL-2, the last stands standing at two and
    // one and drill A classing stand longer
    // there. Fails under
    // LL-3, the first reigns standing at one
    // and one and drill B classing matched.
    // Fails under LL-5, the exchange classing
    // drill B stand longer. Fails under LL-7,
    // the longest runs standing at two and two
    // and drill A classing strike longer.
    // Fails under LL-8, the longest stands
    // standing at two and two and drill A
    // classing stand longer. Passes under
    // LL-4, the first spells standing at one
    // over both drills as their first stands
    // do. Passes under LL-6, the entry standing
    // outside the report's sections.
    let championship = load_example("constructed-firstclash.json");
    let first = &championship.series[0];
    let second = &championship.series[1];
    assert_eq!(
        firstclash_class(first),
        Some((FirstclashClass::Matched, 1, 1))
    );
    assert_eq!(
        firstclash_class(second),
        Some((FirstclashClass::StrikeLonger, 2, 1))
    );
}

#[test]
fn the_survey_championship_closes_at_three_strike_longer_one_stand_longer_and_two_matched() {
    // FC-2. The survey championship's closing
    // line, asserting three strike longer, one
    // stand longer, and two matched over its
    // six series. Fails under LL-2, LL-4, LL-5,
    // LL-7, and LL-8, the last stands, the
    // first spells, the exchange, the longest
    // runs, and the longest stands classing
    // the survey series apart from their
    // firstclash classes there. Passes under
    // LL-1, the closing runs classing the
    // survey series as their first strikes do.
    // Passes under LL-3, the first reigns
    // classing them so. Passes under LL-6, the
    // closing standing as before while its
    // sections move.
    let championship = load_example("survey-championship.json");
    let report = firstclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("firstclash, 6 series, 3 strike longer, 1 stand longer, 2 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![6, 3, 1, 2, 0]
    );
}

#[test]
fn the_league_championship_closes_at_five_strike_longer_one_stand_longer_and_four_matched() {
    // FC-3. The league championship's closing
    // line, asserting five strike longer, one
    // stand longer, and four matched over its
    // ten series. Fails under LL-1, LL-2, LL-3,
    // LL-4, LL-5, and LL-7, the league fields
    // moving under each. Passes under LL-6,
    // the closing standing as before while its
    // sections move. Passes under LL-8, the
    // longest stands classing the league
    // series as their first stands do.
    let championship = load_example("league-championship.json");
    let report = firstclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("firstclash, 10 series, 5 strike longer, 1 stand longer, 4 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![10, 5, 1, 4, 0]
    );
}

#[test]
fn the_championship_example_closes_at_two_strike_longer_with_no_section() {
    // FC-4. The championship example's closing
    // line and its sections, asserting two
    // strike longer and no stand longer or
    // matched over its two series, with no
    // section standing for either series.
    // Fails under LL-1, the closing run of its
    // first series standing at one against its
    // first strike at two and classing it
    // matched. Fails under LL-5, the exchange
    // classing both series stand longer and
    // drawing their sections. Fails under
    // LL-6, the sections standing for the
    // strike longer series and this
    // championship carrying two there. Passes
    // under LL-2, the last stands standing at
    // one at both series as their first stands
    // do. Passes under LL-3, the first reign
    // of four at its first series leaving both
    // series strike longer. Passes under LL-4,
    // the first spell of none at its first
    // series leaving both strike longer.
    // Passes under LL-7 and LL-8, the longest
    // runs and the longest stands standing at
    // the first runs at both series.
    let championship = load_example("championship.json");
    let report = firstclash_report(&championship);
    assert_eq!(
        report,
        vec![
            "firstclash".to_string(),
            "firstclash, 2 series, 2 strike longer, 0 stand longer, 0 matched, 0 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn the_constructed_depths_championship_closes_at_one_stand_longer_and_one_matched() {
    // FC-5. The constructed depths
    // championship's closing line, asserting
    // one stand longer and one matched over
    // its two series. Fails under LL-1, its
    // first series' closing run standing at
    // three against its first strike at one
    // and classing it matched. Fails under
    // LL-2, its last stands classing its
    // series apart there. Fails under LL-5,
    // the classes of its two series standing
    // exchanged there. Fails under LL-7, its
    // first series' longest run standing at
    // three against its first strike at one.
    // Passes under LL-3, its first reigns
    // classing its series as their first
    // strikes do. Passes under LL-4, its first
    // spells classing them so. Passes under
    // LL-6, the closing standing as before.
    // Passes under LL-8, its longest stands
    // standing at its first stands.
    let championship = load_example("constructed-depths.json");
    let report = firstclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("firstclash, 2 series, 0 strike longer, 1 stand longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 0, 1, 1, 0]
    );
}

#[test]
fn the_constructed_firstclash_championship_closes_at_one_strike_longer_and_one_matched() {
    // FC-6. The constructed firstclash
    // championship's closing line, asserting
    // one strike longer and one matched over
    // its two series, the pair standing built
    // for this reading. Fails under LL-1,
    // LL-2, LL-3, LL-5, LL-7, and LL-8, the
    // closing runs, the last stands, the first
    // reigns, the exchange, the longest runs,
    // and the longest stands classing the two
    // drills apart from their firstclash
    // classes there. Passes under LL-4, the
    // first spells standing at one over both
    // drills as their first stands do. Passes
    // under LL-6, the closing standing as
    // before while its sections move.
    let championship = load_example("constructed-firstclash.json");
    let report = firstclash_report(&championship);
    assert_eq!(
        report.last().map(|line| line.as_str()),
        Some("firstclash, 2 series, 1 strike longer, 0 stand longer, 1 matched, 0 no winner")
    );
    assert_eq!(
        closing_counts(report.last().expect("a closing")),
        vec![2, 1, 0, 1, 0]
    );
}

#[test]
fn the_first_drill_stands_matched_at_first_runs_of_one_and_one() {
    // FC-7. The first drill's entry assertion.
    // The drill stands matched at a first
    // strike of one and a first stand of one,
    // its closing run standing at two, its
    // last stand at two, its longest run at
    // two, and its longest stand at two. Fails
    // under LL-1, its closing run of two
    // standing as the first figure and
    // classing it strike longer. Fails under
    // LL-2, its last stand of two standing as
    // the second figure and classing it stand
    // longer. Fails under LL-7, its longest run
    // standing at two against its first strike
    // at one and classing it strike longer.
    // Fails under LL-8, its longest stand
    // standing at two against its first stand
    // at one and classing it stand longer.
    // Passes under LL-3, its first reign
    // standing at one as its first strike
    // does. Passes under LL-4, its first spell
    // standing at one as its first stand does.
    // Passes under LL-5, matched standing
    // unchanged under the exchange. Passes
    // under LL-6, the entry standing outside
    // the report's sections.
    let championship = load_example("constructed-firstclash.json");
    let series = &championship.series[0];
    assert_eq!(
        firstclash_class(series),
        Some((FirstclashClass::Matched, 1, 1))
    );
    assert_eq!(closing_run_of(series), 2);
    assert_eq!(last_stand_of(series), 2);
}

#[test]
fn the_second_drill_stands_strike_longer_at_first_runs_of_two_and_one() {
    // FC-8. The second drill's entry
    // assertion, the series standing strike
    // longer at a first strike of two and a
    // first stand of one, its closing run
    // standing at two, its last stand at one,
    // its first reign at one, its first spell
    // at one, and its longest run at two.
    // Fails under LL-3, its first reign of one
    // standing as the first figure and
    // classing it matched. Fails under LL-5,
    // the exchange classing it stand longer.
    // Fails under LL-8, its longest stand of
    // two standing as the second figure and
    // classing it matched. Passes under LL-1, its
    // closing run standing at two as its first
    // strike does. Passes under LL-2, its last
    // stand standing at one as its first stand
    // does. Passes under LL-4, its first spell
    // standing at one as its first stand does.
    // Passes under LL-6, the entry standing
    // outside the report's sections. Passes
    // under LL-7, its longest run standing at
    // two as its first strike does.
    let championship = load_example("constructed-firstclash.json");
    let series = &championship.series[1];
    assert_eq!(
        firstclash_class(series),
        Some((FirstclashClass::StrikeLonger, 2, 1))
    );
    assert_eq!(closing_run_of(series), 2);
    assert_eq!(last_stand_of(series), 1);
    assert_eq!(first_reign_of(series), 1);
    assert_eq!(first_spell_of(series), 1);
}

#[test]
fn the_championship_examples_first_series_stands_strike_longer_at_two_and_one() {
    // FC-9. The championship example's first
    // series seat, the series standing strike
    // longer at a first strike of two and a
    // first stand of one, its closing run
    // standing at one, its last stand at one,
    // its first reign at four, its first spell
    // at none, its longest run at two, and its
    // longest stand at one. Fails under LL-1,
    // its closing run of one standing as the
    // first figure and classing it matched.
    // Fails under LL-3, its first reign of
    // four standing as the first figure and
    // its figures standing apart there. Fails
    // under LL-4, its first spell of none
    // standing as the second figure and its
    // figures standing apart there. Fails
    // under LL-5, the exchange classing it
    // stand longer. Passes under LL-2, its
    // last stand standing at one as its first
    // stand does. Passes under LL-6, the entry
    // standing outside the report's sections.
    // Passes under LL-7, its longest run
    // standing at two as its first strike
    // does. Passes under LL-8, its longest
    // stand standing at one as its first
    // stand does.
    let championship = load_example("championship.json");
    let series = &championship.series[0];
    assert_eq!(
        firstclash_class(series),
        Some((FirstclashClass::StrikeLonger, 2, 1))
    );
    assert_eq!(closing_run_of(series), 1);
    assert_eq!(last_stand_of(series), 1);
    assert_eq!(first_reign_of(series), 4);
    assert_eq!(first_spell_of(series), 0);
}

#[test]
fn no_series_standing_alone_stands_stand_longer() {
    // FC-10. The stopping rule census of
    // DH-85 over the enrolled seventy seven
    // series, the series standing alone under
    // DH-36, their closing run standing at
    // one, standing at twenty one series, and
    // no series among them standing stand
    // longer under DH-84, the first stand of a
    // series standing above its first strike
    // at no series standing alone. Fails under
    // LL-1, the closing runs standing as the
    // first figures and the alone seats
    // themselves moving there. Fails under
    // LL-2, LL-5, and LL-8, the last stands,
    // the exchange, and the longest stands
    // classing an alone series stand longer
    // there. Passes under LL-3, LL-4, and
    // LL-7, the first reigns, the first
    // spells, and the longest runs classing no
    // alone series stand longer there. Passes
    // under LL-6, the census reading the
    // classes and the closing runs alone,
    // where the sections stand outside the
    // count.
    let mut alone = 0;
    let mut stand_longer = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let Some((class, _, _)) = firstclash_class(series) else {
                continue;
            };
            if closing_run_of(series) == 1 {
                alone += 1;
                if class == FirstclashClass::StandLonger {
                    stand_longer += 1;
                }
            }
        }
    }
    assert_eq!(alone, 21);
    assert_eq!(stand_longer, 0);
}

#[test]
fn the_first_strike_stands_at_the_first_reign_at_forty_series() {
    // FC-11. The shadow census of DH-84 over
    // the enrolled seventy seven series, the
    // first strike standing at the first reign
    // at exactly forty series, the two first
    // runs of the winner standing together at
    // those series and apart at the rest.
    // Fails under LL-1, the closing runs
    // standing at the first reigns at their
    // own seats. Fails under LL-3, the figure
    // standing at the first reign itself and
    // the count rising to the whole enrolment.
    // Fails under LL-7, the longest runs
    // standing at the first reigns at their
    // own seats. Passes under LL-2, LL-4,
    // LL-5, LL-6, and LL-8, the census reading
    // the first figure alone at the entry,
    // where the second figures, the classes,
    // and the sections stand outside the
    // count.
    let mut whole = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (_, first_strike, _) = match firstclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if first_strike == first_reign_of(series) {
                whole += 1;
            }
        }
    }
    assert_eq!(whole, 40);
}

#[test]
fn a_series_at_a_wins_target_of_one_stands_strike_longer() {
    // FC-12. The wins target one fixture, a
    // series of one decided race at a target
    // of one, its winner winning the one race
    // the record holds before the decision,
    // standing strike longer at a first strike
    // of one and a first stand of none, its
    // only decided race being the deciding
    // race. Fails under LL-5 alone, the
    // exchange classing the series stand
    // longer. Passes under LL-1 and LL-3, the
    // closing run and the first reign standing
    // at one as the first strike does. Passes
    // under LL-2 and LL-4, the last stand and
    // the first spell standing at none as the
    // first stand does. Passes under LL-6, no
    // section standing for a series in no
    // stand longer class under either form.
    // Passes under LL-7, the longest run
    // standing at one as the first strike
    // does. Passes under LL-8, the longest
    // stand standing at none, the loser
    // holding no race of the record.
    let dir = temp_dir("firstclash-fc12");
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
        firstclash_class(&championship.series[0]),
        Some((FirstclashClass::StrikeLonger, 1, 0))
    );
}

#[test]
fn a_series_holding_no_winner_takes_no_class_and_no_section() {
    // FC-13. The roster's characterization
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
    // DH-84 and DH-85 stands pinned in words.
    let dir = temp_dir("firstclash-fc13");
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
    assert_eq!(firstclash_class(&championship.series[0]), None);
    assert_eq!(
        firstclash_report(&championship),
        vec![
            "firstclash".to_string(),
            "firstclash, 1 series, 0 strike longer, 0 stand longer, 0 matched, 1 no winner"
                .to_string(),
        ]
    );
}

#[test]
fn a_championship_holding_no_series_stands_refused_at_the_load() {
    // FC-14. The empty report form pin. A
    // championship holding no series at all
    // stands refused at the load, the empty
    // series list drawing the one defect
    // field series holds no series files, so
    // no championship stands for a report to
    // stand over. The pin falls under no
    // mutation of the eight, no series
    // standing in the championship for any
    // mutation to read, and it stands in the
    // roster so the load boundary of DH-85
    // stands pinned in words.
    let dir = temp_dir("firstclash-fc14");
    write_json(&dir, "championship.json", &championship_json(vec![]));
    let (championship, defects) = load_championship_file(&dir.join("championship.json"));
    assert_eq!(championship, None);
    assert_eq!(
        defects,
        vec!["field series holds no series files".to_string()]
    );
}

#[test]
fn the_first_series_section_of_the_depths_championship_stands_in_the_family_form() {
    // FC-15. The depths section pin. The
    // section form over the constructed
    // depths championship, its first series'
    // section standing in full with its series
    // line, its models and target line, its
    // race lines over the decided races at the
    // record places the counting walk gives
    // them, its figure line at a first strike
    // of one and a first stand of two, and its
    // series winner line, its second series
    // standing in no section, the whole report
    // standing line for line as the golden
    // stands. Fails under LL-1, its first
    // series' closing run standing at three
    // against its first strike at one and
    // classing it matched, its section falling
    // away. Fails under LL-2, its last stand
    // of one standing as the second figure and
    // classing it matched, its section falling
    // away. Fails under LL-4, its first
    // spell of five standing as the second
    // figure and its figure line standing
    // apart there.
    // Fails under LL-5, the sections moving
    // between its series under the exchange.
    // Fails under LL-6, the sections standing
    // for the strike longer series, this
    // championship carrying none there and its
    // one section falling away.
    // Fails under LL-7, its first series'
    // longest run standing at three against
    // its first strike at one. Passes under
    // LL-3, its first reign standing at one as
    // its first strike does and the report
    // standing word for word. Passes under
    // LL-8, its longest stand standing at two
    // as its first stand does.
    let championship = load_example("constructed-depths.json");
    let expected: Vec<String> = [
        "firstclash",
        "series 1, the constructed depths drill one",
        "merlin-1 against saker-1, first to 4 wins",
        "race 1, depths drill one race one, saker-1 wins",
        "race 2, depths drill one race two, saker-1 wins",
        "race 3, depths drill one race three, merlin-1 wins",
        "race 4, depths drill one race four, saker-1 wins",
        "race 5, depths drill one race five, merlin-1 wins",
        "race 6, depths drill one race six, merlin-1 wins",
        "race 7, depths drill one race seven, merlin-1 wins",
        "first strike 1, first stand 2 over the decided record",
        "series winner, merlin-1, merlin-1 4 race wins, saker-1 3 race wins, 0 no results",
        "firstclash, 2 series, 0 strike longer, 1 stand longer, 1 matched, 0 no winner",
    ]
    .iter()
    .map(|line| line.to_string())
    .collect();
    assert_eq!(firstclash_report(&championship), expected);
    assert_eq!(
        firstclash_report(&championship).join("\n") + "\n",
        golden("constructed-depths-firstclash.txt")
    );
}

#[test]
fn the_strike_longer_stand_at_thirty_two_series() {
    // FC-16. The strike longer census of
    // DH-84 over the enrolled seventy seven
    // series, the series whose first strike
    // stands above their first stand standing
    // at exactly thirty two. Fails under LL-1,
    // LL-2, LL-3, LL-4, LL-5, LL-7, and LL-8,
    // the closing runs, the last stands, the
    // first reigns, the first spells, the
    // exchange, the longest runs, and the
    // longest stands classing the enrolment's
    // series apart from their firstclash
    // classes there. Passes under LL-6, the
    // census reading the classes alone, where
    // the sections stand outside the count.
    let mut strike_longer = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match firstclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == FirstclashClass::StrikeLonger {
                strike_longer += 1;
            }
        }
    }
    assert_eq!(strike_longer, 32);
}

#[test]
fn the_enrolled_championships_close_at_thirty_two_strike_longer_twelve_stand_longer_and_thirty_three_matched(
) {
    // FC-17. The aggregate closing over the
    // enrolled seventy seven series of the
    // thirty four championships, asserting
    // thirty two strike longer, twelve stand
    // longer, thirty three matched, and none
    // holding no winner, summed over the
    // closing line of each championship's
    // report. Fails under LL-1, LL-2, LL-3,
    // LL-4, LL-5, LL-7, and LL-8, the fields
    // of the enrolment moving under each.
    // Passes under LL-6, the closings standing
    // as before while their sections move.
    let mut totals = vec![0u64; 5];
    for championship in enrolled() {
        let report = firstclash_report(&championship);
        let counts = closing_counts(report.last().expect("a closing"));
        for (index, count) in counts.iter().enumerate() {
            totals[index] += count;
        }
    }
    assert_eq!(totals, vec![77, 32, 12, 33, 0]);
}

#[test]
fn the_surveys_stand_longer_section_spans_its_decided_races() {
    // FC-18. The span pin on the survey
    // championship's first series, the one
    // stand longer series of that
    // championship. Its section's race lines
    // stand numbered by the counting walk's
    // place among the decided races at the
    // record places one, three, four, five,
    // and six, the second race standing as a
    // no result, its place skipped inside the
    // span, and its figure line stands at a
    // first strike of one and a first stand of
    // two. Fails under LL-1, its closing run
    // standing as the first figure and the
    // series classing apart there. Fails under
    // LL-4, its first spell standing as the
    // second figure and its figure line
    // standing apart there. Fails under LL-5,
    // the series classing strike longer under
    // the exchange and its section falling
    // away. Fails under LL-6, the sections
    // standing for the strike longer series
    // and this series losing its section.
    // Fails under LL-7, its longest run
    // standing as the first figure and its
    // figure line standing apart there.
    // Passes under LL-2, its last stand
    // standing at two as its first stand does
    // and the section standing as before.
    // Passes under LL-3, its first reign
    // standing at one as its first strike
    // does. Passes under LL-8, its longest
    // stand standing at two as its first
    // stand does.
    let championship = load_example("survey-championship.json");
    let report = firstclash_report(&championship);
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
    assert!(report.contains(&"first strike 1, first stand 2 over the decided record".to_string()));
}

#[test]
fn the_matched_stand_at_thirty_three_series() {
    // FC-19. The matched census of DH-84 over
    // the enrolled seventy seven series, the
    // series whose two first runs stand equal
    // standing at exactly thirty three. Fails
    // under LL-1, LL-2, LL-4, LL-7, and LL-8,
    // the closing runs, the last stands, the
    // first spells, the longest runs, and the
    // longest stands standing at the first
    // figures at other series there. Passes
    // under LL-3, the first reigns standing at
    // the first spells at no further series
    // there. Passes under LL-5, matched
    // standing unchanged under the exchange.
    // Passes under LL-6, the census reading
    // the classes alone, where the sections
    // stand outside the count.
    let mut matched = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match firstclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == FirstclashClass::Matched {
                matched += 1;
            }
        }
    }
    assert_eq!(matched, 33);
}

#[test]
fn the_stand_longer_stand_at_twelve_series() {
    // FC-20. The stand longer census of DH-84
    // over the enrolled seventy seven series,
    // the series whose first stand stands
    // above their first strike standing at
    // exactly twelve. Fails under LL-1, LL-3,
    // LL-4, LL-5, LL-7, and LL-8, the closing
    // runs, the first reigns, the first
    // spells, the exchange, the longest runs,
    // and the longest stands classing the
    // enrolment's series apart there. Passes
    // under LL-2, the last stands classing the
    // same twelve series stand longer there.
    // Passes under LL-6, the census reading
    // the classes alone, where the sections
    // stand outside the count.
    let mut stand_longer = 0;
    for championship in enrolled() {
        for series in &championship.series {
            let (class, _, _) = match firstclash_class(series) {
                Some(triple) => triple,
                None => continue,
            };
            if class == FirstclashClass::StandLonger {
                stand_longer += 1;
            }
        }
    }
    assert_eq!(stand_longer, 12);
}
