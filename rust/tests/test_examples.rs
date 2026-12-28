//! Pins for the recorded example races and their golden
//! renderings, translated from the Python corpus.
//!
//! Each golden file holds the exact bytes the race command
//! prints for its recorded race, so a rendering drift anywhere
//! in the report or the funeral fails here. The Round 2
//! examples pin the race and closecall commands for the close
//! call races and the series command for the series files the
//! same way.

mod shared;

use deadheat::races::{close_call_report, funeral, load_race_file, race_report};
use deadheat::series::{load_series_file, series_report};
use shared::*;

const ROUND_2_RACES: [&str; 4] = [
    "close-call-decided",
    "close-call-abstained",
    "close-call-unadjudicated",
    "outside-band-adjudicated",
];

fn read_text(path: &std::path::Path) -> String {
    std::fs::read_to_string(path).expect("a text file")
}

fn run_ok(args: &[&str]) -> String {
    let (out, _, code) = run_cli(args);
    assert_eq!(code, 0, "{args:?}");
    out
}

#[test]
fn the_shadow_wins_example_matches_its_golden() {
    let source = examples().join("shadow-wins.json");
    let out = run_ok(&["race", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("shadow-wins.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("verdict, shadow-1 wins"));
}

#[test]
fn the_neither_green_example_matches_its_golden() {
    let source = examples().join("neither-green.json");
    let out = run_ok(&["race", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("neither-green.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("verdict, no winner"));
}

#[test]
fn the_goldens_equal_the_module_renderings() {
    for name in ["shadow-wins", "neither-green"] {
        let (race, defects) = load_race_file(&examples().join(format!("{name}.json")));
        assert_eq!(defects, Vec::<String>::new());
        let race = race.expect("a race");
        let mut lines = race_report(&race);
        lines.extend(funeral(&race));
        let rendered = lines.join("\n") + "\n";
        let golden = read_text(&examples().join(format!("{name}.txt")));
        assert_eq!(rendered, golden);
    }
}

#[test]
fn the_round_2_race_examples_match_their_goldens() {
    for name in ROUND_2_RACES {
        let source = examples().join(format!("{name}.json"));
        let out = run_ok(&["race", source.to_str().expect("utf8")]);
        let golden = read_text(&examples().join(format!("{name}.txt")));
        assert_eq!(out, golden, "{name}");
    }
}

#[test]
fn the_round_2_closecall_examples_match_their_goldens() {
    for name in ROUND_2_RACES {
        let source = examples().join(format!("{name}.json"));
        let out = run_ok(&["closecall", source.to_str().expect("utf8")]);
        let golden = read_text(&examples().join(format!("{name}-closecall.txt")));
        assert_eq!(out, golden, "{name}");
    }
}

#[test]
fn the_round_2_goldens_equal_the_module_renderings() {
    for name in ROUND_2_RACES {
        let (race, defects) = load_race_file(&examples().join(format!("{name}.json")));
        assert_eq!(defects, Vec::<String>::new());
        let race = race.expect("a race");
        let mut lines = race_report(&race);
        lines.extend(funeral(&race));
        let rendered = lines.join("\n") + "\n";
        let golden = read_text(&examples().join(format!("{name}.txt")));
        assert_eq!(rendered, golden, "{name}");
        let rendered = close_call_report(&race).join("\n") + "\n";
        let golden = read_text(&examples().join(format!("{name}-closecall.txt")));
        assert_eq!(rendered, golden, "{name}");
    }
}

#[test]
fn the_series_examples_match_their_goldens() {
    for name in ["series-decided", "series-unfinished"] {
        let source = examples().join(format!("{name}.json"));
        let out = run_ok(&["series", source.to_str().expect("utf8")]);
        let golden = read_text(&examples().join(format!("{name}.txt")));
        assert_eq!(out, golden, "{name}");
        let (series, defects) = load_series_file(&source);
        assert_eq!(defects, Vec::<String>::new());
        let rendered = series_report(&series.expect("a series")).join("\n") + "\n";
        assert_eq!(rendered, golden, "{name}");
    }
}

fn pilot_races() -> Vec<String> {
    (1..=10).map(|index| format!("race-{index:02}")).collect()
}

#[test]
fn the_pilot_records_match_their_closecall_goldens() {
    let pilot = examples().join("pilot");
    for name in pilot_races() {
        for route in ["jev", "openai"] {
            let source = pilot.join("records").join(format!("{name}-{route}.json"));
            let out = run_ok(&["closecall", source.to_str().expect("utf8")]);
            let golden = read_text(
                &pilot
                    .join("records")
                    .join(format!("{name}-{route}-closecall.txt")),
            );
            assert_eq!(out, golden, "{name} {route}");
            let (race, defects) = load_race_file(&source);
            assert_eq!(defects, Vec::<String>::new());
            let rendered = close_call_report(&race.expect("a race")).join("\n") + "\n";
            assert_eq!(rendered, golden, "{name} {route}");
        }
    }
}

#[test]
fn the_pilot_series_matches_its_golden() {
    let source = examples().join("pilot-series.json");
    let out = run_ok(&["series", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("pilot-series.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series winner, prime-1"));
}

#[test]
fn the_panel_records_match_their_closecall_goldens() {
    let panel = examples().join("panel");
    for name in pilot_races() {
        let source = panel.join("records").join(format!("{name}.json"));
        let out = run_ok(&["closecall", source.to_str().expect("utf8")]);
        let golden = read_text(&panel.join("records").join(format!("{name}-closecall.txt")));
        assert_eq!(out, golden, "{name}");
        let (race, defects) = load_race_file(&source);
        assert_eq!(defects, Vec::<String>::new());
        let rendered = close_call_report(&race.expect("a race")).join("\n") + "\n";
        assert_eq!(rendered, golden, "{name}");
        assert!(golden.contains("panel,"), "{name}");
    }
}

#[test]
fn the_handicapped_example_matches_its_goldens() {
    let source = examples().join("handicapped.json");
    let out = run_ok(&["race", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("handicapped.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("verdict, shadow-1 wins"));
    assert!(out.contains("adjustment -30 seconds, adjusted finish 90 seconds"));
    let out = run_ok(&["closecall", source.to_str().expect("utf8")]);
    let closecall_golden = read_text(&examples().join("handicapped-closecall.txt"));
    assert_eq!(out, closecall_golden);
    let (race, defects) = load_race_file(&source);
    assert_eq!(defects, Vec::<String>::new());
    let race = race.expect("a race");
    let mut lines = race_report(&race);
    lines.extend(funeral(&race));
    assert_eq!(lines.join("\n") + "\n", golden);
    assert_eq!(close_call_report(&race).join("\n") + "\n", closecall_golden);
}

#[test]
fn the_handicap_series_matches_its_golden() {
    let source = examples().join("handicap-series.json");
    let out = run_ok(&["series", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("handicap-series.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("race 2, balance the ledger import, shadow-1 wins"));
    assert!(out.trim_end().ends_with("series winner, shadow-1"));
    let (series, defects) = load_series_file(&source);
    assert_eq!(defects, Vec::<String>::new());
    let rendered = series_report(&series.expect("a series")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_flip_example_matches_its_golden() {
    let source = examples().join("handicap-series.json");
    let out = run_ok(&["flip", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("handicap-series-flip.txt"));
    assert_eq!(out, golden);
    assert!(out.contains(
        "race 2, balance the ledger import, scratch prime-1, adjusted shadow-1, flipped"
    ));
    assert!(out
        .trim_end()
        .ends_with("flips, 3 races, 1 flipped, 2 held, 0 no results"));
    let (series, defects) = load_series_file(&source);
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::flips::flip_report(&series.expect("a series")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_championship_example_matches_its_golden() {
    let source = examples().join("championship.json");
    let out = run_ok(&["championship", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("aggregate margin 45.25 seconds"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::championship::championship_report(&championship.expect("a championship"))
            .join("\n")
            + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_totals_example_matches_its_golden() {
    let source = examples().join("championship.json");
    let out = run_ok(&["totals", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-totals.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("prime-1, 14 races, 6 wins, 1 losses, 7 no results, 1017000 tokens"));
    assert!(out
        .trim_end()
        .ends_with("totals, 2 series, 14 races, 2 models"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::totals::totals_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_pairing_example_matches_its_golden() {
    let source = examples().join("championship.json");
    let out = run_ok(&["pairing", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-pairings.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("pairing, prime-1, against, shadow-1"));
    assert!(out
        .trim_end()
        .ends_with("pairings, 1 pairings, 2 series, 14 races"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::pairings::pairing_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_comeback_example_matches_its_golden() {
    // The standing championship holds no series won from
    // behind, both of its series standing won from the
    // front, so the golden is the empty form of DH-22, the
    // head line and the closing counts and no section.
    let source = examples().join("championship.json");
    let out = run_ok(&["comeback", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-comebacks.txt"));
    assert_eq!(out, golden);
    assert_eq!(
        out,
        "comebacks\ncomebacks, 2 series, 0 from behind, 2 from the front\n"
    );
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::comebacks::comeback_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_comeback_example_matches_its_golden() {
    // The constructed championship of DH-22, labelled as
    // constructed in its file names and its task text and
    // never presented as recorded. Its one series stands
    // won from behind, so the golden carries the section
    // form, and its fourth race stands beyond the decision
    // and is named nowhere in the reading.
    let source = examples().join("constructed-comeback.json");
    let out = run_ok(&["comeback", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-comeback-comebacks.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed comeback drill"));
    assert!(out.contains("first decided race, race 1, alpha-1 lost to beta-1"));
    assert!(!out.contains("race four"));
    assert!(out
        .trim_end()
        .ends_with("comebacks, 1 series, 1 from behind, 0 from the front"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-comeback.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::comebacks::comeback_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_distance_example_matches_its_golden() {
    // The standing championship holds no series standing
    // the distance, the pilot series standing in between
    // and the panel series standing without reply, so the
    // golden is the empty form of DH-24, the head line and
    // the closing counts and no section.
    let source = examples().join("championship.json");
    let out = run_ok(&["distance", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-distance.txt"));
    assert_eq!(out, golden);
    assert_eq!(
        out,
        "distance\ndistance, 2 series, 0 the distance, 1 without reply, 1 in between, 0 no winner\n"
    );
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::distances::distance_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_distance_example_matches_its_golden() {
    // The constructed championship of DH-24, labelled as
    // constructed in its file names and its task text and
    // never presented as recorded. Its first series stands
    // the distance, so the golden carries the section form,
    // its second series stands without reply, and the sixth
    // race of the first series and the fourth race of the
    // second stand beyond their decisions and are named
    // nowhere in the reading.
    let source = examples().join("constructed-distance.json");
    let out = run_ok(&["distance", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-distance-distance.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed distance drill"));
    assert!(out.contains("series winner, alpha-1, alpha-1 3 race wins, beta-1 2 race wins"));
    assert!(!out.contains("distance drill race six"));
    assert!(!out.contains("reply drill race four"));
    assert!(out.trim_end().ends_with(
        "distance, 2 series, 1 the distance, 1 without reply, 0 in between, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-distance.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::distances::distance_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_panel_series_matches_its_golden() {
    let source = examples().join("panel-series.json");
    let out = run_ok(&["series", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("panel-series.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("race 5, name the worker pool, prime-1 wins"));
    assert!(out.contains("race 6, draft the migration note, beyond the decision"));
    assert!(out.trim_end().ends_with("series winner, prime-1"));
    let (series, defects) = load_series_file(&source);
    assert_eq!(defects, Vec::<String>::new());
    let rendered = series_report(&series.expect("a series")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_rally_example_matches_its_golden() {
    // The standing championship holds no rally series, both
    // of its series standing wire to wire under DH-25, so
    // the golden is the empty form of DH-26, the head line
    // and the closing counts and no section.
    let source = examples().join("championship.json");
    let out = run_ok(&["rally", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-rally.txt"));
    assert_eq!(out, golden);
    assert_eq!(
        out,
        "rally\nrally, 2 series, 0 rally, 2 wire to wire, 0 no winner\n"
    );
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::rallies::rally_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_rally_example_matches_its_golden() {
    // The constructed championship of DH-26, labelled as
    // constructed in its file names and its task text and
    // never presented as recorded. Its one series stands a
    // rally, its winner standing behind by two race wins at
    // the deepest, so the golden carries the section form,
    // and its ninth race stands beyond the decision and is
    // named nowhere in the reading.
    let source = examples().join("constructed-rally.json");
    let out = run_ok(&["rally", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-rally-rally.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed rally drill"));
    assert!(out.contains("stood behind by 2 race wins at the deepest"));
    assert!(!out.contains("rally drill race nine"));
    assert!(out
        .trim_end()
        .ends_with("rally, 1 series, 1 rally, 0 wire to wire, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-rally.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::rallies::rally_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_deadlock_example_matches_its_golden() {
    // E-1 of the Round 13 enrolment. The standing
    // championship holds no deadlocked series, both of its
    // series standing clear under DH-29, so the golden is
    // the empty form of DH-30, the head line and the
    // closing counts and no section.
    let source = examples().join("championship.json");
    let out = run_ok(&["deadlock", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-deadlock.txt"));
    assert_eq!(out, golden);
    assert_eq!(
        out,
        "deadlock\ndeadlock, 2 series, 0 deadlocked, 2 clear, 0 no winner\n"
    );
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::deadlocks::deadlock_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_survey_championship_deadlock_matches_its_golden() {
    // E-2. The survey championship under the deadlock
    // command, in the section form it falls out in, pinned
    // at the CLI and at the library surface both.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["deadlock", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-deadlock.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::deadlocks::deadlock_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_deadlock_example_matches_its_golden() {
    // E-3. The constructed championship of DH-30, labelled
    // as constructed in its file names and its task text
    // and never presented as recorded. Its one series
    // stands deadlocked, its winner never standing behind,
    // so the golden carries the section form, and its
    // fifth race stands beyond the decision and is named
    // nowhere in the reading.
    let source = examples().join("constructed-deadlock.json");
    let out = run_ok(&["deadlock", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-deadlock-deadlock.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed deadlock drill"));
    assert!(out.contains("stood level after 1 of its decided races"));
    assert!(!out.contains("deadlock drill race five"));
    assert!(out
        .trim_end()
        .ends_with("deadlock, 1 series, 1 deadlocked, 0 clear, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-deadlock.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::deadlocks::deadlock_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_deadlock_example_under_rally_matches_its_golden() {
    // E-4. The same constructed file under the rally
    // command, the empty form, so the distinction between
    // the two readings stands pinned over shipped data
    // byte for byte against the pin above.
    let source = examples().join("constructed-deadlock.json");
    let out = run_ok(&["rally", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-deadlock-rally.txt"));
    assert_eq!(out, golden);
    assert_eq!(
        out,
        "rally\nrally, 1 series, 0 rally, 1 wire to wire, 0 no winner\n"
    );
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-deadlock.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::rallies::rally_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_goldens() {
    // E-5. The league championship of DH-31, drawn at
    // realistic shapes and labelled as constructed in its
    // file names and its task texts. Every championship
    // reading over it is pinned byte for byte against the
    // golden the real command produced, at the CLI and at
    // the library surface both.
    let source = examples().join("league-championship.json");
    let source_arg = source.to_str().expect("utf8");
    let (championship, defects) = deadheat::championship::load_championship_file(&source);
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let readings: Vec<(&str, String, &str)> = vec![
        (
            "championship",
            deadheat::championship::championship_report(&championship).join("\n") + "\n",
            "league-championship.txt",
        ),
        (
            "totals",
            deadheat::totals::totals_report(&championship).join("\n") + "\n",
            "league-championship-totals.txt",
        ),
        (
            "pairing",
            deadheat::pairings::pairing_report(&championship).join("\n") + "\n",
            "league-championship-pairings.txt",
        ),
        (
            "comeback",
            deadheat::comebacks::comeback_report(&championship).join("\n") + "\n",
            "league-championship-comebacks.txt",
        ),
        (
            "distance",
            deadheat::distances::distance_report(&championship).join("\n") + "\n",
            "league-championship-distance.txt",
        ),
        (
            "rally",
            deadheat::rallies::rally_report(&championship).join("\n") + "\n",
            "league-championship-rally.txt",
        ),
        (
            "deadlock",
            deadheat::deadlocks::deadlock_report(&championship).join("\n") + "\n",
            "league-championship-deadlock.txt",
        ),
    ];
    for (command, rendered, golden_name) in readings {
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(run_ok(&[command, source_arg]), golden, "{command} cli");
        assert_eq!(rendered, golden, "{command} library");
    }
}

#[test]
fn the_league_series_match_their_goldens() {
    // E-5 continued. One series rendering per league
    // series, pinned byte for byte the same way, the ten
    // goldens completing the seventeen of DH-31 with the
    // seven championship renderings above.
    for name in [
        "league-series-apex-bolt",
        "league-series-apex-crest",
        "league-series-apex-drift",
        "league-series-apex-ember",
        "league-series-bolt-crest",
        "league-series-bolt-drift",
        "league-series-bolt-ember",
        "league-series-crest-drift",
        "league-series-crest-ember",
        "league-series-drift-ember",
    ] {
        let source = examples().join(format!("{name}.json"));
        let out = run_ok(&["series", source.to_str().expect("utf8")]);
        let golden = read_text(&examples().join(format!("{name}.txt")));
        assert_eq!(out, golden, "{name}");
    }
}

#[test]
fn the_survey_championship_matches_its_goldens() {
    // The survey championship of DH-28, drawn at realistic
    // shapes and labelled as constructed in its file names
    // and its task texts. Every championship reading over
    // it is pinned byte for byte against the golden the
    // real command produced, at the CLI and at the library
    // surface both.
    let source = examples().join("survey-championship.json");
    let source_arg = source.to_str().expect("utf8");
    let (championship, defects) = deadheat::championship::load_championship_file(&source);
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let readings: Vec<(&str, String, &str)> = vec![
        (
            "championship",
            deadheat::championship::championship_report(&championship).join("\n") + "\n",
            "survey-championship.txt",
        ),
        (
            "totals",
            deadheat::totals::totals_report(&championship).join("\n") + "\n",
            "survey-championship-totals.txt",
        ),
        (
            "pairing",
            deadheat::pairings::pairing_report(&championship).join("\n") + "\n",
            "survey-championship-pairings.txt",
        ),
        (
            "comeback",
            deadheat::comebacks::comeback_report(&championship).join("\n") + "\n",
            "survey-championship-comebacks.txt",
        ),
        (
            "distance",
            deadheat::distances::distance_report(&championship).join("\n") + "\n",
            "survey-championship-distance.txt",
        ),
        (
            "rally",
            deadheat::rallies::rally_report(&championship).join("\n") + "\n",
            "survey-championship-rally.txt",
        ),
    ];
    for (command, rendered, golden_name) in readings {
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(run_ok(&[command, source_arg]), golden, "{command} cli");
        assert_eq!(rendered, golden, "{command} library");
    }
}

#[test]
fn the_survey_series_match_their_goldens() {
    // One series rendering per survey series, pinned byte
    // for byte the same way.
    for name in [
        "survey-series-apex-bolt",
        "survey-series-apex-crest",
        "survey-series-apex-drift",
        "survey-series-bolt-crest",
        "survey-series-bolt-drift",
        "survey-series-crest-drift",
    ] {
        let source = examples().join(format!("{name}.json"));
        let out = run_ok(&["series", source.to_str().expect("utf8")]);
        let golden = read_text(&examples().join(format!("{name}.txt")));
        assert_eq!(out, golden, "{name} cli");
        let (series, defects) = load_series_file(&source);
        assert_eq!(defects, Vec::<String>::new());
        let rendered = series_report(&series.expect("a series")).join("\n") + "\n";
        assert_eq!(rendered, golden, "{name} library");
    }
}

#[test]
fn the_streak_example_matches_its_golden() {
    // E-1 of the Round 14 enrolment. The standing
    // championship holds both of its series strung under
    // DH-32, so the golden is the section form of DH-33,
    // the first classification golden over this fixture
    // carrying a section for each of its series.
    let source = examples().join("championship.json");
    let out = run_ok(&["streak", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-streak.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("longest run of 2 consecutive decided race wins"));
    assert!(out.contains("longest run of 3 consecutive decided race wins"));
    assert!(out
        .trim_end()
        .ends_with("streak, 2 series, 2 strung, 0 single, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::streaks::streak_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_survey_championship_streak_matches_its_golden() {
    // E-2. The survey championship under the streak
    // command, in the section form it falls out in, pinned
    // at the CLI and at the library surface both.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["streak", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-streak.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::streaks::streak_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_streak_matches_its_golden() {
    // E-3. The league championship under the streak
    // command, nine of its series standing strung and one
    // standing single, pinned at the CLI and at the
    // library surface both.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["streak", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-streak.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::streaks::streak_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_streak_example_matches_its_golden() {
    // E-4. The constructed championship of DH-33, labelled
    // as constructed in its file names and its task texts
    // and never presented as recorded. Its first series
    // stands strung while standing in the unmarked class
    // of every sibling reading, so the golden carries its
    // section alone, and its fifth race stands beyond the
    // decision and is named nowhere in the reading.
    let source = examples().join("constructed-streak.json");
    let out = run_ok(&["streak", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-streak-streak.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed streak drill one"));
    assert!(out.contains("longest run of 2 consecutive decided race wins"));
    assert!(!out.contains("series 2,"));
    assert!(!out.contains("streak drill one race five"));
    assert!(out
        .trim_end()
        .ends_with("streak, 2 series, 1 strung, 1 single, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-streak.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::streaks::streak_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_streak_example_under_distance_and_deadlock_matches_its_goldens() {
    // E-5. The same constructed file under the distance
    // and deadlock commands, the second series standing
    // the distance and deadlocked in its section alone
    // under each, so the distinction between the readings
    // stands pinned over shipped data byte for byte
    // against the pin above.
    let source = examples().join("constructed-streak.json");
    let source_arg = source.to_str().expect("utf8");
    let out = run_ok(&["distance", source_arg]);
    let golden = read_text(&examples().join("constructed-streak-distance.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["deadlock", source_arg]);
    let golden = read_text(&examples().join("constructed-streak-deadlock.txt"));
    assert_eq!(out, golden);
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-streak.json"));
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let rendered = deadheat::distances::distance_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-streak-distance.txt"))
    );
    let rendered = deadheat::deadlocks::deadlock_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-streak-deadlock.txt"))
    );
}

#[test]
fn the_constructed_streak_example_under_rally_and_comeback_matches_its_goldens() {
    // E-6. The same constructed file under the rally and
    // comeback commands, the empty form under each,
    // neither winner ever standing behind and each winner
    // having won its first decided race.
    let source = examples().join("constructed-streak.json");
    let source_arg = source.to_str().expect("utf8");
    let out = run_ok(&["rally", source_arg]);
    let golden = read_text(&examples().join("constructed-streak-rally.txt"));
    assert_eq!(out, golden);
    assert_eq!(
        out,
        "rally\nrally, 2 series, 0 rally, 2 wire to wire, 0 no winner\n"
    );
    let out = run_ok(&["comeback", source_arg]);
    let golden = read_text(&examples().join("constructed-streak-comebacks.txt"));
    assert_eq!(out, golden);
    assert_eq!(
        out,
        "comebacks\ncomebacks, 2 series, 0 from behind, 2 from the front\n"
    );
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-streak.json"));
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let rendered = deadheat::rallies::rally_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-streak-rally.txt"))
    );
    let rendered = deadheat::comebacks::comeback_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-streak-comebacks.txt"))
    );
}

#[test]
fn the_cluster_example_matches_its_golden() {
    // E-1 of the Round 15 enrolment. The standing
    // championship holds neither of its series clustered
    // under DH-34, so the golden is the empty form of
    // DH-35, the two-line report standing exact.
    let source = examples().join("championship.json");
    let out = run_ok(&["cluster", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-cluster.txt"));
    assert_eq!(out, golden);
    assert_eq!(
        out,
        "cluster\ncluster, 2 series, 0 clustered, 2 scattered, 0 no winner\n"
    );
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::clusters::cluster_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_survey_championship_cluster_matches_its_golden() {
    // E-2. The survey championship under the cluster
    // command, in the section form it falls out in, pinned
    // at the CLI and at the library surface both.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["cluster", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-cluster.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::clusters::cluster_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_cluster_matches_its_golden() {
    // E-3. The league championship under the cluster
    // command, three of its series standing clustered and
    // seven standing scattered, pinned at the CLI and at
    // the library surface both.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["cluster", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-cluster.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::clusters::cluster_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_cluster_example_matches_its_golden() {
    // E-4. The constructed championship of DH-35, labelled
    // as constructed in its file names and its task texts
    // and never presented as recorded. Its first series
    // stands clustered while standing in the unmarked
    // class of every sibling reading, so the golden
    // carries its section alone, and its eighth race
    // stands beyond the decision and is named nowhere in
    // the reading.
    let source = examples().join("constructed-cluster.json");
    let out = run_ok(&["cluster", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-cluster-cluster.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed cluster drill one"));
    assert!(out.contains("longest run against 2 consecutive decided race wins"));
    assert!(!out.contains("series 2,"));
    assert!(!out.contains("cluster drill one race eight"));
    assert!(out
        .trim_end()
        .ends_with("cluster, 2 series, 1 clustered, 1 scattered, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-cluster.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::clusters::cluster_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_cluster_example_under_deadlock_streak_and_distance_matches_its_goldens() {
    // E-5. The same constructed file under the deadlock,
    // streak, and distance commands, the second series
    // standing deadlocked and the distance in its section
    // alone under each of those and the first series
    // standing strung in its section alone under the
    // streak command, so the distinction between the
    // readings stands pinned over shipped data byte for
    // byte against the pin above.
    let source = examples().join("constructed-cluster.json");
    let source_arg = source.to_str().expect("utf8");
    let out = run_ok(&["deadlock", source_arg]);
    let golden = read_text(&examples().join("constructed-cluster-deadlock.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["streak", source_arg]);
    let golden = read_text(&examples().join("constructed-cluster-streak.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["distance", source_arg]);
    let golden = read_text(&examples().join("constructed-cluster-distance.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-cluster.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let rendered = deadheat::deadlocks::deadlock_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-cluster-deadlock.txt"))
    );
    let rendered = deadheat::streaks::streak_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-cluster-streak.txt"))
    );
    let rendered = deadheat::distances::distance_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-cluster-distance.txt"))
    );
}

#[test]
fn the_constructed_cluster_example_under_rally_and_comeback_matches_its_goldens() {
    // E-6. The same constructed file under the rally and
    // comeback commands, the empty form under each,
    // neither winner ever standing behind and each winner
    // having won its first decided race.
    let source = examples().join("constructed-cluster.json");
    let source_arg = source.to_str().expect("utf8");
    let out = run_ok(&["rally", source_arg]);
    let golden = read_text(&examples().join("constructed-cluster-rally.txt"));
    assert_eq!(out, golden);
    assert_eq!(
        out,
        "rally\nrally, 2 series, 0 rally, 2 wire to wire, 0 no winner\n"
    );
    let out = run_ok(&["comeback", source_arg]);
    let golden = read_text(&examples().join("constructed-cluster-comebacks.txt"));
    assert_eq!(out, golden);
    assert_eq!(
        out,
        "comebacks\ncomebacks, 2 series, 0 from behind, 2 from the front\n"
    );
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-cluster.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let rendered = deadheat::rallies::rally_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-cluster-rally.txt"))
    );
    let rendered = deadheat::comebacks::comeback_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-cluster-comebacks.txt"))
    );
}

#[test]
fn the_closing_example_matches_its_golden() {
    // E-1 of the Round 16 enrolment. The standing
    // championship under the closing command, the panel
    // series standing in a run in its section alone at a
    // figure of three and the pilot standing alone, so
    // the golden carries one section, pinned at the CLI
    // and at the library surface both.
    let source = examples().join("championship.json");
    let out = run_ok(&["closing", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-closing.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 2, the recorded close call panel"));
    assert!(!out.contains("series 1,"));
    assert!(out
        .trim_end()
        .ends_with("closing, 2 series, 1 in a run, 1 alone, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::closings::closing_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_survey_championship_closing_matches_its_golden() {
    // E-2. The survey championship under the closing
    // command, four of its series standing in a run and
    // two standing alone, pinned at the CLI and at the
    // library surface both.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["closing", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-closing.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::closings::closing_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_closing_matches_its_golden() {
    // E-3. The league championship under the closing
    // command, six of its series standing in a run and
    // four standing alone, pinned at the CLI and at the
    // library surface both. The golden also fails under
    // M-B: the bolt-ember counted record ends winner, no
    // result, winner inside its closing span, so read
    // over the counted races its closing run reads one
    // against the section's three and the closing reads
    // 5 in a run, 5 alone. The remaining goldens of this
    // enrolment pass under M-B by design, no counted
    // suffix of any of their series breaking on a no
    // result inside its closing span except as K-1 and
    // K-2 already name.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["closing", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-closing.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::closings::closing_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_closing_example_matches_its_golden() {
    // E-4. The constructed championship of DH-37, labelled
    // as constructed in its file names and its task texts
    // and never presented as recorded. Its first series
    // stands alone with a closing run of one while
    // standing strung at a longest run of two, and its
    // second stands in a run, so the golden carries the
    // second series' section alone, and its first series'
    // fifth race stands beyond the decision and is named
    // nowhere in the reading.
    let source = examples().join("constructed-closing.json");
    let out = run_ok(&["closing", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-closing-closing.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 2, the constructed closing drill two"));
    assert!(out.contains("closing run of 2 consecutive decided race wins"));
    assert!(!out.contains("series 1,"));
    assert!(!out.contains("closing drill one race five"));
    assert!(out
        .trim_end()
        .ends_with("closing, 2 series, 1 in a run, 1 alone, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-closing.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::closings::closing_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_closing_example_under_streak_rally_deadlock_distance_and_comeback_matches_its_goldens(
) {
    // E-5. The same constructed file under the streak,
    // rally, deadlock, distance, and comeback commands,
    // the five section-carrying sibling goldens: both
    // series standing strung under the streak command,
    // and the second series standing a rally and
    // deadlocked in its section alone under those two,
    // and standing the distance and from behind in its
    // section alone under the distance and comeback
    // commands, so the round's parting stands pinned
    // over shipped data byte for byte against the pin
    // above.
    let source = examples().join("constructed-closing.json");
    let source_arg = source.to_str().expect("utf8");
    let out = run_ok(&["streak", source_arg]);
    let golden = read_text(&examples().join("constructed-closing-streak.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["rally", source_arg]);
    let golden = read_text(&examples().join("constructed-closing-rally.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["deadlock", source_arg]);
    let golden = read_text(&examples().join("constructed-closing-deadlock.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["distance", source_arg]);
    let golden = read_text(&examples().join("constructed-closing-distance.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["comeback", source_arg]);
    let golden = read_text(&examples().join("constructed-closing-comebacks.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-closing.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let rendered = deadheat::streaks::streak_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-closing-streak.txt"))
    );
    let rendered = deadheat::rallies::rally_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-closing-rally.txt"))
    );
    let rendered = deadheat::deadlocks::deadlock_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-closing-deadlock.txt"))
    );
    let rendered = deadheat::distances::distance_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-closing-distance.txt"))
    );
    let rendered = deadheat::comebacks::comeback_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-closing-comebacks.txt"))
    );
}

#[test]
fn the_constructed_closing_example_under_cluster_matches_its_golden() {
    // E-6. The same constructed file under the cluster
    // command, the one empty-form sibling golden: both
    // series stand scattered there, so the report
    // carries no section and closes in its closing
    // line alone.
    let source = examples().join("constructed-closing.json");
    let source_arg = source.to_str().expect("utf8");
    let out = run_ok(&["cluster", source_arg]);
    let golden = read_text(&examples().join("constructed-closing-cluster.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-closing.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let rendered = deadheat::clusters::cluster_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-closing-cluster.txt"))
    );
}

#[test]
fn the_opening_example_matches_its_golden() {
    // E-1 of the Round 17 enrolment. The standing
    // championship under the opening command, both of its
    // series standing in a run, the pilot at a figure of
    // two and the panel at three, so the golden carries
    // two sections in championship order, pinned at the
    // CLI and at the library surface both.
    let source = examples().join("championship.json");
    let out = run_ok(&["opening", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-opening.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the recorded close call pilot"));
    assert!(out.contains("series 2, the recorded close call panel"));
    assert!(out
        .trim_end()
        .ends_with("opening, 2 series, 2 in a run, 0 alone, 0 from behind, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::openings::opening_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_survey_championship_opening_matches_its_golden() {
    // E-2. The survey championship under the opening
    // command, one of its series standing in a run, three
    // standing alone, and two standing from behind,
    // pinned at the CLI and at the library surface both.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["opening", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-opening.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::openings::opening_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_opening_matches_its_golden() {
    // E-3. The league championship under the opening
    // command, three of its series standing in a run,
    // three standing alone, and four standing from
    // behind, pinned at the CLI and at the library
    // surface both. The golden also fails under M-B: the
    // crest-drift series' counted record opens on a no
    // result, so its opening run reads none against the
    // golden's one, the series moving from alone to from
    // behind and the league closing line moving as K-14
    // names, 3 in a run, 3 alone, 4 from behind reading 3
    // in a run, 2 alone, 5 from behind over the league's
    // opening figures. Of this enrolment's other opening
    // goldens, E-1 fails under M-B as K-1 states and E-2
    // and E-4 pass under M-B by design, no no result
    // standing inside any other enrolled opening span
    // except as K-1 names for the standing championship;
    // E-5 and E-6 render the sibling readings, which M-B
    // does not touch.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["opening", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-opening.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::openings::opening_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_opening_example_matches_its_golden() {
    // E-4. The constructed championship of DH-39, labelled
    // as constructed in its file names and its task texts
    // and never presented as recorded. Its first series
    // stands in a run with an opening run of two while
    // standing alone under DH-36, and its second stands
    // from behind, so the golden carries the first
    // series' section alone.
    let source = examples().join("constructed-opening.json");
    let out = run_ok(&["opening", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-opening-opening.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed opening drill one"));
    assert!(out.contains("opening run of 2 consecutive decided race wins"));
    assert!(!out.contains("series 2,"));
    assert!(out
        .trim_end()
        .ends_with("opening, 2 series, 1 in a run, 0 alone, 1 from behind, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-opening.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::openings::opening_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_opening_example_under_streak_rally_deadlock_distance_comeback_and_closing_matches_its_goldens(
) {
    // E-5. The same constructed file under the streak,
    // rally, deadlock, distance, comeback, and closing
    // commands, the six section-carrying sibling goldens:
    // both series standing strung under the streak
    // command, and the second series standing a rally and
    // deadlocked in its section alone under those two,
    // and standing the distance and from behind in its
    // section alone under the distance and comeback
    // commands, and standing in a run in its section
    // alone under the closing command, so the round's
    // parting stands pinned over shipped data byte for
    // byte against the pin above.
    let source = examples().join("constructed-opening.json");
    let source_arg = source.to_str().expect("utf8");
    let out = run_ok(&["streak", source_arg]);
    let golden = read_text(&examples().join("constructed-opening-streak.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["rally", source_arg]);
    let golden = read_text(&examples().join("constructed-opening-rally.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["deadlock", source_arg]);
    let golden = read_text(&examples().join("constructed-opening-deadlock.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["distance", source_arg]);
    let golden = read_text(&examples().join("constructed-opening-distance.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["comeback", source_arg]);
    let golden = read_text(&examples().join("constructed-opening-comebacks.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["closing", source_arg]);
    let golden = read_text(&examples().join("constructed-opening-closing.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-opening.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let rendered = deadheat::streaks::streak_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-opening-streak.txt"))
    );
    let rendered = deadheat::rallies::rally_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-opening-rally.txt"))
    );
    let rendered = deadheat::deadlocks::deadlock_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-opening-deadlock.txt"))
    );
    let rendered = deadheat::distances::distance_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-opening-distance.txt"))
    );
    let rendered = deadheat::comebacks::comeback_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-opening-comebacks.txt"))
    );
    let rendered = deadheat::closings::closing_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-opening-closing.txt"))
    );
}

#[test]
fn the_constructed_opening_example_under_cluster_matches_its_golden() {
    // E-6. The same constructed file under the cluster
    // command, the one empty-form sibling golden: both
    // series stand scattered there, so the report
    // carries no section and closes in its closing
    // line alone.
    let source = examples().join("constructed-opening.json");
    let source_arg = source.to_str().expect("utf8");
    let out = run_ok(&["cluster", source_arg]);
    let golden = read_text(&examples().join("constructed-opening-cluster.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-opening.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let rendered = deadheat::clusters::cluster_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-opening-cluster.txt"))
    );
}

#[test]
fn the_turns_example_matches_its_golden() {
    // E-1 of the Round 19 enrolment. The standing
    // championship under the turns command, the pilot
    // series standing turned at a figure of two and
    // the panel series standing steady, so the golden
    // carries the pilot's section alone, pinned at the
    // CLI and at the library surface both. It fails
    // under M-B as executed, as K-1 states in its
    // restated posture, the design note's narrative
    // standing superseded by execution. The pilot's
    // counted record stands at nine counted races with
    // five no results, its decided races standing at
    // races 1, 5, 7, and 9, no two decided races
    // standing adjacent among the counted races, so
    // the counted figure stands at none and the pilot's
    // section vanishes under M-B, the mutant closing
    // "turns, 2 series, 0 turned, 2 steady, 0 no
    // winner". M-B is caught by K-1, K-2, K-13, K-15,
    // E-1, E-2, and E-3.
    let source = examples().join("championship.json");
    let out = run_ok(&["turns", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-turns.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the recorded close call pilot"));
    assert!(out.contains("changes of hand 2 over the decided record"));
    assert!(!out.contains("series 2,"));
    assert!(out
        .trim_end()
        .ends_with("turns, 2 series, 1 turned, 1 steady, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::turns::turns_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_survey_championship_turns_matches_its_golden() {
    // E-2. The survey championship under the turns
    // command, five of its series standing turned and
    // the crest-drift series standing steady, pinned
    // at the CLI and at the library surface both. It
    // fails under M-B as K-2 states.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["turns", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-turns.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::turns::turns_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_turns_matches_its_golden() {
    // E-3. The league championship under the turns
    // command, seven of its series standing turned and
    // three standing steady, pinned at the CLI and at
    // the library surface both. The golden also fails
    // under M-B: the crest-drift series' counted
    // record interposes no results between its decided
    // races, so its counted figure reads one against
    // the golden's two, the series moving from turned
    // to steady and the league closing line moving as
    // K-15 names. Of this enrolment's other turns
    // goldens, E-1 fails under M-B as K-1 states as
    // executed, E-2 fails under M-B as K-2 states, and
    // E-4 passes under M-B by design as K-3 states;
    // E-5 renders the sibling readings, which M-B
    // does not touch.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["turns", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-turns.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::turns::turns_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_turns_example_matches_its_golden() {
    // E-4. The constructed championship of DH-41,
    // labelled as constructed in its file names and
    // its task texts and never presented as recorded.
    // Its first series stands turned at a figure of
    // two while standing in a run under both edge
    // readings, and its second stands steady with one
    // change of hand, so the golden carries the first
    // series' section alone.
    let source = examples().join("constructed-turns.json");
    let out = run_ok(&["turns", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-turns-turns.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed turns drill one"));
    assert!(out.contains("changes of hand 2 over the decided record"));
    assert!(!out.contains("series 2,"));
    assert!(out
        .trim_end()
        .ends_with("turns, 2 series, 1 turned, 1 steady, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-turns.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::turns::turns_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_turns_example_under_its_sibling_readings_matches_its_goldens() {
    // E-5. The same constructed file under the streak,
    // cluster, rally, deadlock, distance, comeback,
    // closing, and opening commands, the eight
    // section-carrying sibling goldens: both series
    // standing strung under the streak command and in
    // a run under the closing command, the second
    // series standing clustered, a rally, deadlocked,
    // the distance, and from behind in its section
    // alone under those five, and the first series
    // standing in a run in its section alone under the
    // opening command, so the round's partings stand
    // pinned over shipped data byte for byte against
    // the pin above. No E-6 stands in this round: no
    // empty-form constructed sibling golden stands
    // over the turns fixture, every sibling reading
    // marking at least one of its two series.
    let source = examples().join("constructed-turns.json");
    let source_arg = source.to_str().expect("utf8");
    let out = run_ok(&["streak", source_arg]);
    let golden = read_text(&examples().join("constructed-turns-streak.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["cluster", source_arg]);
    let golden = read_text(&examples().join("constructed-turns-cluster.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["rally", source_arg]);
    let golden = read_text(&examples().join("constructed-turns-rally.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["deadlock", source_arg]);
    let golden = read_text(&examples().join("constructed-turns-deadlock.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["distance", source_arg]);
    let golden = read_text(&examples().join("constructed-turns-distance.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["comeback", source_arg]);
    let golden = read_text(&examples().join("constructed-turns-comebacks.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["closing", source_arg]);
    let golden = read_text(&examples().join("constructed-turns-closing.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["opening", source_arg]);
    let golden = read_text(&examples().join("constructed-turns-opening.txt"));
    assert_eq!(out, golden);
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-turns.json"));
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let rendered = deadheat::streaks::streak_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-turns-streak.txt"))
    );
    let rendered = deadheat::clusters::cluster_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-turns-cluster.txt"))
    );
    let rendered = deadheat::rallies::rally_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-turns-rally.txt"))
    );
    let rendered = deadheat::deadlocks::deadlock_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-turns-deadlock.txt"))
    );
    let rendered = deadheat::distances::distance_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-turns-distance.txt"))
    );
    let rendered = deadheat::comebacks::comeback_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-turns-comebacks.txt"))
    );
    let rendered = deadheat::closings::closing_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-turns-closing.txt"))
    );
    let rendered = deadheat::openings::opening_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-turns-opening.txt"))
    );
}

#[test]
fn the_lead_example_matches_its_golden() {
    // E-1 of the Round 20 enrolment. The standing
    // championship under the lead command, both of its
    // series standing narrow, the pilot with a largest
    // lead of two standing equal to its winning margin
    // of two and the panel with a largest lead of three
    // standing equal to its winning margin of three, so
    // the golden carries no section, pinned at the CLI
    // and at the library surface both.
    let source = examples().join("championship.json");
    let out = run_ok(&["lead", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-lead.txt"));
    assert_eq!(out, golden);
    assert!(!out.contains("series 1,"));
    assert!(out
        .trim_end()
        .ends_with("lead, 2 series, 0 wide, 2 narrow, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::leads::lead_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_survey_championship_lead_matches_its_golden() {
    // E-2. The survey championship under the lead
    // command, the apex-crest series standing wide at a
    // figure of three and the apex-drift series
    // standing wide at a figure of two, in that order,
    // and the remaining four series standing narrow,
    // pinned at the CLI and at the library surface
    // both.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["lead", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-lead.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 2, the constructed survey series, apex-1 against crest-1"));
    assert!(out.contains("largest lead 3 over the decided record"));
    assert!(out.contains("series 3, the constructed survey series, apex-1 against drift-1"));
    assert!(out.contains("largest lead 2 over the decided record"));
    assert!(out
        .trim_end()
        .ends_with("lead, 6 series, 2 wide, 4 narrow, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::leads::lead_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_lead_matches_its_golden() {
    // E-3. The league championship under the lead
    // command, the bolt-crest series standing wide at a
    // figure of three in its section alone and the
    // remaining nine series standing narrow, pinned at
    // the CLI and at the library surface both.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["lead", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-lead.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 5, the constructed league series, bolt-1 against crest-1"));
    assert!(out.contains("largest lead 3 over the decided record"));
    assert!(!out.contains("series 1,"));
    assert!(out
        .trim_end()
        .ends_with("lead, 10 series, 1 wide, 9 narrow, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::leads::lead_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_lead_example_matches_its_golden() {
    // E-4. The constructed championship of DH-43,
    // labelled as constructed in its file names and
    // its task texts and never presented as recorded.
    // Its first series stands wide at a figure of
    // three on its loser's height against its margin
    // of one, and its second stands narrow at two
    // equal to two, so the golden carries the first
    // series' section alone.
    let source = examples().join("constructed-lead.json");
    let out = run_ok(&["lead", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-lead-lead.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed lead drill one"));
    assert!(out.contains("largest lead 3 over the decided record"));
    assert!(!out.contains("series 2,"));
    assert!(out
        .trim_end()
        .ends_with("lead, 2 series, 1 wide, 1 narrow, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-lead.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::leads::lead_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_lead_example_under_its_sibling_readings_matches_its_goldens() {
    // E-5. The same constructed file under the streak,
    // cluster, rally, deadlock, distance, comeback,
    // closing, and opening commands, the eight
    // section-carrying sibling goldens: both series
    // standing strung under the streak command, the
    // first series standing clustered, a rally,
    // deadlocked, the distance, from behind, and in a
    // run at its closing in its section alone under
    // those six, and the second series standing in a
    // run in its section alone under the opening
    // command, so the round's partings stand pinned
    // over shipped data byte for byte against the pin
    // above. No E-6 stands in this round: DH-43 stands
    // no further golden over the constructed lead
    // fixture, the eight sibling goldens above standing
    // as its full sibling set.
    let source = examples().join("constructed-lead.json");
    let source_arg = source.to_str().expect("utf8");
    let out = run_ok(&["streak", source_arg]);
    let golden = read_text(&examples().join("constructed-lead-streak.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["cluster", source_arg]);
    let golden = read_text(&examples().join("constructed-lead-cluster.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["rally", source_arg]);
    let golden = read_text(&examples().join("constructed-lead-rally.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["deadlock", source_arg]);
    let golden = read_text(&examples().join("constructed-lead-deadlock.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["distance", source_arg]);
    let golden = read_text(&examples().join("constructed-lead-distance.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["comeback", source_arg]);
    let golden = read_text(&examples().join("constructed-lead-comebacks.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["closing", source_arg]);
    let golden = read_text(&examples().join("constructed-lead-closing.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["opening", source_arg]);
    let golden = read_text(&examples().join("constructed-lead-opening.txt"));
    assert_eq!(out, golden);
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-lead.json"));
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let rendered = deadheat::streaks::streak_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-lead-streak.txt"))
    );
    let rendered = deadheat::clusters::cluster_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-lead-cluster.txt"))
    );
    let rendered = deadheat::rallies::rally_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-lead-rally.txt"))
    );
    let rendered = deadheat::deadlocks::deadlock_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-lead-deadlock.txt"))
    );
    let rendered = deadheat::distances::distance_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-lead-distance.txt"))
    );
    let rendered = deadheat::comebacks::comeback_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-lead-comebacks.txt"))
    );
    let rendered = deadheat::closings::closing_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-lead-closing.txt"))
    );
    let rendered = deadheat::openings::opening_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-lead-opening.txt"))
    );
}

#[test]
fn the_crossings_example_matches_its_golden() {
    // E-1 of the Round 21 enrolment. The standing
    // championship under the crossings command, the
    // panel series standing through at a figure of
    // zero in its section alone and the pilot
    // standing short at two changes of hand and no
    // crossing, pinned at the CLI and at the library
    // surface both.
    let source = examples().join("championship.json");
    let out = run_ok(&["crossings", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-crossings.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 2, the recorded close call panel"));
    assert!(out.contains("crossings 0 over the decided record"));
    assert!(!out.contains("series 1,"));
    assert!(out
        .trim_end()
        .ends_with("crossings, 2 series, 1 through, 1 short, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::crossings::crossings_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_survey_championship_crossings_matches_its_golden() {
    // E-2. The survey championship under the
    // crossings command, the apex and bolt series
    // standing through at a figure of two and the
    // crest and drift series standing through at a
    // figure of one, in that order, and the remaining
    // four series standing short, pinned at the CLI
    // and at the library surface both.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["crossings", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-crossings.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed survey series, apex-1 against bolt-1"));
    assert!(out.contains("crossings 2 over the decided record"));
    assert!(out.contains("series 6, the constructed survey series, crest-1 against drift-1"));
    assert!(out.contains("crossings 1 over the decided record"));
    assert!(out
        .trim_end()
        .ends_with("crossings, 6 series, 2 through, 4 short, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::crossings::crossings_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_crossings_matches_its_golden() {
    // E-3. The league championship under the
    // crossings command, the apex and crest series
    // standing through at a figure of two, the apex
    // and ember series at a figure of one, the bolt
    // and drift series at a figure of zero, and the
    // drift and ember series at a figure of zero, in
    // that order, and the remaining six series
    // standing short, pinned at the CLI and at the
    // library surface both.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["crossings", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-crossings.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 2, the constructed league series, apex-1 against crest-1"));
    assert!(out.contains("crossings 2 over the decided record"));
    assert!(out.contains("series 4, the constructed league series, apex-1 against ember-1"));
    assert!(out.contains("crossings 1 over the decided record"));
    assert!(out.contains("series 6, the constructed league series, bolt-1 against drift-1"));
    assert!(out.contains("crossings 0 over the decided record"));
    assert!(out.contains("series 10, the constructed league series, drift-1 against ember-1"));
    assert!(!out.contains("series 1,"));
    assert!(out
        .trim_end()
        .ends_with("crossings, 10 series, 4 through, 6 short, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::crossings::crossings_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_crossings_example_matches_its_golden() {
    // E-4. The constructed championship of DH-45,
    // labelled as constructed in its file names and
    // its task texts and never presented as recorded.
    // Its second series stands through at a figure of
    // three, every change of hand passing through
    // level, and its first stands short at two
    // crossings against four changes of hand, so the
    // golden carries the second series' section
    // alone.
    let source = examples().join("constructed-crossings.json");
    let out = run_ok(&["crossings", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-crossings-crossings.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 2, the constructed crossings drill two"));
    assert!(out.contains("crossings 3 over the decided record"));
    assert!(!out.contains("series 1,"));
    assert!(out
        .trim_end()
        .ends_with("crossings, 2 series, 1 through, 1 short, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-crossings.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::crossings::crossings_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_crossings_example_under_its_sibling_readings_matches_its_goldens() {
    // E-5. The same constructed file under the
    // streak, cluster, rally, deadlock, distance,
    // comeback, closing, and opening commands, the
    // eight section-carrying sibling goldens: both
    // series standing strung, clustered, deadlocked,
    // and the distance in their sections under those
    // four, the second series standing a rally, from
    // behind, and in a run at its closing in its
    // section alone under those three, and the first
    // series standing in a run in its section alone
    // under the opening command, so the round's
    // partings stand pinned over shipped data byte
    // for byte against the pin above. No E-6 stands
    // in this round: DH-45 stands no further golden
    // over the constructed crossings fixture, the
    // eight sibling goldens above standing as its
    // full sibling set.
    let source = examples().join("constructed-crossings.json");
    let source_arg = source.to_str().expect("utf8");
    let out = run_ok(&["streak", source_arg]);
    let golden = read_text(&examples().join("constructed-crossings-streak.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["cluster", source_arg]);
    let golden = read_text(&examples().join("constructed-crossings-cluster.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["rally", source_arg]);
    let golden = read_text(&examples().join("constructed-crossings-rally.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["deadlock", source_arg]);
    let golden = read_text(&examples().join("constructed-crossings-deadlock.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["distance", source_arg]);
    let golden = read_text(&examples().join("constructed-crossings-distance.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["comeback", source_arg]);
    let golden = read_text(&examples().join("constructed-crossings-comebacks.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["closing", source_arg]);
    let golden = read_text(&examples().join("constructed-crossings-closing.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["opening", source_arg]);
    let golden = read_text(&examples().join("constructed-crossings-opening.txt"));
    assert_eq!(out, golden);
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-crossings.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let rendered = deadheat::streaks::streak_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-crossings-streak.txt"))
    );
    let rendered = deadheat::clusters::cluster_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-crossings-cluster.txt"))
    );
    let rendered = deadheat::rallies::rally_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-crossings-rally.txt"))
    );
    let rendered = deadheat::deadlocks::deadlock_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-crossings-deadlock.txt"))
    );
    let rendered = deadheat::distances::distance_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-crossings-distance.txt"))
    );
    let rendered = deadheat::comebacks::comeback_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-crossings-comebacks.txt"))
    );
    let rendered = deadheat::closings::closing_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-crossings-closing.txt"))
    );
    let rendered = deadheat::openings::opening_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-crossings-opening.txt"))
    );
}

#[test]
fn the_tenure_example_matches_its_golden() {
    // E-1 of the Round 22 enrolment. The standing
    // championship under the tenure command, both of
    // its series standing ahead, the pilot at a figure
    // of four and the panel at a figure of three, in
    // that order, pinned at the CLI and at the library
    // surface both.
    let source = examples().join("championship.json");
    let out = run_ok(&["tenure", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("championship-tenure.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the recorded close call pilot"));
    assert!(out.contains("front count 4 over the decided record"));
    assert!(out.contains("series 2, the recorded close call panel"));
    assert!(out.contains("front count 3 over the decided record"));
    assert!(out
        .trim_end()
        .ends_with("tenure, 2 series, 2 ahead, 0 level, 0 behind, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("championship.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::tenure::tenure_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_survey_championship_tenure_matches_its_golden() {
    // E-2. The survey championship under the tenure
    // command, all six of its series standing ahead at
    // the figures 2, 6, 5, 4, 5, and 2 in championship
    // order, pinned at the CLI and at the library
    // surface both.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["tenure", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-tenure.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed survey series, apex-1 against bolt-1"));
    assert!(out.contains("front count 2 over the decided record"));
    assert!(out.contains("series 2, the constructed survey series, apex-1 against crest-1"));
    assert!(out.contains("front count 6 over the decided record"));
    assert!(out.contains("series 3, the constructed survey series, apex-1 against drift-1"));
    assert!(out.contains("front count 5 over the decided record"));
    assert!(out.contains("series 4, the constructed survey series, bolt-1 against crest-1"));
    assert!(out.contains("front count 4 over the decided record"));
    assert!(out.contains("series 6, the constructed survey series, crest-1 against drift-1"));
    assert!(out
        .trim_end()
        .ends_with("tenure, 6 series, 6 ahead, 0 level, 0 behind, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::tenure::tenure_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_tenure_matches_its_golden() {
    // E-3. The league championship under the tenure
    // command, the eight ahead series standing in
    // section form at the figures 2, 3, 5, 6, 3, 2, 4,
    // and 3 in championship order, the apex and ember
    // series standing level and the bolt and ember
    // series standing behind, pinned at the CLI and at
    // the library surface both.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["tenure", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-tenure.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed league series, apex-1 against bolt-1"));
    assert!(out.contains("front count 2 over the decided record"));
    assert!(out.contains("series 2, the constructed league series, apex-1 against crest-1"));
    assert!(out.contains("front count 3 over the decided record"));
    assert!(out.contains("series 3, the constructed league series, apex-1 against drift-1"));
    assert!(out.contains("front count 5 over the decided record"));
    assert!(out.contains("series 5, the constructed league series, bolt-1 against crest-1"));
    assert!(out.contains("front count 6 over the decided record"));
    assert!(out.contains("series 6, the constructed league series, bolt-1 against drift-1"));
    assert!(out.contains("series 8, the constructed league series, crest-1 against drift-1"));
    assert!(out.contains("series 9, the constructed league series, crest-1 against ember-1"));
    assert!(out.contains("front count 4 over the decided record"));
    assert!(out.contains("series 10, the constructed league series, drift-1 against ember-1"));
    assert!(!out.contains("series 4,"));
    assert!(!out.contains("series 7,"));
    assert!(out
        .trim_end()
        .ends_with("tenure, 10 series, 8 ahead, 1 level, 1 behind, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::tenure::tenure_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_tenure_example_matches_its_golden() {
    // E-4. The constructed championship of DH-47,
    // labelled as constructed in its file names and
    // its task texts and never presented as recorded.
    // Its first series stands ahead at a figure of
    // five against none, and its second stands behind
    // at one against five, so the golden carries the
    // first series' section alone.
    let source = examples().join("constructed-tenure.json");
    let out = run_ok(&["tenure", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-tenure-tenure.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed tenure drill one"));
    assert!(out.contains("front count 5 over the decided record"));
    assert!(!out.contains("series 2,"));
    assert!(out
        .trim_end()
        .ends_with("tenure, 2 series, 1 ahead, 0 level, 1 behind, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-tenure.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::tenure::tenure_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_tenure_example_under_its_sibling_readings_matches_its_goldens() {
    // E-5. The same constructed file under the
    // streak, cluster, rally, deadlock, distance,
    // comeback, closing, and opening commands, the
    // eight sibling goldens: both series standing
    // strung and deadlocked in their sections under
    // those two, the second series standing clustered,
    // a rally, the distance, from behind, and in a run
    // at its closing in its section alone under those
    // five, and the opening golden carrying no
    // section, the first series standing alone and the
    // second from behind under the opening command, so
    // the round's partings stand pinned over shipped
    // data byte for byte against the pin above. No
    // E-6 stands in this round: DH-47 stands no
    // further golden over the constructed tenure
    // fixture, the eight sibling goldens above standing
    // as its full sibling set.
    let source = examples().join("constructed-tenure.json");
    let source_arg = source.to_str().expect("utf8");
    let out = run_ok(&["streak", source_arg]);
    let golden = read_text(&examples().join("constructed-tenure-streak.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["cluster", source_arg]);
    let golden = read_text(&examples().join("constructed-tenure-cluster.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["rally", source_arg]);
    let golden = read_text(&examples().join("constructed-tenure-rally.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["deadlock", source_arg]);
    let golden = read_text(&examples().join("constructed-tenure-deadlock.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["distance", source_arg]);
    let golden = read_text(&examples().join("constructed-tenure-distance.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["comeback", source_arg]);
    let golden = read_text(&examples().join("constructed-tenure-comebacks.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["closing", source_arg]);
    let golden = read_text(&examples().join("constructed-tenure-closing.txt"));
    assert_eq!(out, golden);
    let out = run_ok(&["opening", source_arg]);
    let golden = read_text(&examples().join("constructed-tenure-opening.txt"));
    assert_eq!(out, golden);
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-tenure.json"));
    assert_eq!(defects, Vec::<String>::new());
    let championship = championship.expect("a championship");
    let rendered = deadheat::streaks::streak_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-tenure-streak.txt"))
    );
    let rendered = deadheat::clusters::cluster_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-tenure-cluster.txt"))
    );
    let rendered = deadheat::rallies::rally_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-tenure-rally.txt"))
    );
    let rendered = deadheat::deadlocks::deadlock_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-tenure-deadlock.txt"))
    );
    let rendered = deadheat::distances::distance_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-tenure-distance.txt"))
    );
    let rendered = deadheat::comebacks::comeback_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-tenure-comebacks.txt"))
    );
    let rendered = deadheat::closings::closing_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-tenure-closing.txt"))
    );
    let rendered = deadheat::openings::opening_report(&championship).join("\n") + "\n";
    assert_eq!(
        rendered,
        read_text(&examples().join("constructed-tenure-opening.txt"))
    );
}

#[test]
fn the_championship_depths_examples_match_their_goldens() {
    // E-1 of the Round 23 enrolment. The three
    // championships under the depths command, no series
    // of any of them standing deep, so each golden
    // carries no section, pinned at the CLI and at the
    // library surface both, at the closings DH-49's
    // examples entry states.
    for (source_name, golden_name, closing) in [
        (
            "championship.json",
            "championship-depths.txt",
            "depths, 2 series, 0 deep, 0 matched, 2 shallow, 0 no winner",
        ),
        (
            "survey-championship.json",
            "survey-championship-depths.txt",
            "depths, 6 series, 0 deep, 2 matched, 4 shallow, 0 no winner",
        ),
        (
            "league-championship.json",
            "league-championship-depths.txt",
            "depths, 10 series, 0 deep, 3 matched, 7 shallow, 0 no winner",
        ),
    ] {
        let source = examples().join(source_name);
        let out = run_ok(&["depths", source.to_str().expect("utf8")]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
        let (championship, defects) =
            deadheat::championship::load_championship_file(&examples().join(source_name));
        assert_eq!(defects, Vec::<String>::new());
        let rendered = deadheat::depths::depths_report(&championship.expect("a championship"))
            .join("\n")
            + "\n";
        assert_eq!(rendered, golden, "{golden_name}");
    }
}

#[test]
fn the_constructed_depths_example_matches_its_golden() {
    // E-2 of the Round 23 enrolment. The constructed
    // championship of DH-49, labelled as constructed in
    // its file names and its task texts and never
    // presented as recorded. Its first series stands
    // deep at a depth of two against a margin of one,
    // and its second stands matched at a depth of one
    // against a margin of one, so the golden carries
    // the first series' section alone.
    let source = examples().join("constructed-depths.json");
    let out = run_ok(&["depths", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-depths-depths.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed depths drill one"));
    assert!(out.contains("deepest deficit 2 over the decided record"));
    assert!(!out.contains("series 2,"));
    assert!(out
        .trim_end()
        .ends_with("depths, 2 series, 1 deep, 1 matched, 0 shallow, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-depths.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::depths::depths_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_depths_example_under_its_sibling_readings_matches_its_goldens() {
    // E-3 of the Round 23 enrolment. The same
    // constructed file under the comeback, closing,
    // cluster, crossings, deadlock, distance, opening,
    // rally, streak, and tenure commands, the ten
    // sibling goldens, both series standing from
    // behind, in a run at the closing, deadlocked, the
    // distance, rally, and strung in their sections
    // under those readings, the first standing
    // clustered and the second scattered under the
    // cluster command, both standing short under the
    // crossings command, both standing from behind
    // under the opening command, and both standing
    // behind under the tenure command, so the round's
    // partings stand pinned over shipped data byte for
    // byte. No lead golden and no turns golden stands
    // over the pair, following the crossings pair's
    // enrolment exactly.
    let source = examples().join("constructed-depths.json");
    let source_arg = source.to_str().expect("utf8");
    for (command, golden_name, closing) in [
        (
            "comeback",
            "constructed-depths-comebacks.txt",
            "comebacks, 2 series, 2 from behind, 0 from the front",
        ),
        (
            "closing",
            "constructed-depths-closing.txt",
            "closing, 2 series, 2 in a run, 0 alone, 0 no winner",
        ),
        (
            "cluster",
            "constructed-depths-cluster.txt",
            "cluster, 2 series, 1 clustered, 1 scattered, 0 no winner",
        ),
        (
            "crossings",
            "constructed-depths-crossings.txt",
            "crossings, 2 series, 0 through, 2 short, 0 no winner",
        ),
        (
            "deadlock",
            "constructed-depths-deadlock.txt",
            "deadlock, 2 series, 2 deadlocked, 0 clear, 0 no winner",
        ),
        (
            "distance",
            "constructed-depths-distance.txt",
            "distance, 2 series, 2 the distance, 0 without reply, 0 in between, 0 no winner",
        ),
        (
            "opening",
            "constructed-depths-opening.txt",
            "opening, 2 series, 0 in a run, 0 alone, 2 from behind, 0 no winner",
        ),
        (
            "rally",
            "constructed-depths-rally.txt",
            "rally, 2 series, 2 rally, 0 wire to wire, 0 no winner",
        ),
        (
            "streak",
            "constructed-depths-streak.txt",
            "streak, 2 series, 2 strung, 0 single, 0 no winner",
        ),
        (
            "tenure",
            "constructed-depths-tenure.txt",
            "tenure, 2 series, 0 ahead, 0 level, 2 behind, 0 no winner",
        ),
    ] {
        let out = run_ok(&[command, source_arg]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
    }
}

#[test]
fn the_championship_spells_examples_match_their_goldens() {
    // E-1 of the Round 25 enrolment. The three
    // championships under the spells command, the
    // league carrying its one section for the bolt and
    // ember series at a spell of three in a behind
    // count of four and the standing and survey
    // championships carrying no section, pinned at the
    // CLI and at the library surface both, at the
    // closings DH-51's examples entry states.
    for (source_name, golden_name, closing) in [
        (
            "championship.json",
            "championship-spells.txt",
            "spells, 2 series, 0 unbroken, 0 broken, 2 never behind, 0 no winner",
        ),
        (
            "survey-championship.json",
            "survey-championship-spells.txt",
            "spells, 6 series, 4 unbroken, 0 broken, 2 never behind, 0 no winner",
        ),
        (
            "league-championship.json",
            "league-championship-spells.txt",
            "spells, 10 series, 4 unbroken, 1 broken, 5 never behind, 0 no winner",
        ),
    ] {
        let source = examples().join(source_name);
        let out = run_ok(&["spells", source.to_str().expect("utf8")]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
        let (championship, defects) =
            deadheat::championship::load_championship_file(&examples().join(source_name));
        assert_eq!(defects, Vec::<String>::new());
        let rendered = deadheat::spells::spells_report(&championship.expect("a championship"))
            .join("\n")
            + "\n";
        assert_eq!(rendered, golden, "{golden_name}");
    }
}

#[test]
fn the_constructed_spells_example_matches_its_golden() {
    // E-2 of the Round 25 enrolment. The constructed
    // championship of DH-51, labelled as constructed in
    // its file names and its task texts and never
    // presented as recorded. Its first series stands
    // broken at a spell of three in a behind count of
    // five, and its second stands unbroken at a spell
    // of five in a behind count of five, so the golden
    // carries the first series' section alone.
    let source = examples().join("constructed-spells.json");
    let out = run_ok(&["spells", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-spells-spells.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed spells drill one"));
    assert!(out.contains("longest spell 3, behind count 5 over the decided record"));
    assert!(!out.contains("series 2,"));
    assert!(out
        .trim_end()
        .ends_with("spells, 2 series, 1 unbroken, 1 broken, 0 never behind, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-spells.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::spells::spells_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_spells_example_under_its_sibling_readings_matches_its_goldens() {
    // E-3 of the Round 25 enrolment. The same
    // constructed file under the comeback, closing,
    // cluster, crossings, deadlock, distance, opening,
    // rally, streak, and tenure commands, the ten
    // sibling goldens, both series standing from
    // behind under the comeback command, in a run at
    // the closing, clustered under the cluster
    // command, the first standing short and the second
    // through under the crossings command, both
    // standing deadlocked, the first standing the
    // distance and the second in between under the
    // distance command, both standing from behind
    // under the opening command, both standing rally
    // and strung, and both standing behind under the
    // tenure command, so the round's partings stand
    // pinned over shipped data byte for byte. No
    // depths golden stands over the pair in this
    // enrolment, the depths closing over it standing
    // computed in the Round 25 design record at two
    // deep and the eleven goldens over the pair
    // counting the pair's own spells golden among
    // them, and no lead golden and no turns golden
    // stands over the pair, following the crossings
    // pair's enrolment exactly.
    let source = examples().join("constructed-spells.json");
    let source_arg = source.to_str().expect("utf8");
    for (command, golden_name, closing) in [
        (
            "comeback",
            "constructed-spells-comebacks.txt",
            "comebacks, 2 series, 2 from behind, 0 from the front",
        ),
        (
            "closing",
            "constructed-spells-closing.txt",
            "closing, 2 series, 2 in a run, 0 alone, 0 no winner",
        ),
        (
            "cluster",
            "constructed-spells-cluster.txt",
            "cluster, 2 series, 2 clustered, 0 scattered, 0 no winner",
        ),
        (
            "crossings",
            "constructed-spells-crossings.txt",
            "crossings, 2 series, 1 through, 1 short, 0 no winner",
        ),
        (
            "deadlock",
            "constructed-spells-deadlock.txt",
            "deadlock, 2 series, 2 deadlocked, 0 clear, 0 no winner",
        ),
        (
            "distance",
            "constructed-spells-distance.txt",
            "distance, 2 series, 1 the distance, 0 without reply, 1 in between, 0 no winner",
        ),
        (
            "opening",
            "constructed-spells-opening.txt",
            "opening, 2 series, 0 in a run, 0 alone, 2 from behind, 0 no winner",
        ),
        (
            "rally",
            "constructed-spells-rally.txt",
            "rally, 2 series, 2 rally, 0 wire to wire, 0 no winner",
        ),
        (
            "streak",
            "constructed-spells-streak.txt",
            "streak, 2 series, 2 strung, 0 single, 0 no winner",
        ),
        (
            "tenure",
            "constructed-spells-tenure.txt",
            "tenure, 2 series, 0 ahead, 0 level, 2 behind, 0 no winner",
        ),
    ] {
        let out = run_ok(&[command, source_arg]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
    }
}

#[test]
fn the_championship_reigns_examples_match_their_goldens() {
    // E-1 of the Round 26 enrolment. The three
    // championships under the reigns command, the
    // standing championship carrying no section, the
    // survey carrying three sections and the league
    // five, pinned at the CLI and at the library
    // surface both, at the closings DH-53's examples
    // entry states.
    for (source_name, golden_name, closing) in [
        (
            "championship.json",
            "championship-reigns.txt",
            "reigns, 2 series, 2 unbroken, 0 broken, 0 no winner",
        ),
        (
            "survey-championship.json",
            "survey-championship-reigns.txt",
            "reigns, 6 series, 3 unbroken, 3 broken, 0 no winner",
        ),
        (
            "league-championship.json",
            "league-championship-reigns.txt",
            "reigns, 10 series, 5 unbroken, 5 broken, 0 no winner",
        ),
    ] {
        let source = examples().join(source_name);
        let out = run_ok(&["reigns", source.to_str().expect("utf8")]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
        let (championship, defects) =
            deadheat::championship::load_championship_file(&examples().join(source_name));
        assert_eq!(defects, Vec::<String>::new());
        let rendered = deadheat::reigns::reigns_report(&championship.expect("a championship"))
            .join("\n")
            + "\n";
        assert_eq!(rendered, golden, "{golden_name}");
    }
}

#[test]
fn the_constructed_reigns_example_matches_its_golden() {
    // E-2 of the Round 26 enrolment. The constructed
    // championship of DH-53, labelled as constructed in
    // its file names and its task texts and never
    // presented as recorded. Its first series stands
    // broken at a reign of three in a front count of
    // five, and its second stands unbroken at a reign
    // of five in a front count of five, so the golden
    // carries the first series' section alone.
    let source = examples().join("constructed-reigns.json");
    let out = run_ok(&["reigns", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-reigns-reigns.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed reigns drill one"));
    assert!(out.contains("longest reign 3, front count 5 over the decided record"));
    assert!(!out.contains("series 2,"));
    assert!(out
        .trim_end()
        .ends_with("reigns, 2 series, 1 unbroken, 1 broken, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-reigns.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::reigns::reigns_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_reigns_example_under_its_sibling_readings_matches_its_goldens() {
    // E-3 of the Round 26 enrolment. The same
    // constructed file under the comeback, closing,
    // cluster, crossings, deadlock, depths, distance,
    // opening, rally, spells, streak, and tenure
    // commands, the twelve sibling goldens, the pair
    // standing one from behind and one from the front
    // under the comeback command, both in a run at the
    // closing, both scattered under the cluster
    // command, both short under the crossings command,
    // both deadlocked, both shallow under the depths
    // command, both in between under the distance
    // command, one alone and one from behind under the
    // opening command, one rally and one wire to wire,
    // the first standing never behind and the second
    // unbroken under the spells command, both strung
    // under the streak command, and both ahead under
    // the tenure command, so the round's partings stand
    // pinned over shipped data byte for byte. One
    // further arm stands in this pin over the
    // constructed spells pair under the depths command,
    // the residual golden the Round 25 closure record
    // priced and this round discharges, both series of
    // that pair standing deep at depths of two and
    // three. No lead golden and no turns golden stands
    // over either pair, following the crossings pair's
    // enrolment exactly.
    let source = examples().join("constructed-reigns.json");
    let source_arg = source.to_str().expect("utf8");
    for (command, golden_name, closing) in [
        (
            "comeback",
            "constructed-reigns-comebacks.txt",
            "comebacks, 2 series, 1 from behind, 1 from the front",
        ),
        (
            "closing",
            "constructed-reigns-closing.txt",
            "closing, 2 series, 2 in a run, 0 alone, 0 no winner",
        ),
        (
            "cluster",
            "constructed-reigns-cluster.txt",
            "cluster, 2 series, 0 clustered, 2 scattered, 0 no winner",
        ),
        (
            "crossings",
            "constructed-reigns-crossings.txt",
            "crossings, 2 series, 0 through, 2 short, 0 no winner",
        ),
        (
            "deadlock",
            "constructed-reigns-deadlock.txt",
            "deadlock, 2 series, 2 deadlocked, 0 clear, 0 no winner",
        ),
        (
            "depths",
            "constructed-reigns-depths.txt",
            "depths, 2 series, 0 deep, 0 matched, 2 shallow, 0 no winner",
        ),
        (
            "distance",
            "constructed-reigns-distance.txt",
            "distance, 2 series, 0 the distance, 0 without reply, 2 in between, 0 no winner",
        ),
        (
            "opening",
            "constructed-reigns-opening.txt",
            "opening, 2 series, 0 in a run, 1 alone, 1 from behind, 0 no winner",
        ),
        (
            "rally",
            "constructed-reigns-rally.txt",
            "rally, 2 series, 1 rally, 1 wire to wire, 0 no winner",
        ),
        (
            "spells",
            "constructed-reigns-spells.txt",
            "spells, 2 series, 1 unbroken, 0 broken, 1 never behind, 0 no winner",
        ),
        (
            "streak",
            "constructed-reigns-streak.txt",
            "streak, 2 series, 2 strung, 0 single, 0 no winner",
        ),
        (
            "tenure",
            "constructed-reigns-tenure.txt",
            "tenure, 2 series, 2 ahead, 0 level, 0 behind, 0 no winner",
        ),
    ] {
        let out = run_ok(&[command, source_arg]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
    }
    let spells_source = examples().join("constructed-spells.json");
    let out = run_ok(&["depths", spells_source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-spells-depths.txt"));
    assert_eq!(out, golden, "constructed-spells-depths.txt");
    assert!(out
        .trim_end()
        .ends_with("depths, 2 series, 2 deep, 0 matched, 0 shallow, 0 no winner"));
}

#[test]
fn the_championship_place_examples_match_their_goldens() {
    // E-1 of the Round 28 enrolment. The three
    // championships under the place command, the
    // standing championship carrying no section, the
    // survey carrying two sections and the league one,
    // pinned at the CLI and at the library surface
    // both, at the closings DH-55's examples entry
    // states.
    for (source_name, golden_name, closing) in [
        (
            "championship.json",
            "championship-place.txt",
            "place, 2 series, 0 early, 0 late, 2 never behind, 0 no winner",
        ),
        (
            "survey-championship.json",
            "survey-championship-place.txt",
            "place, 6 series, 2 early, 2 late, 2 never behind, 0 no winner",
        ),
        (
            "league-championship.json",
            "league-championship-place.txt",
            "place, 10 series, 4 early, 1 late, 5 never behind, 0 no winner",
        ),
    ] {
        let source = examples().join(source_name);
        let out = run_ok(&["place", source.to_str().expect("utf8")]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
        let (championship, defects) =
            deadheat::championship::load_championship_file(&examples().join(source_name));
        assert_eq!(defects, Vec::<String>::new());
        let rendered =
            deadheat::place::place_report(&championship.expect("a championship")).join("\n") + "\n";
        assert_eq!(rendered, golden, "{golden_name}");
    }
}

#[test]
fn the_constructed_place_example_matches_its_golden() {
    // E-2 of the Round 28 enrolment. The constructed
    // championship of DH-55, labelled as constructed in
    // its file names and its task texts and never
    // presented as recorded. Its first series stands
    // late at a depth of two in a place of four, and
    // its second stands early at a depth of two in a
    // place of two, so the golden carries the first
    // series' section alone.
    let source = examples().join("constructed-place.json");
    let out = run_ok(&["place", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-place-place.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed place drill one"));
    assert!(out.contains("deepest deficit 2, place 4 over the decided record"));
    assert!(!out.contains("series 2,"));
    assert!(out
        .trim_end()
        .ends_with("place, 2 series, 1 early, 1 late, 0 never behind, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-place.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::place::place_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_place_example_under_its_sibling_readings_matches_its_goldens() {
    // E-3 of the Round 28 enrolment. The same
    // constructed file under the comeback, closing,
    // cluster, crossings, deadlock, depths, distance,
    // opening, rally, reigns, spells, streak, and
    // tenure commands, the thirteen sibling goldens,
    // the pair standing one from behind and one from
    // the front under the comeback command, both in a
    // run at the closing, both clustered under the
    // cluster command, one through and one short under
    // the crossings command, both deadlocked, both
    // deep under the depths command, both the distance
    // under the distance command, one alone and one
    // from behind under the opening command, both
    // rally under the rally command, one broken and
    // one unbroken under the reigns command, both
    // unbroken under the spells command, both strung
    // under the streak command, and both behind under
    // the tenure command, so the round's
    // partings stand pinned over shipped data byte for
    // byte. No lead golden and no turns golden stands
    // over the pair, following the crossings pair's
    // enrolment exactly.
    let source = examples().join("constructed-place.json");
    let source_arg = source.to_str().expect("utf8");
    for (command, golden_name, closing) in [
        (
            "comeback",
            "constructed-place-comebacks.txt",
            "comebacks, 2 series, 1 from behind, 1 from the front",
        ),
        (
            "closing",
            "constructed-place-closing.txt",
            "closing, 2 series, 2 in a run, 0 alone, 0 no winner",
        ),
        (
            "cluster",
            "constructed-place-cluster.txt",
            "cluster, 2 series, 2 clustered, 0 scattered, 0 no winner",
        ),
        (
            "crossings",
            "constructed-place-crossings.txt",
            "crossings, 2 series, 1 through, 1 short, 0 no winner",
        ),
        (
            "deadlock",
            "constructed-place-deadlock.txt",
            "deadlock, 2 series, 2 deadlocked, 0 clear, 0 no winner",
        ),
        (
            "depths",
            "constructed-place-depths.txt",
            "depths, 2 series, 2 deep, 0 matched, 0 shallow, 0 no winner",
        ),
        (
            "distance",
            "constructed-place-distance.txt",
            "distance, 2 series, 2 the distance, 0 without reply, 0 in between, 0 no winner",
        ),
        (
            "opening",
            "constructed-place-opening.txt",
            "opening, 2 series, 0 in a run, 1 alone, 1 from behind, 0 no winner",
        ),
        (
            "rally",
            "constructed-place-rally.txt",
            "rally, 2 series, 2 rally, 0 wire to wire, 0 no winner",
        ),
        (
            "reigns",
            "constructed-place-reigns.txt",
            "reigns, 2 series, 1 unbroken, 1 broken, 0 no winner",
        ),
        (
            "spells",
            "constructed-place-spells.txt",
            "spells, 2 series, 2 unbroken, 0 broken, 0 never behind, 0 no winner",
        ),
        (
            "streak",
            "constructed-place-streak.txt",
            "streak, 2 series, 2 strung, 0 single, 0 no winner",
        ),
        (
            "tenure",
            "constructed-place-tenure.txt",
            "tenure, 2 series, 0 ahead, 0 level, 2 behind, 0 no winner",
        ),
    ] {
        let out = run_ok(&[command, source_arg]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
    }
}

#[test]
fn the_championship_peak_examples_match_their_goldens() {
    // E-1 of the Round 29 enrolment. The three
    // championships under the peak command, the
    // standing championship carrying no section, the
    // survey carrying four sections and the league
    // six, pinned at the CLI and at the library surface
    // both, at the closings DH-57's examples entry
    // states.
    for (source_name, golden_name, closing) in [
        (
            "championship.json",
            "championship-peak.txt",
            "peak, 2 series, 2 early, 0 late, 0 no winner",
        ),
        (
            "survey-championship.json",
            "survey-championship-peak.txt",
            "peak, 6 series, 2 early, 4 late, 0 no winner",
        ),
        (
            "league-championship.json",
            "league-championship-peak.txt",
            "peak, 10 series, 4 early, 6 late, 0 no winner",
        ),
    ] {
        let source = examples().join(source_name);
        let out = run_ok(&["peak", source.to_str().expect("utf8")]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
        let (championship, defects) =
            deadheat::championship::load_championship_file(&examples().join(source_name));
        assert_eq!(defects, Vec::<String>::new());
        let rendered =
            deadheat::peak::peak_report(&championship.expect("a championship")).join("\n") + "\n";
        assert_eq!(rendered, golden, "{golden_name}");
    }
}

#[test]
fn the_constructed_peak_example_matches_its_golden() {
    // E-2 of the Round 29 enrolment. The constructed
    // championship of DH-57, labelled as constructed in
    // its file names and its task texts and never
    // presented as recorded. Its first series stands
    // late at a lead of one in a place of three, and
    // its second stands early at a lead of two in a
    // place of two, so the golden carries the first
    // series' section alone.
    let source = examples().join("constructed-peak.json");
    let out = run_ok(&["peak", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-peak-peak.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed peak drill one"));
    assert!(out.contains("largest lead 1, place 3 over the decided record"));
    assert!(!out.contains("series 2,"));
    assert!(out
        .trim_end()
        .ends_with("peak, 2 series, 1 early, 1 late, 0 no winner"));
    let (championship, defects) =
        deadheat::championship::load_championship_file(&examples().join("constructed-peak.json"));
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::peak::peak_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_peak_example_under_its_sibling_readings_matches_its_goldens() {
    // E-3 of the Round 29 enrolment. The same
    // constructed file under the comeback, closing,
    // cluster, crossings, deadlock, depths, distance,
    // opening, rally, reigns, spells, streak, and
    // tenure commands, the thirteen sibling goldens,
    // the pair standing one from behind and one from
    // the front under the comeback command, one in a
    // run and one alone at the closing, one clustered
    // and one scattered under the cluster command, one
    // through and one short under the crossings
    // command, both deadlocked, one deep and one
    // matched under the depths command, both the
    // distance under the distance command, one in a
    // run and one from behind under the opening
    // command, both rally under the rally command,
    // both broken under the reigns command, both
    // unbroken under the spells command, both strung
    // under the streak command, and both ahead under
    // the tenure command, so the round's partings
    // stand pinned over shipped data byte for byte. No
    // lead golden and no turns golden stands over the
    // pair, following the place pair's enrolment
    // exactly.
    let source = examples().join("constructed-peak.json");
    let source_arg = source.to_str().expect("utf8");
    for (command, golden_name, closing) in [
        (
            "comeback",
            "constructed-peak-comebacks.txt",
            "comebacks, 2 series, 1 from behind, 1 from the front",
        ),
        (
            "closing",
            "constructed-peak-closing.txt",
            "closing, 2 series, 1 in a run, 1 alone, 0 no winner",
        ),
        (
            "cluster",
            "constructed-peak-cluster.txt",
            "cluster, 2 series, 1 clustered, 1 scattered, 0 no winner",
        ),
        (
            "crossings",
            "constructed-peak-crossings.txt",
            "crossings, 2 series, 1 through, 1 short, 0 no winner",
        ),
        (
            "deadlock",
            "constructed-peak-deadlock.txt",
            "deadlock, 2 series, 2 deadlocked, 0 clear, 0 no winner",
        ),
        (
            "depths",
            "constructed-peak-depths.txt",
            "depths, 2 series, 1 deep, 1 matched, 0 shallow, 0 no winner",
        ),
        (
            "distance",
            "constructed-peak-distance.txt",
            "distance, 2 series, 2 the distance, 0 without reply, 0 in between, 0 no winner",
        ),
        (
            "opening",
            "constructed-peak-opening.txt",
            "opening, 2 series, 1 in a run, 0 alone, 1 from behind, 0 no winner",
        ),
        (
            "rally",
            "constructed-peak-rally.txt",
            "rally, 2 series, 2 rally, 0 wire to wire, 0 no winner",
        ),
        (
            "reigns",
            "constructed-peak-reigns.txt",
            "reigns, 2 series, 0 unbroken, 2 broken, 0 no winner",
        ),
        (
            "spells",
            "constructed-peak-spells.txt",
            "spells, 2 series, 2 unbroken, 0 broken, 0 never behind, 0 no winner",
        ),
        (
            "streak",
            "constructed-peak-streak.txt",
            "streak, 2 series, 2 strung, 0 single, 0 no winner",
        ),
        (
            "tenure",
            "constructed-peak-tenure.txt",
            "tenure, 2 series, 2 ahead, 0 level, 0 behind, 0 no winner",
        ),
    ] {
        let out = run_ok(&[command, source_arg]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
    }
}

#[test]
fn the_championship_recovery_examples_match_their_goldens() {
    // E-1 of the Round 30 enrolment. The three
    // championships under the recovery command, the
    // standing championship carrying no section, the
    // survey carrying no section and the league one,
    // pinned at the CLI and at the library surface
    // both, at the closings DH-59's examples entry
    // states.
    for (source_name, golden_name, closing) in [
        (
            "championship.json",
            "championship-recovery.txt",
            "recovery, 2 series, 0 immediate, 0 delayed, 2 never behind, 0 no winner",
        ),
        (
            "survey-championship.json",
            "survey-championship-recovery.txt",
            "recovery, 6 series, 4 immediate, 0 delayed, 2 never behind, 0 no winner",
        ),
        (
            "league-championship.json",
            "league-championship-recovery.txt",
            "recovery, 10 series, 4 immediate, 1 delayed, 5 never behind, 0 no winner",
        ),
    ] {
        let source = examples().join(source_name);
        let out = run_ok(&["recovery", source.to_str().expect("utf8")]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
        let (championship, defects) =
            deadheat::championship::load_championship_file(&examples().join(source_name));
        assert_eq!(defects, Vec::<String>::new());
        let rendered = deadheat::recovery::recovery_report(&championship.expect("a championship"))
            .join("\n")
            + "\n";
        assert_eq!(rendered, golden, "{golden_name}");
    }
}

#[test]
fn the_constructed_recovery_example_matches_its_golden() {
    // E-2 of the Round 30 enrolment. The constructed
    // championship of DH-59, labelled as constructed in
    // its file names and its task texts and never
    // presented as recorded. Its first series stands
    // delayed at an answer of five in a depth of two,
    // and its second stands immediate at an answer of
    // four in a depth of three, so the golden carries
    // the first series' section alone.
    let source = examples().join("constructed-recovery.json");
    let out = run_ok(&["recovery", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-recovery-recovery.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed recovery drill one"));
    assert!(out.contains("deepest deficit 2, answer 5 over the decided record"));
    assert!(!out.contains("series 2,"));
    assert!(out
        .trim_end()
        .ends_with("recovery, 2 series, 1 immediate, 1 delayed, 0 never behind, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-recovery.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::recovery::recovery_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_recovery_example_under_its_sibling_readings_matches_its_goldens() {
    // E-3 of the Round 30 enrolment. The same
    // constructed file under the comeback, closing,
    // cluster, crossings, deadlock, depths, distance,
    // opening, rally, reigns, spells, streak, and
    // tenure commands, the thirteen sibling goldens,
    // the pair standing both from behind under the
    // comeback command, both in a run at the closing,
    // both clustered under the cluster command, one
    // through and one short under the crossings
    // command, both deadlocked, both deep under the
    // depths command, both the distance under the
    // distance command, both from behind under the
    // opening command, both rally under the rally
    // command, both unbroken under the reigns command,
    // both unbroken under the spells command, both
    // strung under the streak command, and both behind
    // under the tenure command, so the round's
    // partings stand pinned over shipped data byte for
    // byte. No lead golden and no turns golden stands
    // over the pair, following the peak pair's
    // enrolment exactly.
    let source = examples().join("constructed-recovery.json");
    let source_arg = source.to_str().expect("utf8");
    for (command, golden_name, closing) in [
        (
            "comeback",
            "constructed-recovery-comebacks.txt",
            "comebacks, 2 series, 2 from behind, 0 from the front",
        ),
        (
            "closing",
            "constructed-recovery-closing.txt",
            "closing, 2 series, 2 in a run, 0 alone, 0 no winner",
        ),
        (
            "cluster",
            "constructed-recovery-cluster.txt",
            "cluster, 2 series, 2 clustered, 0 scattered, 0 no winner",
        ),
        (
            "crossings",
            "constructed-recovery-crossings.txt",
            "crossings, 2 series, 1 through, 1 short, 0 no winner",
        ),
        (
            "deadlock",
            "constructed-recovery-deadlock.txt",
            "deadlock, 2 series, 2 deadlocked, 0 clear, 0 no winner",
        ),
        (
            "depths",
            "constructed-recovery-depths.txt",
            "depths, 2 series, 2 deep, 0 matched, 0 shallow, 0 no winner",
        ),
        (
            "distance",
            "constructed-recovery-distance.txt",
            "distance, 2 series, 2 the distance, 0 without reply, 0 in between, 0 no winner",
        ),
        (
            "opening",
            "constructed-recovery-opening.txt",
            "opening, 2 series, 0 in a run, 0 alone, 2 from behind, 0 no winner",
        ),
        (
            "rally",
            "constructed-recovery-rally.txt",
            "rally, 2 series, 2 rally, 0 wire to wire, 0 no winner",
        ),
        (
            "reigns",
            "constructed-recovery-reigns.txt",
            "reigns, 2 series, 2 unbroken, 0 broken, 0 no winner",
        ),
        (
            "spells",
            "constructed-recovery-spells.txt",
            "spells, 2 series, 2 unbroken, 0 broken, 0 never behind, 0 no winner",
        ),
        (
            "streak",
            "constructed-recovery-streak.txt",
            "streak, 2 series, 2 strung, 0 single, 0 no winner",
        ),
        (
            "tenure",
            "constructed-recovery-tenure.txt",
            "tenure, 2 series, 0 ahead, 0 level, 2 behind, 0 no winner",
        ),
    ] {
        let out = run_ok(&[command, source_arg]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
    }
}

#[test]
fn the_championship_laststand_examples_match_their_goldens() {
    // E-1 of the Round 31 enrolment. The three
    // championships under the laststand command, the
    // standing championship carrying no section, the
    // survey carrying its three held series in section
    // form and the league two, pinned at the CLI and
    // at the library surface both, at the closings
    // DH-61's examples entry states.
    for (source_name, golden_name, closing) in [
        (
            "championship.json",
            "championship-laststand.txt",
            "laststand, 2 series, 0 held, 1 single, 1 without reply, 0 no winner",
        ),
        (
            "survey-championship.json",
            "survey-championship-laststand.txt",
            "laststand, 6 series, 3 held, 3 single, 0 without reply, 0 no winner",
        ),
        (
            "league-championship.json",
            "league-championship-laststand.txt",
            "laststand, 10 series, 2 held, 6 single, 2 without reply, 0 no winner",
        ),
    ] {
        let source = examples().join(source_name);
        let out = run_ok(&["laststand", source.to_str().expect("utf8")]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
        let (championship, defects) =
            deadheat::championship::load_championship_file(&examples().join(source_name));
        assert_eq!(defects, Vec::<String>::new());
        let rendered =
            deadheat::laststand::laststand_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        assert_eq!(rendered, golden, "{golden_name}");
    }
}

#[test]
fn the_constructed_laststand_example_matches_its_golden() {
    // E-2 of the Round 31 enrolment. The constructed
    // championship of DH-61, labelled as constructed in
    // its file names and its task texts and never
    // presented as recorded. Its first series stands
    // held at a last stand of two, and its second
    // stands single at a last stand of one below its
    // longest run of two, so the golden carries the
    // first series' section alone.
    let source = examples().join("constructed-laststand.json");
    let out = run_ok(&["laststand", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("constructed-laststand-laststand.txt"));
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed laststand drill one"));
    assert!(out.contains("last stand 2 over the decided record"));
    assert!(!out.contains("series 2,"));
    assert!(out
        .trim_end()
        .ends_with("laststand, 2 series, 1 held, 1 single, 0 without reply, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("constructed-laststand.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::laststand::laststand_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_constructed_laststand_example_under_its_sibling_readings_matches_its_goldens() {
    // E-3 of the Round 31 enrolment. The same
    // constructed file under the comeback, closing,
    // cluster, crossings, deadlock, depths, distance,
    // opening, rally, reigns, spells, streak, and
    // tenure commands, the thirteen sibling goldens,
    // the pair standing both from behind under the
    // comeback command, both in a run at the closing,
    // both clustered under the cluster command, both
    // short under the crossings command, both
    // deadlocked, both deep under the depths command,
    // both the distance under the distance command,
    // both from behind under the opening command, both
    // rally under the rally command, both unbroken
    // under the reigns command, one unbroken and one
    // broken under the spells command, both strung
    // under the streak command, and both behind under
    // the tenure command, so the round's partings stand
    // pinned over shipped data byte for byte. No lead
    // golden and no turns golden stands over the pair,
    // following the recovery pair's enrolment exactly.
    let source = examples().join("constructed-laststand.json");
    let source_arg = source.to_str().expect("utf8");
    for (command, golden_name, closing) in [
        (
            "comeback",
            "constructed-laststand-comebacks.txt",
            "comebacks, 2 series, 2 from behind, 0 from the front",
        ),
        (
            "closing",
            "constructed-laststand-closing.txt",
            "closing, 2 series, 2 in a run, 0 alone, 0 no winner",
        ),
        (
            "cluster",
            "constructed-laststand-cluster.txt",
            "cluster, 2 series, 2 clustered, 0 scattered, 0 no winner",
        ),
        (
            "crossings",
            "constructed-laststand-crossings.txt",
            "crossings, 2 series, 0 through, 2 short, 0 no winner",
        ),
        (
            "deadlock",
            "constructed-laststand-deadlock.txt",
            "deadlock, 2 series, 2 deadlocked, 0 clear, 0 no winner",
        ),
        (
            "depths",
            "constructed-laststand-depths.txt",
            "depths, 2 series, 2 deep, 0 matched, 0 shallow, 0 no winner",
        ),
        (
            "distance",
            "constructed-laststand-distance.txt",
            "distance, 2 series, 2 the distance, 0 without reply, 0 in between, 0 no winner",
        ),
        (
            "opening",
            "constructed-laststand-opening.txt",
            "opening, 2 series, 0 in a run, 0 alone, 2 from behind, 0 no winner",
        ),
        (
            "rally",
            "constructed-laststand-rally.txt",
            "rally, 2 series, 2 rally, 0 wire to wire, 0 no winner",
        ),
        (
            "reigns",
            "constructed-laststand-reigns.txt",
            "reigns, 2 series, 2 unbroken, 0 broken, 0 no winner",
        ),
        (
            "spells",
            "constructed-laststand-spells.txt",
            "spells, 2 series, 1 unbroken, 1 broken, 0 never behind, 0 no winner",
        ),
        (
            "streak",
            "constructed-laststand-streak.txt",
            "streak, 2 series, 2 strung, 0 single, 0 no winner",
        ),
        (
            "tenure",
            "constructed-laststand-tenure.txt",
            "tenure, 2 series, 0 ahead, 0 level, 2 behind, 0 no winner",
        ),
    ] {
        let out = run_ok(&[command, source_arg]);
        let golden = read_text(&examples().join(golden_name));
        assert_eq!(out, golden, "{golden_name}");
        assert!(out.trim_end().ends_with(closing), "{golden_name}");
    }
}

#[test]
fn the_survey_championship_matches_its_firststand_golden() {
    // The Round 32 enrolment. The survey championship
    // under the firststand command standing byte for
    // byte as its firststand golden stands, at the
    // closing DH-63's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // Z-1, Z-2, Z-3, Z-4, Z-5, Z-7, and Z-8, the survey
    // fields moving under each, and stands under Z-6,
    // the survey carrying no series without reply.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["firststand", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-firststand.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("firststand, 6 series, 2 held, 4 single, 0 without reply, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::firststand::firststand_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_firststand_golden() {
    // The Round 32 enrolment. The league championship
    // under the firststand command standing byte for
    // byte as its firststand golden stands, at the
    // closing DH-63's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family, the league fields
    // moving under each, its two series without reply
    // carrying the Z-6 fall.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["firststand", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-firststand.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("firststand, 10 series, 3 held, 5 single, 2 without reply, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::firststand::firststand_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_firststand_golden_matches_the_library_report() {
    // The Round 32 enrolment. The golden census pin
    // of the firststand reading, standing over the
    // twenty three enrolled championships, each
    // firststand golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of firststand goldens in the
    // examples directory standing at twenty three.
    // It falls under every variant of the family, each
    // variant moving the reports of at least three
    // enrolled championships.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-firststand.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 23);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::firststand::firststand_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-firststand.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_firststrike_golden() {
    // The Round 33 enrolment. The survey championship
    // under the firststrike command standing byte for
    // byte as its firststrike golden stands, at the
    // closing DH-65's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // AA-1, AA-2, AA-3, AA-5, AA-6, AA-7, and AA-8, the
    // survey fields moving under each, and stands under
    // AA-4, no survey strike standing at two for the
    // raised cut to move.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["firststrike", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-firststrike.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("firststrike, 6 series, 3 in a run, 3 alone, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::firststrike::firststrike_report(&championship.expect("a championship"))
            .join("\n")
            + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_firststrike_golden() {
    // The Round 33 enrolment. The league championship
    // under the firststrike command standing byte for
    // byte as its firststrike golden stands, at the
    // closing DH-65's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family, the league fields
    // moving under each.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["firststrike", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-firststrike.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("firststrike, 10 series, 7 in a run, 3 alone, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::firststrike::firststrike_report(&championship.expect("a championship"))
            .join("\n")
            + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_firststrike_golden_matches_the_library_report() {
    // The Round 33 enrolment. The golden census pin
    // of the firststrike reading, standing over the
    // twenty four enrolled championships, each
    // firststrike golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of firststrike goldens in the
    // examples directory standing at twenty four.
    // It falls under every variant of the family, each
    // variant moving the reports of at least three
    // enrolled championships.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-firststrike.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 24);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::firststrike::firststrike_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-firststrike.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_firstreign_golden() {
    // The Round 34 enrolment. The survey championship
    // under the firstreign command standing byte for
    // byte as its firstreign golden stands, at the
    // closing DH-67's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family, the survey fields
    // moving under each.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["firstreign", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-firstreign.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("firstreign, 6 series, 3 held, 3 single, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::firstreign::firstreign_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_firstreign_golden() {
    // The Round 34 enrolment. The league championship
    // under the firstreign command standing byte for
    // byte as its firstreign golden stands, at the
    // closing DH-67's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family, the league fields
    // moving under each.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["firstreign", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-firstreign.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("firstreign, 10 series, 5 held, 5 single, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::firstreign::firstreign_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_firstreign_golden_matches_the_library_report() {
    // The Round 34 enrolment. The golden census pin
    // of the firstreign reading, standing over the
    // twenty five enrolled championships, each
    // firstreign golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of firstreign goldens in the
    // examples directory standing at twenty five.
    // It falls under every variant of the family, each
    // variant moving the reports of at least three
    // enrolled championships.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-firstreign.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 25);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::firstreign::firstreign_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-firstreign.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_lastreign_golden() {
    // The Round 35 enrolment. The survey championship
    // under the lastreign command standing byte for
    // byte as its lastreign golden stands, at the
    // closing DH-69's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family, the survey fields
    // moving under each.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["lastreign", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-lastreign.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("lastreign, 6 series, 4 held, 2 single, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::lastreign::lastreign_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_lastreign_golden() {
    // The Round 35 enrolment. The league championship
    // under the lastreign command standing byte for
    // byte as its lastreign golden stands, at the
    // closing DH-69's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family, the league fields
    // moving under each.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["lastreign", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-lastreign.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("lastreign, 10 series, 6 held, 4 single, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::lastreign::lastreign_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_lastreign_golden_matches_the_library_report() {
    // The Round 35 enrolment. The golden census pin
    // of the lastreign reading, standing over the
    // twenty six enrolled championships, each
    // lastreign golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of lastreign goldens in the
    // examples directory standing at twenty six.
    // It falls under every variant of the family, each
    // variant moving the reports of at least three
    // enrolled championships.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-lastreign.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 26);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::lastreign::lastreign_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-lastreign.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_leadchanges_golden() {
    // The Round 36 enrolment. The survey championship
    // under the leadchanges command standing byte for
    // byte as its leadchanges golden stands, at the
    // closing DH-71's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family but DD-7, the
    // survey fields moving under each of the
    // seven, and under DD-7 the survey changes
    // standing at the coarsened count and the
    // render standing unmoved there.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["leadchanges", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-leadchanges.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("leadchanges, 6 series, 2 swung, 2 turned, 2 never behind, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::leadchanges::leadchanges_report(&championship.expect("a championship"))
            .join("\n")
            + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_leadchanges_golden() {
    // The Round 36 enrolment. The league championship
    // under the leadchanges command standing byte for
    // byte as its leadchanges golden stands, at the
    // closing DH-71's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family, the league fields
    // moving under each.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["leadchanges", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-leadchanges.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("leadchanges, 10 series, 1 swung, 4 turned, 5 never behind, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::leadchanges::leadchanges_report(&championship.expect("a championship"))
            .join("\n")
            + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_leadchanges_golden_matches_the_library_report() {
    // The Round 36 enrolment. The golden census pin
    // of the leadchanges reading, standing over the
    // twenty seven enrolled championships, each
    // leadchanges golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of leadchanges goldens in the
    // examples directory standing at twenty seven.
    // It falls under every variant of the family, each
    // variant moving the reports of at least six
    // enrolled championships.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
        "constructed-leadchanges",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-leadchanges.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 27);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::leadchanges::leadchanges_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-leadchanges.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_outset_golden() {
    // The Round 37 enrolment. The survey championship
    // under the outset command standing byte for
    // byte as its outset golden stands, at the
    // closing DH-73's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // EE-2, EE-5, EE-6, and EE-8, the survey fields
    // moving under each, and stands under EE-1,
    // EE-3, EE-4, and EE-7, the survey render
    // standing as before under each.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["outset", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-outset.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("outset, 6 series, 4 reign longer, 0 spell longer, 2 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::outset::outset_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_outset_golden() {
    // The Round 37 enrolment. The league championship
    // under the outset command standing byte for
    // byte as its outset golden stands, at the
    // closing DH-73's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // EE-2, EE-3, EE-4, EE-5, EE-6, EE-7, and
    // EE-8, the league fields moving under each,
    // and stands under EE-1, the first spell
    // standing at the longest spell at every
    // standing series and the league render
    // standing as before under it.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["outset", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-outset.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("outset, 10 series, 6 reign longer, 1 spell longer, 3 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::outset::outset_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_outset_golden_matches_the_library_report() {
    // The Round 37 enrolment. The golden census pin
    // of the outset reading, standing over the
    // twenty eight enrolled championships, each
    // outset golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of outset goldens in the
    // examples directory standing at twenty eight.
    // It falls under every variant of the family,
    // each variant moving at least one enrolled
    // championship's report, EE-1 moving the
    // constructed outset render alone and the
    // widest of them moving twenty five renders.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
        "constructed-leadchanges",
        "constructed-outset",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-outset.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 28);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered = deadheat::outset::outset_report(&championship.expect("a championship"))
            .join("\n")
            + "\n";
        let golden = read_text(&examples().join(format!("{stem}-outset.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_tail_golden() {
    // The Round 38 enrolment. The survey championship
    // under the tail command standing byte for
    // byte as its tail golden stands, at the
    // closing DH-75's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // FF-2, FF-5, FF-6, FF-7, and FF-8, the survey fields
    // moving under each, and stands under FF-1,
    // FF-3, and FF-4, the survey render
    // standing as before under each.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["tail", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-tail.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("tail, 6 series, 4 reign longer, 0 spell longer, 2 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::tail::tail_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_tail_golden() {
    // The Round 38 enrolment. The league championship
    // under the tail command standing byte for
    // byte as its tail golden stands, at the
    // closing DH-75's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // FF-1, FF-3, FF-4, FF-5, FF-6, and FF-8, the league fields
    // moving under each, and stands under FF-2
    // and FF-7, the league render standing as
    // before under each.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["tail", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-tail.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("tail, 10 series, 8 reign longer, 0 spell longer, 2 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered =
        deadheat::tail::tail_report(&championship.expect("a championship")).join("\n") + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_tail_golden_matches_the_library_report() {
    // The Round 38 enrolment. The golden census pin
    // of the tail reading, standing over the
    // twenty nine enrolled championships, each
    // tail golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of tail goldens in the
    // examples directory standing at twenty nine.
    // It falls under every variant of the family,
    // each variant moving at least one enrolled
    // championship's report.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
        "constructed-leadchanges",
        "constructed-outset",
        "constructed-tail",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-tail.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 29);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::tail::tail_report(&championship.expect("a championship")).join("\n") + "\n";
        let golden = read_text(&examples().join(format!("{stem}-tail.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_crosshead_golden() {
    // The Round 39 enrolment. The survey championship
    // under the crosshead command standing byte for
    // byte as its crosshead golden stands, at the
    // closing DH-77's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // GG-2, GG-5, GG-6, GG-7, and GG-8, the survey fields
    // moving under each, and stands under GG-1,
    // GG-3, and GG-4, the survey render
    // standing as before under each.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["crosshead", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-crosshead.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("crosshead, 6 series, 4 reign longer, 0 spell longer, 2 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::crosshead::crosshead_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_crosshead_golden() {
    // The Round 39 enrolment. The league championship
    // under the crosshead command standing byte for
    // byte as its crosshead golden stands, at the
    // closing DH-77's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // GG-1, GG-2, GG-3, GG-4, GG-5, GG-6, GG-7, and GG-8, the league fields
    // moving under each.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["crosshead", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-crosshead.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("crosshead, 10 series, 7 reign longer, 0 spell longer, 3 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::crosshead::crosshead_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_crosshead_golden_matches_the_library_report() {
    // The Round 39 enrolment. The golden census pin
    // of the crosshead reading, standing over the
    // thirty enrolled championships, each
    // crosshead golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of crosshead goldens in the
    // examples directory standing at thirty.
    // It falls under every variant of the family,
    // each variant moving at least one enrolled
    // championship's report.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
        "constructed-leadchanges",
        "constructed-outset",
        "constructed-tail",
        "constructed-crosshead",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-crosshead.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 30);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::crosshead::crosshead_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-crosshead.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_crosstail_golden() {
    // The Round 40 enrolment. The survey championship
    // under the crosstail command standing byte for
    // byte as its crosstail golden stands, at the
    // closing DH-79's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // HH-2, HH-5, HH-6, HH-7, and HH-8, the survey fields
    // moving under each, and stands under HH-1,
    // HH-3, and HH-4, the survey render
    // standing as before under each.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["crosstail", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-crosstail.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("crosstail, 6 series, 4 reign longer, 0 spell longer, 2 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::crosstail::crosstail_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_crosstail_golden() {
    // The Round 40 enrolment. The league championship
    // under the crosstail command standing byte for
    // byte as its crosstail golden stands, at the
    // closing DH-79's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // HH-3, HH-4, HH-5, HH-6, HH-7, and HH-8, the league fields
    // moving under each, and stands under HH-1
    // and HH-2, the league render standing as
    // before under each.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["crosstail", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-crosstail.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("crosstail, 10 series, 7 reign longer, 1 spell longer, 2 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::crosstail::crosstail_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_crosstail_golden_matches_the_library_report() {
    // The Round 40 enrolment. The golden census pin
    // of the crosstail reading, standing over the
    // thirty one enrolled championships, each
    // crosstail golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of crosstail goldens in the
    // examples directory standing at thirty one.
    // It falls under every variant of the family,
    // each variant moving at least one enrolled
    // championship's report.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
        "constructed-leadchanges",
        "constructed-outset",
        "constructed-tail",
        "constructed-crosshead",
        "constructed-crosstail",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-crosstail.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 31);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::crosstail::crosstail_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-crosstail.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_firstspell_golden() {
    // The Round 41 enrolment. The survey championship
    // under the firstspell command standing byte for
    // byte as its firstspell golden stands, at the
    // closing DH-81's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // JJ-3, JJ-5, JJ-6, JJ-7, and JJ-8, the survey fields
    // moving under each, and stands under JJ-1,
    // JJ-2, and JJ-4, the survey render
    // standing as before under each.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["firstspell", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-firstspell.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("firstspell, 6 series, 0 held, 4 single, 2 never behind, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::firstspell::firstspell_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_firstspell_golden() {
    // The Round 41 enrolment. The league championship
    // under the firstspell command standing byte for
    // byte as its firstspell golden stands, at the
    // closing DH-81's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // JJ-2, JJ-3, JJ-4, JJ-5, JJ-6, JJ-7, and JJ-8, the league fields
    // moving under each, and stands under JJ-1,
    // the league render standing as
    // before under it.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["firstspell", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-firstspell.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("firstspell, 10 series, 1 held, 4 single, 5 never behind, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::firstspell::firstspell_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_firstspell_golden_matches_the_library_report() {
    // The Round 41 enrolment. The golden census pin
    // of the firstspell reading, standing over the
    // thirty two enrolled championships, each
    // firstspell golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of firstspell goldens in the
    // examples directory standing at thirty two.
    // It falls under every variant of the family,
    // each variant moving at least one enrolled
    // championship's report.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
        "constructed-leadchanges",
        "constructed-outset",
        "constructed-tail",
        "constructed-crosshead",
        "constructed-crosstail",
        "constructed-firstspell",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-firstspell.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 32);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::firstspell::firstspell_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-firstspell.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_lastspell_golden() {
    // The Round 42 enrolment. The survey championship
    // under the lastspell command standing byte for
    // byte as its lastspell golden stands, at the
    // closing DH-83's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // KK-3, KK-5, KK-6, KK-7, and KK-8, the survey fields
    // moving under each, and stands under KK-1,
    // KK-2, and KK-4, the survey render
    // standing as before under each.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["lastspell", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-lastspell.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("lastspell, 6 series, 0 held, 4 single, 2 never behind, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::lastspell::lastspell_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_lastspell_golden() {
    // The Round 42 enrolment. The league championship
    // under the lastspell command standing byte for
    // byte as its lastspell golden stands, at the
    // closing DH-83's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family, the league fields
    // moving under each.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["lastspell", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-lastspell.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("lastspell, 10 series, 0 held, 5 single, 5 never behind, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::lastspell::lastspell_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_lastspell_golden_matches_the_library_report() {
    // The Round 42 enrolment. The golden census pin
    // of the lastspell reading, standing over the
    // thirty three enrolled championships, each
    // lastspell golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of lastspell goldens in the
    // examples directory standing at thirty three.
    // It falls under every variant of the family,
    // each variant moving at least one enrolled
    // championship's report.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
        "constructed-leadchanges",
        "constructed-outset",
        "constructed-tail",
        "constructed-crosshead",
        "constructed-crosstail",
        "constructed-firstspell",
        "constructed-lastspell",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-lastspell.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 33);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::lastspell::lastspell_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-lastspell.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}
#[test]
fn the_survey_championship_matches_its_firstclash_golden() {
    // The Round 43 enrolment. The survey championship
    // under the firstclash command standing byte for
    // byte as its firstclash golden stands, at the
    // closing DH-85's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // LL-1, LL-2, LL-4, LL-5, LL-6, LL-7, and LL-8, the
    // survey fields moving under each, and stands
    // under LL-3, the survey render standing as
    // before under it.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["firstclash", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-firstclash.txt"));
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "firstclash, 6 series, 3 strike longer, 1 stand longer, 2 matched, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::firstclash::firstclash_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_firstclash_golden() {
    // The Round 43 enrolment. The league championship
    // under the firstclash command standing byte for
    // byte as its firstclash golden stands, at the
    // closing DH-85's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // LL-1, LL-2, LL-3, LL-4, LL-5, LL-6, and LL-7, the
    // league fields moving under each, and stands
    // under LL-8, the league render standing as
    // before under it.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["firstclash", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-firstclash.txt"));
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "firstclash, 10 series, 5 strike longer, 1 stand longer, 4 matched, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::firstclash::firstclash_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_firstclash_golden_matches_the_library_report() {
    // The Round 43 enrolment. The golden census pin
    // of the firstclash reading, standing over the
    // thirty four enrolled championships, each
    // firstclash golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of firstclash goldens in the
    // examples directory standing at thirty four.
    // It falls under every variant of the family,
    // each variant moving at least one enrolled
    // championship's report.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
        "constructed-leadchanges",
        "constructed-outset",
        "constructed-tail",
        "constructed-crosshead",
        "constructed-crosstail",
        "constructed-firstclash",
        "constructed-firstspell",
        "constructed-lastspell",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-firstclash.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 34);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::firstclash::firstclash_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-firstclash.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_lastclash_golden() {
    // The Round 44 enrolment. The survey championship
    // under the lastclash command standing byte for
    // byte as its lastclash golden stands, at the
    // closing DH-87's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // MM-1, MM-2, MM-3, MM-4, MM-5, MM-6, and MM-7, the
    // survey fields moving under each, and stands
    // under MM-8, the survey render standing as
    // before under it.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["lastclash", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-lastclash.txt"));
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "lastclash, 6 series, 2 closing longer, 2 stand longer, 2 matched, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::lastclash::lastclash_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_lastclash_golden() {
    // The Round 44 enrolment. The league championship
    // under the lastclash command standing byte for
    // byte as its lastclash golden stands, at the
    // closing DH-87's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // MM-1, MM-3, MM-4, MM-5, MM-6, and MM-7, the
    // league fields moving under each, and stands
    // under MM-2 and MM-8, the league render standing
    // as before under each.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["lastclash", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-lastclash.txt"));
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "lastclash, 10 series, 6 closing longer, 1 stand longer, 3 matched, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::lastclash::lastclash_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_lastclash_golden_matches_the_library_report() {
    // The Round 44 enrolment. The golden census pin
    // of the lastclash reading, standing over the
    // thirty five enrolled championships, each
    // lastclash golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of lastclash goldens in the
    // examples directory standing at thirty five.
    // It falls under every variant of the family,
    // each variant moving at least one enrolled
    // championship's report.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
        "constructed-leadchanges",
        "constructed-outset",
        "constructed-tail",
        "constructed-crosshead",
        "constructed-crosstail",
        "constructed-firstclash",
        "constructed-lastclash",
        "constructed-firstspell",
        "constructed-lastspell",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-lastclash.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 35);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::lastclash::lastclash_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-lastclash.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_crossclash_golden() {
    // The Round 45 enrolment. The survey championship
    // under the crossclash command standing byte for
    // byte as its crossclash golden stands, at the
    // closing DH-89's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // NN-1, NN-2, NN-4, NN-5, NN-6, and NN-7, the
    // survey fields moving under each, and stands
    // under NN-3 and NN-8, the first reigns and the
    // longest stands classing the survey series as
    // their first strikes and their last stands do
    // there.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["crossclash", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-crossclash.txt"));
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "crossclash, 6 series, 3 strike longer, 2 stand longer, 1 matched, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::crossclash::crossclash_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_crossclash_golden() {
    // The Round 45 enrolment. The league championship
    // under the crossclash command standing byte for
    // byte as its crossclash golden stands, at the
    // closing DH-89's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family, each variant
    // moving at least one league field there.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["crossclash", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-crossclash.txt"));
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "crossclash, 10 series, 6 strike longer, 1 stand longer, 3 matched, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::crossclash::crossclash_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_crossclash_golden_matches_the_library_report() {
    // The Round 45 enrolment. The golden census pin
    // of the crossclash reading, standing over the
    // thirty six enrolled championships, each
    // crossclash golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of crossclash goldens in the
    // examples directory standing at thirty six.
    // It falls under every variant of the family,
    // each variant moving at least one enrolled
    // championship's report.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossclash",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
        "constructed-leadchanges",
        "constructed-outset",
        "constructed-tail",
        "constructed-crosshead",
        "constructed-crosstail",
        "constructed-firstclash",
        "constructed-lastclash",
        "constructed-firstspell",
        "constructed-lastspell",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-crossclash.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 36);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::crossclash::crossclash_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-crossclash.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_tailclash_golden() {
    // The Round 46 enrolment. The survey championship
    // under the tailclash command standing byte for
    // byte as its tailclash golden stands, at the
    // closing DH-91's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family, the closing moving
    // under OO-2, OO-3, OO-4, OO-5, OO-7, and OO-8
    // there and the sections moving under OO-1 and
    // OO-6.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["tailclash", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-tailclash.txt"));
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "tailclash, 6 series, 3 closing longer, 1 stand longer, 2 matched, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::tailclash::tailclash_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_tailclash_golden() {
    // The Round 46 enrolment. The league championship
    // under the tailclash command standing byte for
    // byte as its tailclash golden stands, at the
    // closing DH-91's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // OO-1, OO-3, OO-4, OO-5, OO-6, and OO-7, the
    // league fields moving under each, and stands
    // under OO-2 and OO-8, the last stands and the
    // longest stands classing the league series as
    // their first stands do there.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["tailclash", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-tailclash.txt"));
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "tailclash, 10 series, 6 closing longer, 1 stand longer, 3 matched, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::tailclash::tailclash_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_tailclash_golden_matches_the_library_report() {
    // The Round 46 enrolment. The golden census pin
    // of the tailclash reading, standing over the
    // thirty seven enrolled championships, each
    // tailclash golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of tailclash goldens in the
    // examples directory standing at thirty seven.
    // It falls under every variant of the family,
    // each variant moving at least one enrolled
    // championship's report.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossclash",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
        "constructed-leadchanges",
        "constructed-outset",
        "constructed-tail",
        "constructed-tailclash",
        "constructed-crosshead",
        "constructed-crosstail",
        "constructed-firstclash",
        "constructed-lastclash",
        "constructed-firstspell",
        "constructed-lastspell",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-tailclash.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 37);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered =
            deadheat::tailclash::tailclash_report(&championship.expect("a championship"))
                .join("\n")
                + "\n";
        let golden = read_text(&examples().join(format!("{stem}-tailclash.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}
#[test]
fn the_survey_championship_matches_its_endclash_golden() {
    // The Round 47 enrolment. The survey championship
    // under the endclash command standing byte for
    // byte as its endclash golden stands, at the
    // closing DH-93's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family, the closing moving
    // under PP-1, PP-2, PP-3, PP-4, PP-5, PP-7, and
    // PP-8 there and the sections moving under PP-6.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["endclash", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-endclash.txt"));
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "endclash, 6 series, 2 strike longer, 3 closing longer, 1 matched, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::endclash::endclash_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_endclash_golden() {
    // The Round 47 enrolment. The league championship
    // under the endclash command standing byte for
    // byte as its endclash golden stands, at the
    // closing DH-93's examples entry states, the
    // command surface and the library surface both
    // asserted over the same file. It falls under
    // every variant of the family, the league fields
    // moving under PP-1, PP-2, PP-3, PP-4, PP-7, and
    // PP-8 there, the sections standing exchanged
    // under PP-5 where its closing stands as before,
    // and the sections moving under PP-6.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["endclash", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-endclash.txt"));
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "endclash, 10 series, 3 strike longer, 3 closing longer, 4 matched, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::endclash::endclash_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn every_enrolled_endclash_golden_matches_the_library_report() {
    // The Round 47 enrolment. The golden census pin
    // of the endclash reading, standing over the
    // thirty eight enrolled championships, each
    // endclash golden standing byte for byte as the
    // library report over its championship renders,
    // and the count of endclash goldens in the
    // examples directory standing at thirty eight.
    // It falls under every variant of the family,
    // each variant moving at least one enrolled
    // championship's report.
    let stems = [
        "championship",
        "survey-championship",
        "league-championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossclash",
        "constructed-crossings",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-laststand",
        "constructed-lead",
        "constructed-opening",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tenure",
        "constructed-turns",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-firstreign",
        "constructed-lastreign",
        "constructed-leadchanges",
        "constructed-outset",
        "constructed-tail",
        "constructed-tailclash",
        "constructed-crosshead",
        "constructed-crosstail",
        "constructed-firstclash",
        "constructed-lastclash",
        "constructed-firstspell",
        "constructed-lastspell",
        "constructed-endclash",
    ];
    let mut count = 0;
    for entry in std::fs::read_dir(examples()).expect("the examples directory") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with("-endclash.txt") {
            count += 1;
        }
    }
    assert_eq!(count, 38);
    for stem in stems {
        let (championship, defects) = deadheat::championship::load_championship_file(
            &examples().join(format!("{stem}.json")),
        );
        assert_eq!(defects, Vec::<String>::new(), "{stem}");
        let rendered = deadheat::endclash::endclash_report(&championship.expect("a championship"))
            .join("\n")
            + "\n";
        let golden = read_text(&examples().join(format!("{stem}-endclash.txt")));
        assert_eq!(rendered, golden, "{stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_standclash_golden() {
    // The Round 49 enrolment. The survey
    // championship under the standclash
    // command standing byte for byte as its
    // standclash golden stands, at the closing
    // DH-97's examples entry states, the
    // command surface and the library surface
    // both asserted over the same file. Fails
    // under RR-1, RR-2, RR-3, RR-4, RR-5,
    // RR-6, and RR-7, the closing runs, the
    // first strikes, the last reigns, the
    // first spells, the exchange, the sections
    // standing for the first longer series,
    // and the longest stands in the first
    // figures' place moving the rendered
    // report there. Passes under RR-8, the
    // longest stands classing the survey
    // series as their last stands do and the
    // golden standing as before.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["standclash", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-standclash.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("standclash, 6 series, 0 first longer, 1 last longer, 5 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::standclash::standclash_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_standclash_golden() {
    // The Round 49 enrolment. The league
    // championship under the standclash
    // command standing byte for byte as its
    // standclash golden stands, at the closing
    // DH-97's examples entry states, the
    // command surface and the library surface
    // both asserted over the same file. Fails
    // under RR-1, RR-2, RR-3, RR-4, RR-5,
    // RR-6, and RR-8, the closing runs, the
    // first strikes, the last reigns, the
    // first spells, the exchange, the sections
    // standing for the first longer series,
    // and the longest stands in the second
    // figures' place moving the rendered
    // report there. Passes under RR-7, the
    // longest stands classing the league
    // series as their first stands do and the
    // golden standing as before.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["standclash", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-standclash.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("standclash, 10 series, 1 first longer, 0 last longer, 9 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::standclash::standclash_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_golden_census_covers_thirty_nine_standclash_goldens() {
    // The Round 49 enrolment. The golden
    // census over the thirty nine enrolled
    // stems, the count of standclash goldens
    // standing at thirty nine, one for each
    // enrolled championship, the constructed
    // standclash championship standing last
    // among them, each golden standing byte
    // for byte as the standclash command
    // renders its championship. Fails under
    // RR-1, RR-2, RR-3, RR-4, RR-5, RR-6,
    // RR-7, and RR-8, one golden at least
    // standing apart from the report its
    // command renders under each of the
    // eight.
    let stems = [
        "championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossclash",
        "constructed-crosshead",
        "constructed-crossings",
        "constructed-crosstail",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-endclash",
        "constructed-firstclash",
        "constructed-firstreign",
        "constructed-firstspell",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-lastclash",
        "constructed-lastreign",
        "constructed-lastspell",
        "constructed-laststand",
        "constructed-lead",
        "constructed-leadchanges",
        "constructed-opening",
        "constructed-outset",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tail",
        "constructed-tailclash",
        "constructed-tenure",
        "constructed-turns",
        "league-championship",
        "survey-championship",
        "constructed-standclash",
    ];
    assert_eq!(stems.len(), 39);
    let mut goldens = 0;
    for entry in std::fs::read_dir(examples()).expect("read examples") {
        let entry = entry.expect("entry");
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with("-standclash.txt") {
            goldens += 1;
        }
    }
    assert_eq!(goldens, 39);
    for stem in stems {
        let golden = read_text(&examples().join(format!("{stem}-standclash.txt")));
        let source = examples().join(format!("{stem}.json"));
        let out = run_ok(&["standclash", source.to_str().expect("utf8")]);
        assert_eq!(out, golden, "standclash golden for {stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_runbalance_golden() {
    // The Round 50 enrolment. The survey
    // championship under the runbalance
    // command standing byte for byte as its
    // runbalance golden stands, at the closing
    // DH-99's examples entry states, the
    // command surface and the library surface
    // both asserted over the same file. Fails
    // under SS-1, SS-2, SS-3, SS-4, SS-5,
    // SS-6, SS-7, and SS-8, the closing runs,
    // the first strikes, the last reigns, the
    // first spells, the exchange, the sections
    // standing for the streak longer series,
    // the longest reigns, and the longest
    // spells moving the rendered report there.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["runbalance", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-runbalance.txt"));
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "runbalance, 6 series, 4 streak longer, 1 cluster longer, 1 matched, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::runbalance::runbalance_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_runbalance_golden() {
    // The Round 50 enrolment. The league
    // championship under the runbalance
    // command standing byte for byte as its
    // runbalance golden stands, at the closing
    // DH-99's examples entry states, the
    // command surface and the library surface
    // both asserted over the same file. Fails
    // under SS-1, SS-2, SS-3, SS-4, SS-5,
    // SS-6, SS-7, and SS-8, the closing runs,
    // the first strikes, the last reigns, the
    // first spells, the exchange, the sections
    // standing for the streak longer series,
    // the longest reigns, and the longest
    // spells moving the rendered report there.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["runbalance", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-runbalance.txt"));
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "runbalance, 10 series, 8 streak longer, 0 cluster longer, 2 matched, 0 no winner"
    ));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::runbalance::runbalance_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_golden_census_covers_forty_runbalance_goldens() {
    // The Round 50 enrolment. The golden
    // census over the forty enrolled
    // stems, the count of runbalance goldens
    // standing at forty, one for each
    // enrolled championship, the constructed
    // runbalance championship standing last
    // among them, each golden standing byte
    // for byte as the runbalance command
    // renders its championship. Fails under
    // SS-1, SS-2, SS-3, SS-4, SS-5, SS-6,
    // SS-7, and SS-8, one golden at least
    // standing apart from the report its
    // command renders under each of the
    // eight.
    let stems = [
        "championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossclash",
        "constructed-crosshead",
        "constructed-crossings",
        "constructed-crosstail",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-endclash",
        "constructed-firstclash",
        "constructed-firstreign",
        "constructed-firstspell",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-lastclash",
        "constructed-laststand",
        "constructed-lastreign",
        "constructed-lastspell",
        "constructed-lead",
        "constructed-leadchanges",
        "constructed-opening",
        "constructed-outset",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tail",
        "constructed-tailclash",
        "constructed-tenure",
        "constructed-turns",
        "league-championship",
        "survey-championship",
        "constructed-standclash",
        "constructed-runbalance",
    ];
    assert_eq!(stems.len(), 40);
    let mut goldens = 0;
    for entry in std::fs::read_dir(examples()).expect("read examples") {
        let entry = entry.expect("entry");
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with("-runbalance.txt") {
            goldens += 1;
        }
    }
    assert_eq!(goldens, 40);
    for stem in stems {
        let golden = read_text(&examples().join(format!("{stem}-runbalance.txt")));
        let source = examples().join(format!("{stem}.json"));
        let out = run_ok(&["runbalance", source.to_str().expect("utf8")]);
        assert_eq!(out, golden, "runbalance golden for {stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_reignends_golden() {
    // The Round 51 enrolment. The survey
    // championship under the reignends
    // command standing byte for byte as its
    // reignends golden stands, at the closing
    // DH-101's examples entry states, the
    // command surface and the library surface
    // both asserted over the same file. Fails
    // under TT-1, TT-2, TT-3, TT-4, TT-5,
    // TT-6, TT-7, and TT-8, the closing runs,
    // the first spells, the longest reigns,
    // the longest spells, the exchange, the
    // sections standing for the first longer
    // series, the first strikes, and the last
    // spells moving the rendered report there.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["reignends", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-reignends.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("reignends, 6 series, 0 first longer, 1 last longer, 5 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::reignends::reignends_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_reignends_golden() {
    // The Round 51 enrolment. The league
    // championship under the reignends
    // command standing byte for byte as its
    // reignends golden stands, at the closing
    // DH-101's examples entry states, the
    // command surface and the library surface
    // both asserted over the same file. Fails
    // under TT-1, TT-2, TT-3, TT-4, TT-5,
    // TT-6, TT-7, and TT-8, the closing runs,
    // the first spells, the longest reigns,
    // the longest spells, the exchange, the
    // sections standing for the first longer
    // series, the first strikes, and the last
    // spells moving the rendered report there.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["reignends", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-reignends.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("reignends, 10 series, 1 first longer, 2 last longer, 7 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::reignends::reignends_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_golden_census_covers_forty_one_reignends_goldens() {
    // The Round 51 enrolment. The golden
    // census over the forty one enrolled
    // stems, the count of reignends goldens
    // standing at forty one, one for each
    // enrolled championship, the constructed
    // reignends championship standing last
    // among them, each golden standing byte
    // for byte as the reignends command
    // renders its championship. Fails under
    // TT-1, TT-2, TT-3, TT-4, TT-5, TT-6,
    // TT-7, and TT-8, one golden at least
    // standing apart from the report its
    // command renders under each of the
    // eight.
    let stems = [
        "championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossclash",
        "constructed-crosshead",
        "constructed-crossings",
        "constructed-crosstail",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-endclash",
        "constructed-firstclash",
        "constructed-firstreign",
        "constructed-firstspell",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-lastclash",
        "constructed-laststand",
        "constructed-lastreign",
        "constructed-lastspell",
        "constructed-lead",
        "constructed-leadchanges",
        "constructed-opening",
        "constructed-outset",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tail",
        "constructed-tailclash",
        "constructed-tenure",
        "constructed-turns",
        "league-championship",
        "survey-championship",
        "constructed-standclash",
        "constructed-runbalance",
        "constructed-reignends",
    ];
    assert_eq!(stems.len(), 41);
    let mut goldens = 0;
    for entry in std::fs::read_dir(examples()).expect("read examples") {
        let entry = entry.expect("entry");
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with("-reignends.txt") {
            goldens += 1;
        }
    }
    assert_eq!(goldens, 41);
    for stem in stems {
        let golden = read_text(&examples().join(format!("{stem}-reignends.txt")));
        let source = examples().join(format!("{stem}.json"));
        let out = run_ok(&["reignends", source.to_str().expect("utf8")]);
        assert_eq!(out, golden, "reignends golden for {stem}");
    }
}

#[test]
fn the_survey_championship_matches_its_spellends_golden() {
    // The Round 52 enrolment. The survey
    // championship under the spellends
    // command standing byte for byte as its
    // spellends golden stands, at the closing
    // DH-103's examples entry states, the
    // command surface and the library surface
    // both asserted over the same file. Fails
    // under UU-1, UU-2, UU-4, UU-7, and UU-8,
    // the closing runs, the first reigns, the
    // longest reigns, the first strikes, and
    // the last reigns moving the rendered
    // report there. Passes under UU-3, the
    // longest spells standing at the first
    // spells over the survey six. Passes
    // under UU-5, matched standing unchanged
    // under the exchange. Passes under UU-6,
    // no series standing first longer for a
    // section to stand for.
    let source = examples().join("survey-championship.json");
    let out = run_ok(&["spellends", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("survey-championship-spellends.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("spellends, 6 series, 0 first longer, 0 last longer, 6 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("survey-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::spellends::spellends_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_league_championship_matches_its_spellends_golden() {
    // The Round 52 enrolment. The league
    // championship under the spellends
    // command standing byte for byte as its
    // spellends golden stands, at the closing
    // DH-103's examples entry states, the
    // command surface and the library surface
    // both asserted over the same file. Fails
    // under UU-1, UU-2, UU-4, UU-5, UU-6,
    // UU-7, and UU-8, the closing runs, the
    // first reigns, the longest reigns, the
    // exchange, the sections standing for the
    // first longer series, the first strikes,
    // and the last reigns moving the rendered
    // report there. Passes under UU-3, the
    // longest spells standing at the first
    // spells over the league ten and no
    // section standing either way.
    let source = examples().join("league-championship.json");
    let out = run_ok(&["spellends", source.to_str().expect("utf8")]);
    let golden = read_text(&examples().join("league-championship-spellends.txt"));
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("spellends, 10 series, 1 first longer, 0 last longer, 9 matched, 0 no winner"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &examples().join("league-championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let rendered = deadheat::spellends::spellends_report(&championship.expect("a championship"))
        .join("\n")
        + "\n";
    assert_eq!(rendered, golden);
}

#[test]
fn the_golden_census_covers_forty_two_spellends_goldens() {
    // The Round 52 enrolment. The golden
    // census over the forty two enrolled
    // stems, the count of spellends goldens
    // standing at forty two, one for each
    // enrolled championship, the constructed
    // spellends championship standing last
    // among them, each golden standing byte
    // for byte as the spellends command
    // renders its championship. Fails under
    // UU-1, UU-2, UU-3, UU-4, UU-5, UU-6,
    // UU-7, and UU-8, one golden at least
    // standing apart from the report its
    // command renders under each of the
    // eight.
    let stems = [
        "championship",
        "constructed-closing",
        "constructed-cluster",
        "constructed-comeback",
        "constructed-crossclash",
        "constructed-crosshead",
        "constructed-crossings",
        "constructed-crosstail",
        "constructed-deadlock",
        "constructed-depths",
        "constructed-distance",
        "constructed-endclash",
        "constructed-firstclash",
        "constructed-firstreign",
        "constructed-firstspell",
        "constructed-firststand",
        "constructed-firststrike",
        "constructed-lastclash",
        "constructed-laststand",
        "constructed-lastreign",
        "constructed-lastspell",
        "constructed-lead",
        "constructed-leadchanges",
        "constructed-opening",
        "constructed-outset",
        "constructed-peak",
        "constructed-place",
        "constructed-rally",
        "constructed-recovery",
        "constructed-reigns",
        "constructed-spells",
        "constructed-streak",
        "constructed-tail",
        "constructed-tailclash",
        "constructed-tenure",
        "constructed-turns",
        "league-championship",
        "survey-championship",
        "constructed-standclash",
        "constructed-runbalance",
        "constructed-reignends",
        "constructed-spellends",
    ];
    assert_eq!(stems.len(), 42);
    let mut goldens = 0;
    for entry in std::fs::read_dir(examples()).expect("read examples") {
        let entry = entry.expect("entry");
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with("-spellends.txt") {
            goldens += 1;
        }
    }
    assert_eq!(goldens, 42);
    for stem in stems {
        let golden = read_text(&examples().join(format!("{stem}-spellends.txt")));
        let source = examples().join(format!("{stem}.json"));
        let out = run_ok(&["spellends", source.to_str().expect("utf8")]);
        assert_eq!(out, golden, "spellends golden for {stem}");
    }
}
