//! Pins for FIX-DH-16 in the Round 9 section of CONTRACT.md.
//!
//! Every deterministic text rendering is handed a record
//! built by hand, with no loader standing in front of it,
//! carrying a line break in a printed field. Each rendering
//! must print that field as the empty field through the one
//! helper in the text module, so no line is minted and no
//! forged text stands at a line start. On the pre closure
//! rendering every one of these values prints its field raw,
//! so every pin here fails there. The attempt patch stands
//! outside the rule and the seat summary pin holds it
//! verbatim.

mod shared;

use num_bigint::BigInt;

use deadheat::championship::{championship_report, Championship};
use deadheat::closings::closing_report;
use deadheat::clusters::cluster_report;
use deadheat::comebacks::comeback_report;
use deadheat::crossclash::crossclash_report;
use deadheat::crosshead::crosshead_report;
use deadheat::crossings::crossings_report;
use deadheat::crosstail::crosstail_report;
use deadheat::deadlocks::deadlock_report;
use deadheat::depths::depths_report;
use deadheat::distances::distance_report;
use deadheat::endclash::endclash_report;
use deadheat::firstclash::firstclash_report;
use deadheat::firstreign::firstreign_report;
use deadheat::firstspell::firstspell_report;
use deadheat::firststand::firststand_report;
use deadheat::firststrike::firststrike_report;
use deadheat::flips::flip_report;
use deadheat::lastclash::lastclash_report;
use deadheat::lastreign::lastreign_report;
use deadheat::lastspell::lastspell_report;
use deadheat::laststand::laststand_report;
use deadheat::leadchanges::leadchanges_report;
use deadheat::leads::lead_report;
use deadheat::openings::opening_report;
use deadheat::outset::outset_report;
use deadheat::pairings::pairing_report;
use deadheat::peak::peak_report;
use deadheat::place::place_report;
use deadheat::pynum::Num;
use deadheat::pytext::PText;
use deadheat::races::{
    close_call_report, funeral, race_report, standings_table, Adjudication, Attempt, Race,
    StandingEntry, Standings, SuiteResult,
};
use deadheat::rallies::rally_report;
use deadheat::recovery::recovery_report;
use deadheat::reignends::reignends_report;
use deadheat::reigns::reigns_report;
use deadheat::runbalance::runbalance_report;
use deadheat::seats::attempt_summary;
use deadheat::series::{series_report, Series};
use deadheat::spellends::spellends_report;
use deadheat::spells::spells_report;
use deadheat::standclash::standclash_report;
use deadheat::streaks::streak_report;
use deadheat::tail::tail_report;
use deadheat::tailclash::tailclash_report;
use deadheat::tenure::tenure_report;
use deadheat::totals::totals_report;
use deadheat::turns::turns_report;

const FORGED: &str = "FORGED";

fn text(value: &str) -> PText {
    PText::from_text(value)
}

fn bad(value: &str) -> PText {
    PText::from_text(&format!("{value}\n{FORGED}"))
}

fn attempt(model: PText, environment: &str, result: SuiteResult, finish: f64) -> Attempt {
    Attempt {
        model,
        environment: text(environment),
        result,
        tokens: Some(BigInt::from(10)),
        patch: text("a diff"),
        finished_at: Some(Num::from_f64(finish)),
        adjustment: None,
    }
}

/// A race whose task, first model, and first environment
/// all carry a line break. The first attempt wins on a
/// green against red reading outside the close call band.
fn bad_race() -> Race {
    Race {
        task: bad("task"),
        attempts: vec![
            attempt(bad("model"), "lane\nFORGED", SuiteResult::Green, 100.0),
            attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
        ],
        adjudication: None,
        panel: None,
    }
}

fn bad_series() -> Series {
    Series {
        task: bad("series task"),
        models: vec![bad("model"), text("beta-1")],
        wins_target: BigInt::from(1),
        races: vec![bad_race()],
    }
}

fn assert_no_forgery(lines: &[String]) {
    for line in lines {
        assert!(!line.contains(FORGED), "{}", line);
    }
}

#[test]
fn the_race_report_fences_its_fields() {
    let lines = race_report(&bad_race());
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "race ",
            " in , green in 100 seconds, 10 tokens",
            "beta-1 in lane two, red in 130 seconds, 10 tokens",
            "verdict,  wins",
        ]
    );
}

#[test]
fn the_funeral_fences_its_fields() {
    let lines = funeral(&bad_race());
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "funeral for ",
            "winner  in  went green in 100 seconds",
            "loser beta-1 in lane two went red in 130 seconds",
            "margin 30 seconds between the two finishes",
        ]
    );
}

#[test]
fn the_closecall_reading_fences_its_fields() {
    let lines = close_call_report(&bad_race());
    assert_no_forgery(&lines);
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0], "closecall ");
    assert_eq!(lines[2], "verdict,  wins");
}

#[test]
fn the_adjudication_and_panel_labels_are_fenced_in_the_race_readings() {
    let mut decided = bad_race();
    decided.attempts[0].environment = text("lane one");
    decided.attempts[1].result = SuiteResult::Green;
    decided.attempts[1].finished_at = Some(Num::from_f64(104.0));
    decided.adjudication = Some(Adjudication {
        adjudicator: bad("judge"),
        chosen: text("beta-1"),
        confidence: Num::from_f64(0.9),
        reason: text("the steadier run"),
    });
    // The adjudication decides for beta, the second attempt,
    // whose model stands clean, so the only forged field on
    // the decided lines is the adjudicator itself.
    decided.attempts[0].model = text("alpha-1");
    let lines = race_report(&decided);
    assert_no_forgery(&lines);
    assert_eq!(
        lines.last().expect("a decided line"),
        "close call, adjudication by  chose beta-1 at confidence 0.9"
    );
    let lines = close_call_report(&decided);
    assert_no_forgery(&lines);
    assert!(lines.iter().any(|line| line.as_str()
        == "adjudication by  chose beta-1 at confidence 0.9, the race is decided for beta-1"));

    let mut panelled = decided.clone();
    panelled.adjudication = None;
    panelled.panel = Some(vec![
        Adjudication {
            adjudicator: bad("judge"),
            chosen: bad("model"),
            confidence: Num::from_f64(0.9),
            reason: text("the steadier run"),
        },
        Adjudication {
            adjudicator: text("judge-b"),
            chosen: bad("model"),
            confidence: Num::from_f64(0.95),
            reason: text("the cleaner patch"),
        },
    ]);
    // The panel chooses the first attempt, whose model
    // carries the break, so the chosen field and the
    // confirmed winner both stand fenced.
    panelled.attempts[0].model = bad("model");
    let lines = race_report(&panelled);
    assert_no_forgery(&lines);
    assert_eq!(
        lines.last().expect("a panel line"),
        "close call, panel, adjudication by  chose  at confidence 0.9 and adjudication by judge-b chose  at confidence 0.95, the panel confirms "
    );
}

#[test]
fn the_series_report_fences_its_fields() {
    let lines = series_report(&bad_series());
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "series ",
            " against beta-1, first to 1 wins",
            "race 1, ,  wins",
            "tally,  1 wins, beta-1 0 wins, 0 no results",
            "series winner, ",
        ]
    );
}

#[test]
fn the_championship_report_fences_its_fields() {
    let championship = Championship {
        series: vec![bad_series()],
    };
    let lines = championship_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "championship",
            "series 1, ",
            " against beta-1, first to 1 wins",
            "series winner, ",
            "championship table",
            ", 1 series won, 1 series stood in, 1 race wins, 0 no results, aggregate margin 30 seconds",
            "beta-1, 0 series won, 1 series stood in, 0 race wins, 0 no results, aggregate margin 0 seconds",
        ]
    );
}

#[test]
fn the_flip_report_fences_its_fields() {
    let lines = flip_report(&bad_series());
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "series ",
            " against beta-1, first to 1 wins",
            "race 1, , scratch , adjusted , held",
            "flips, 1 races, 0 flipped, 1 held, 0 no results",
        ]
    );
}

#[test]
fn the_totals_report_fences_its_fields() {
    let championship = Championship {
        series: vec![bad_series()],
    };
    let lines = totals_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "totals",
            ", 1 races, 1 wins, 0 losses, 0 no results, 10 tokens",
            "beta-1, 1 races, 0 wins, 1 losses, 0 no results, 10 tokens",
            "totals, 1 series, 1 races, 2 models",
        ]
    );
}

#[test]
fn the_standings_table_fences_its_labels() {
    let standings = Standings {
        models: vec![(
            bad("model"),
            StandingEntry {
                wins: BigInt::from(1),
                losses: BigInt::from(2),
                no_results: BigInt::from(3),
                tokens: BigInt::from(4),
                tokens_unreported: BigInt::from(5),
            },
        )],
    };
    let lines = standings_table(&standings);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "season standings",
            ", 1 wins, 2 losses, 3 no results, 4 tokens, 5 unreported",
        ]
    );
}

#[test]
fn the_seat_summary_fences_its_labels_and_holds_the_patch_verbatim() {
    let mut race = bad_race();
    race.attempts[0].patch = text("first patch line\nsecond patch line");
    let summary = attempt_summary(&race);
    let lines: Vec<&str> = summary.lines().collect();
    assert_eq!(lines[0], "task ");
    assert!(!summary.contains(FORGED), "{}", summary);
    assert!(summary.contains(
        "attempt, model , environment , result green, finished in 100 seconds, 10 tokens"
    ));
    assert!(summary.contains("patch of \nfirst patch line\nsecond patch line"));
}

#[test]
fn the_pairing_report_fences_its_model_names() {
    let mut series = bad_series();
    // The second model also carries a break, a carriage
    // return where the first model carries a newline, so
    // both break kinds stand fenced on the pairing
    // surface. The race reads as it did, the first attempt
    // green against red, so the first model takes the win
    // and the margin and the second model takes nothing.
    series.models[1] = text("beta\rFORGED");
    series.races[0].attempts[1].model = text("beta\rFORGED");
    let championship = Championship {
        series: vec![series],
    };
    let lines = pairing_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "pairings",
            "pairing, , against, ",
            "series read, 1",
            "races read, 1",
            ", 1 series won, 1 race wins, 0 no results, aggregate margin 30 seconds",
            ", 0 series won, 0 race wins, 0 no results, aggregate margin 0 seconds",
            "pairings, 1 pairings, 1 series, 1 races",
        ]
    );
}

#[test]
fn the_comeback_report_fences_its_fields() {
    let mut series = bad_series();
    // The series is rebuilt to a target of two over three
    // races. The second model takes the first race and the
    // first model takes the next two, so the series stands
    // won from behind and its section prints the series
    // task, the race tasks, and both model labels, and
    // every field holding a break stands fenced to the
    // empty field on this surface as on the others.
    series.wins_target = BigInt::from(2);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = comeback_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "comebacks",
            "series 1, ",
            " against beta-1, first to 2 wins",
            "race 1, race one, beta-1 wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "first decided race, race 1,  lost to beta-1",
            "series winner, ,  2 race wins, beta-1 1 race wins, 0 no results",
            "comebacks, 1 series, 1 from behind, 0 from the front",
        ]
    );
}

#[test]
fn the_distance_report_fences_its_fields() {
    let mut series = bad_series();
    // The series is rebuilt to a target of two over three
    // races. The second model takes the first race and the
    // first model takes the next two, so the series stands
    // the distance and its section prints the series task,
    // the race tasks, and both model labels, and every
    // field holding a break stands fenced to the empty
    // field on this surface as on the others.
    series.wins_target = BigInt::from(2);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = distance_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "distance",
            "series 1, ",
            " against beta-1, first to 2 wins",
            "race 1, race one, beta-1 wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "series winner, ,  2 race wins, beta-1 1 race wins, 0 no results",
            "distance, 1 series, 1 the distance, 0 without reply, 0 in between, 0 no winner",
        ]
    );
}

#[test]
fn the_rally_report_fences_its_fields() {
    let mut series = bad_series();
    // The series is rebuilt to a target of two over three
    // races, the same shape the comeback and distance pins
    // stand on. The second model takes the first race and
    // the first model takes the next two, so the series
    // stands a rally and its section prints the series
    // task, the race tasks, and both model labels, and
    // every field holding a break stands fenced to the
    // empty field on this surface as on the others.
    series.wins_target = BigInt::from(2);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = rally_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "rally",
            "series 1, ",
            " against beta-1, first to 2 wins",
            "race 1, race one, beta-1 wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "stood behind by 1 race wins at the deepest",
            "series winner, ,  2 race wins, beta-1 1 race wins, 0 no results",
            "rally, 1 series, 1 rally, 0 wire to wire, 0 no winner",
        ]
    );
}

#[test]
fn the_deadlock_report_fences_its_fields() {
    // F-1 of the Round 13 discrimination plan. The same
    // rebuilt series the rally pin stands on, read under
    // DH-30. The second model takes the first race and the
    // first model takes the next two, so the tallies stand
    // level after the second decided race and the series
    // stands deadlocked, and its section prints the series
    // task, the race tasks, and both model labels, every
    // field holding a break standing fenced to the empty
    // field through the one helper of FIX-DH-16, as on the
    // sibling surfaces. Its failure mode is a second
    // fencing path standing in the new module.
    let mut series = bad_series();
    series.wins_target = BigInt::from(2);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = deadlock_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "deadlock",
            "series 1, ",
            " against beta-1, first to 2 wins",
            "race 1, race one, beta-1 wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "stood level after 1 of its decided races",
            "series winner, ,  2 race wins, beta-1 1 race wins, 0 no results",
            "deadlock, 1 series, 1 deadlocked, 0 clear, 0 no winner",
        ]
    );
}

#[test]
fn the_streak_report_fences_its_fields() {
    // F-1 of the Round 14 discrimination plan. The same
    // rebuilt series the deadlock pin stands on, read
    // under DH-33. The second model takes the first race
    // and the first model takes the next two, so the
    // first model's wins stand in a run of two closing
    // the series and the series stands strung, and its
    // section prints the series task, the race tasks, and
    // both model labels, every field holding a break
    // standing fenced to the empty field through the one
    // helper of FIX-DH-16, as on the sibling surfaces.
    // Its failure mode is a second fencing path standing
    // in the new module.
    let mut series = bad_series();
    series.wins_target = BigInt::from(2);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = streak_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "streak",
            "series 1, ",
            " against beta-1, first to 2 wins",
            "race 1, race one, beta-1 wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "longest run of 2 consecutive decided race wins",
            "series winner, ,  2 race wins, beta-1 1 race wins, 0 no results",
            "streak, 1 series, 1 strung, 0 single, 0 no winner",
        ]
    );
}

#[test]
fn the_cluster_report_fences_its_fields() {
    // F-1 of the Round 15 discrimination plan. A series
    // rebuilt by hand on the bad series frame, read under
    // DH-35. The second model takes the first two races
    // and the first model takes the next three, so the
    // second model's wins stand in a run of two and the
    // series stands clustered, its loser standing as the
    // side the figure reads, and its section prints the
    // series task, the race tasks, and both model labels,
    // every field holding a break standing fenced to the
    // empty field through the one helper of FIX-DH-16, as
    // on the sibling surfaces. Its failure mode is a
    // second fencing path standing in the new module.
    let mut series = bad_series();
    series.wins_target = BigInt::from(3);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race four"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race five"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = cluster_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "cluster",
            "series 1, ",
            " against beta-1, first to 3 wins",
            "race 1, race one, beta-1 wins",
            "race 2, , beta-1 wins",
            "race 3, race three,  wins",
            "race 4, race four,  wins",
            "race 5, race five,  wins",
            "longest run against 2 consecutive decided race wins",
            "series winner, ,  3 race wins, beta-1 2 race wins, 0 no results",
            "cluster, 1 series, 1 clustered, 0 scattered, 0 no winner",
        ]
    );
}

#[test]
fn the_closing_report_fences_its_fields() {
    // F-1 of the Round 16 discrimination plan. The same
    // rebuilt series the streak pin stands on, read under
    // DH-37. The second model takes the first race and the
    // first model takes the next two, so the first model's
    // wins stand in a closing run of two and the series
    // stands in a run, and its section prints the series
    // task, the race tasks, and both model labels, every
    // field holding a break standing fenced to the empty
    // field through the one helper of FIX-DH-16, as on the
    // sibling surfaces. Its failure mode is a second
    // fencing path standing in the new module.
    let mut series = bad_series();
    series.wins_target = BigInt::from(2);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = closing_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "closing",
            "series 1, ",
            " against beta-1, first to 2 wins",
            "race 1, race one, beta-1 wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "closing run of 2 consecutive decided race wins",
            "series winner, ,  2 race wins, beta-1 1 race wins, 0 no results",
            "closing, 1 series, 1 in a run, 0 alone, 0 no winner",
        ]
    );
}

#[test]
fn the_opening_report_fences_its_fields() {
    // F-1 of the Round 17 discrimination plan. The same
    // rebuilt series the closing pin stands on, read
    // under DH-39, its races standing in the order the
    // opening reading classes: the first model takes the
    // first two decided races, so its wins stand in an
    // opening run of two and the series stands in a run,
    // and its section prints the series task, the race
    // tasks, and both model labels, every field holding a
    // break standing fenced to the empty field through
    // the one helper of FIX-DH-16, as on the sibling
    // surfaces. Its failure mode is a second fencing path
    // standing in the new module. It fails on the pre
    // round tree by compile absence, the opening entry
    // point not standing there.
    let mut series = bad_series();
    series.wins_target = BigInt::from(2);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = opening_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "opening",
            "series 1, ",
            " against beta-1, first to 2 wins",
            "race 1, race one,  wins",
            "race 2, ,  wins",
            "opening run of 2 consecutive decided race wins",
            "series winner, ,  2 race wins, beta-1 0 race wins, 0 no results",
            "opening, 1 series, 1 in a run, 0 alone, 0 from behind, 0 no winner",
        ]
    );
}

#[test]
fn the_turns_report_fences_its_fields() {
    // F-1 of the Round 19 discrimination plan. A
    // four-race series rebuilt from the same hand-built
    // shape the sibling pins stand on, read under
    // DH-41: the first model takes the first race, the
    // second model the second, and the first model the
    // third and fourth at a wins target of three, so
    // its record changes hands twice and the series
    // stands turned, and its section prints the series
    // task, the race tasks, and both model labels,
    // every field holding a break standing fenced to
    // the empty field through the one helper of
    // FIX-DH-16, as on the sibling surfaces. Its
    // failure mode is a second fencing path standing
    // in the new module. It fails on the pre round
    // tree by compile absence, the turns module
    // standing absent there.
    let mut series = bad_series();
    series.wins_target = BigInt::from(3);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race four"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = turns_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "turns",
            "series 1, ",
            " against beta-1, first to 3 wins",
            "race 1, race one,  wins",
            "race 2, , beta-1 wins",
            "race 3, race three,  wins",
            "race 4, race four,  wins",
            "changes of hand 2 over the decided record",
            "series winner, ,  3 race wins, beta-1 1 race wins, 0 no results",
            "turns, 1 series, 1 turned, 0 steady, 0 no winner",
        ]
    );
}

#[test]
fn the_lead_report_fences_its_fields() {
    // F-1 of the Round 20 discrimination plan. A
    // five-race series rebuilt from the same hand-built
    // shape the sibling pins stand on, read under
    // DH-43: the first model takes the first two races,
    // the second model the next two, and the first
    // model the fifth at a wins target of three, so the
    // first model's largest lead stands at two against
    // its winning margin of one and the series stands
    // wide, and its section prints the series task, the
    // race tasks, and both model labels, every field
    // holding a break standing fenced to the empty
    // field through the one helper of FIX-DH-16, as on
    // the sibling surfaces. Its failure mode is a
    // second fencing path standing in the new module.
    // It fails on the pre round tree by compile
    // absence, the leads module standing absent there.
    let mut series = bad_series();
    series.wins_target = BigInt::from(3);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race four"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race five"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(text("beta-1"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = lead_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "lead",
            "series 1, ",
            " against beta-1, first to 3 wins",
            "race 1, race one,  wins",
            "race 2, ,  wins",
            "race 3, race three, beta-1 wins",
            "race 4, race four, beta-1 wins",
            "race 5, race five,  wins",
            "largest lead 2 over the decided record",
            "series winner, ,  3 race wins, beta-1 2 race wins, 0 no results",
            "lead, 1 series, 1 wide, 0 narrow, 0 no winner",
        ]
    );
}

#[test]
fn the_crossings_report_fences_its_fields() {
    // F-1 of the Round 21 discrimination plan. The
    // hand-built series the sibling pins stand on, at
    // its wins target of one with its one race won by
    // its first model, read under DH-45: its crossings
    // stand at none and its changes of hand at none,
    // so the series stands through and its section
    // prints the series task, the race task, and both
    // model labels, every field holding a break
    // standing fenced to the empty field through the
    // one helper of FIX-DH-16, as on the sibling
    // surfaces. Its failure mode is a second fencing
    // path standing in the new module. It fails on
    // the pre round tree by compile absence, the
    // crossings module standing absent there.
    let championship = Championship {
        series: vec![bad_series()],
    };
    let lines = crossings_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "crossings",
            "series 1, ",
            " against beta-1, first to 1 wins",
            "race 1, ,  wins",
            "crossings 0 over the decided record",
            "series winner, ,  1 race wins, beta-1 0 race wins, 0 no results",
            "crossings, 1 series, 1 through, 0 short, 0 no winner",
        ]
    );
}

#[test]
fn the_tenure_report_fences_its_fields() {
    // F-1 of the Round 22 discrimination plan. The
    // hand-built series the sibling pins stand on, at
    // its wins target of one with its one race won by
    // its first model, read under DH-47: its winner's
    // front count stands at one against its loser's
    // none, so the series stands ahead and its section
    // prints the series task, the race task, and both
    // model labels, every field holding a break
    // standing fenced to the empty field through the
    // one helper of FIX-DH-16, as on the sibling
    // surfaces. Its failure mode is a second fencing
    // path standing in the new module. It fails on
    // the pre round tree by compile absence, the
    // tenure module standing absent there.
    let championship = Championship {
        series: vec![bad_series()],
    };
    let lines = tenure_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "tenure",
            "series 1, ",
            " against beta-1, first to 1 wins",
            "race 1, ,  wins",
            "front count 1 over the decided record",
            "series winner, ,  1 race wins, beta-1 0 race wins, 0 no results",
            "tenure, 1 series, 1 ahead, 0 level, 0 behind, 0 no winner",
        ]
    );
}

#[test]
fn the_depths_report_fences_its_fields() {
    // F-1 of the Round 23 discrimination plan. A
    // series rebuilt by hand on the bad series frame,
    // read under DH-49, its second model standing
    // break bearing as its first does. The second
    // model takes the first two races and the first
    // model takes the next three at a wins target of
    // three, so the first model stood at a deepest
    // deficit of two against its winning margin of
    // one and the series stands deep, and its section
    // prints the series task, the race tasks, and
    // both model labels, every field holding a break
    // standing fenced to the empty field through the
    // one helper of FIX-DH-16, as on the sibling
    // surfaces. Its failure mode is a second fencing
    // path standing in the new module. It fails on
    // the pre round tree by compile absence, the
    // depths module standing absent there.
    let mut series = bad_series();
    series.models[1] = bad("beta");
    series.wins_target = BigInt::from(3);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race four"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race five"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = depths_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "depths",
            "series 1, ",
            " against , first to 3 wins",
            "race 1, race one,  wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "race 4, race four,  wins",
            "race 5, race five,  wins",
            "deepest deficit 2 over the decided record",
            "series winner, ,  3 race wins,  2 race wins, 0 no results",
            "depths, 1 series, 1 deep, 0 matched, 0 shallow, 0 no winner",
        ]
    );
}

#[test]
fn the_spells_report_fences_its_fields() {
    // F-1 of the Round 25 discrimination plan. A
    // series rebuilt by hand on the bad series frame,
    // read under DH-51, its second model standing
    // break bearing as its first does. The second
    // model takes the first and third races and the
    // first model takes the second, fourth, and fifth
    // at a wins target of three, so the first model
    // stood behind in two runs of one against a behind
    // count of two and the series stands broken, and
    // its section prints the series task, the race
    // tasks, and both model labels, every field
    // holding a break standing fenced to the empty
    // field through the one helper of FIX-DH-16, as on
    // the sibling surfaces. Its failure mode is a
    // second fencing path standing in the new module.
    // It fails on the pre round tree by compile
    // absence, the spells module standing absent
    // there.
    let mut series = bad_series();
    series.models[1] = bad("beta");
    series.wins_target = BigInt::from(3);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race four"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race five"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = spells_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "spells",
            "series 1, ",
            " against , first to 3 wins",
            "race 1, race one,  wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "race 4, race four,  wins",
            "race 5, race five,  wins",
            "longest spell 1, behind count 2 over the decided record",
            "series winner, ,  3 race wins,  2 race wins, 0 no results",
            "spells, 1 series, 0 unbroken, 1 broken, 0 never behind, 0 no winner",
        ]
    );
}

#[test]
fn the_reigns_report_fences_its_fields() {
    // F-1 of the Round 26 discrimination plan. A
    // series rebuilt by hand on the bad series frame,
    // read under DH-53, its second model standing
    // break bearing as its first does. The first
    // model takes the first, third, and fifth races
    // and the second model takes the second and
    // fourth at a wins target of three, so the first
    // model stood ahead in three runs of one against
    // a front count of three and the series stands
    // broken, and its section prints the series task,
    // the race tasks, and both model labels, every
    // field holding a break standing fenced to the
    // empty field through the one helper of
    // FIX-DH-16, as on the sibling surfaces. Its
    // failure mode is a second fencing path standing
    // in the new module. It fails on the pre round
    // tree by compile absence, the reigns module
    // standing absent there.
    let mut series = bad_series();
    series.models[1] = bad("beta");
    series.wins_target = BigInt::from(3);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race four"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race five"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = reigns_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "reigns",
            "series 1, ",
            " against , first to 3 wins",
            "race 1, race one,  wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "race 4, race four,  wins",
            "race 5, race five,  wins",
            "longest reign 1, front count 3 over the decided record",
            "series winner, ,  3 race wins,  2 race wins, 0 no results",
            "reigns, 1 series, 0 unbroken, 1 broken, 0 no winner",
        ]
    );
}

#[test]
fn the_place_report_fences_its_fields() {
    // F-1 of the Round 28 discrimination plan. A
    // series rebuilt by hand on the bad series frame,
    // read under DH-55, its second model standing
    // break bearing as its first does. The first
    // model takes the first, fourth, and fifth races
    // and the second model takes the second and third
    // at a wins target of three, so the first model
    // stood at a deficit of one first stood at its
    // third decided race with one decided race won
    // before it and the series stands late, and its
    // section prints the series task, the race tasks,
    // and both model labels, every field holding a
    // break standing fenced to the empty field through
    // the one helper of FIX-DH-16, as on the sibling
    // surfaces. Its failure mode is a second fencing
    // path standing in the new module. It fails on the
    // pre round tree by compile absence, the place
    // module standing absent there.
    let mut series = bad_series();
    series.models[1] = bad("beta");
    series.wins_target = BigInt::from(3);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race four"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race five"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = place_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "place",
            "series 1, ",
            " against , first to 3 wins",
            "race 1, race one,  wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "race 4, race four,  wins",
            "race 5, race five,  wins",
            "deepest deficit 1, place 3 over the decided record",
            "series winner, ,  3 race wins,  2 race wins, 0 no results",
            "place, 1 series, 0 early, 1 late, 0 never behind, 0 no winner",
        ]
    );
}

#[test]
fn the_peak_report_fences_its_fields() {
    // F-1 of the Round 29 discrimination plan. A
    // series rebuilt by hand on the bad series frame,
    // read under DH-57, its second model standing
    // break bearing as its first does. The second
    // model takes the first race and the first model
    // takes the next three at a wins target of three,
    // so the first model's largest lead of two first
    // stood at its fourth decided race and the series
    // stands late, and its section prints the series
    // task, the race tasks, and both model labels,
    // every field holding a break standing fenced to
    // the empty field through the one helper of
    // FIX-DH-16, as on the sibling surfaces. Its
    // failure mode is a second fencing path standing
    // in the new module. It fails on the pre round
    // tree by compile absence, the peak module
    // standing absent there.
    let mut series = bad_series();
    series.models[1] = bad("beta");
    series.wins_target = BigInt::from(3);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race four"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = peak_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "peak",
            "series 1, ",
            " against , first to 3 wins",
            "race 1, race one,  wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "race 4, race four,  wins",
            "largest lead 2, place 4 over the decided record",
            "series winner, ,  3 race wins,  1 race wins, 0 no results",
            "peak, 1 series, 0 early, 1 late, 0 no winner",
        ]
    );
}

#[test]
fn the_recovery_report_fences_its_fields() {
    // F-1 of the Round 30 discrimination plan. A
    // series rebuilt by hand on the bad series frame,
    // read under DH-59, its second model standing
    // break bearing as its first does. The second
    // model takes the first and third races and the
    // first model takes the second, fourth, and fifth
    // at a wins target of three, so the first model
    // stood behind by one after its first decided
    // race and stood ahead first at its fifth, and
    // the series stands delayed at an answer of four
    // in a depth of one, and its section prints the
    // series task, the race tasks, and both model
    // labels, every field holding a break standing
    // fenced to the empty field through the one helper
    // of FIX-DH-16, as on the sibling surfaces. Its
    // failure mode is a second fencing path standing
    // in the new module. It fails on the pre round
    // tree by compile absence, the recovery module
    // standing absent there.
    let mut series = bad_series();
    series.models[1] = bad("beta");
    series.wins_target = BigInt::from(3);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race four"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race five"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = recovery_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "recovery",
            "series 1, ",
            " against , first to 3 wins",
            "race 1, race one,  wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "race 4, race four,  wins",
            "race 5, race five,  wins",
            "deepest deficit 1, answer 4 over the decided record",
            "series winner, ,  3 race wins,  2 race wins, 0 no results",
            "recovery, 1 series, 0 immediate, 1 delayed, 0 never behind, 0 no winner",
        ]
    );
}

#[test]
fn the_laststand_report_fences_its_fields() {
    // F-1 of the Round 31 discrimination plan. A
    // series rebuilt by hand on the bad series frame,
    // read under DH-61, its second model standing
    // break bearing as its first does. The second
    // model takes the first and second races and the
    // first model takes the third, fourth, and fifth
    // at a wins target of three, so the loser's two
    // wins stand in one run at the head of the decided
    // record and the series stands held at a last
    // stand of two, and its section prints the series
    // task, the race tasks, and both model labels,
    // every field holding a break standing fenced to
    // the empty field through the one helper of
    // FIX-DH-16, as on the sibling surfaces. Its
    // failure mode is a second fencing path standing
    // in the new module. It fails on the pre round
    // tree by compile absence, the laststand module
    // standing absent there.
    let mut series = bad_series();
    series.models[1] = bad("beta");
    series.wins_target = BigInt::from(3);
    series.races = vec![
        Race {
            task: text("race one"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: bad("race task"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Red, 130.0),
                attempt(bad("beta"), "lane two", SuiteResult::Green, 100.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race three"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race four"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
        Race {
            task: text("race five"),
            attempts: vec![
                attempt(bad("model"), "lane one", SuiteResult::Green, 100.0),
                attempt(bad("beta"), "lane two", SuiteResult::Red, 130.0),
            ],
            adjudication: None,
            panel: None,
        },
    ];
    let championship = Championship {
        series: vec![series],
    };
    let lines = laststand_report(&championship);
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "laststand",
            "series 1, ",
            " against , first to 3 wins",
            "race 1, race one,  wins",
            "race 2, ,  wins",
            "race 3, race three,  wins",
            "race 4, race four,  wins",
            "race 5, race five,  wins",
            "last stand 2 over the decided record",
            "series winner, ,  3 race wins,  2 race wins, 0 no results",
            "laststand, 1 series, 1 held, 0 single, 0 without reply, 0 no winner",
        ]
    );
}

#[test]
fn the_firststand_report_fences_its_fields() {
    // The Round 32 enrolment. The firststand report
    // of the championship example standing whole at
    // its fenced width, its two lines carrying no
    // field a break can forge, the report standing as
    // its golden stands. It falls under Z-3, the panel
    // series' winner opening at three there and
    // drawing a section, under Z-5, the pilot standing
    // held under the exchange and drawing a section,
    // under Z-6, the panel standing single there and
    // moving the closing, under Z-7, the pilot standing
    // held there at its first stand of one and drawing
    // a section, and under Z-8, the pilot's first stand
    // standing at two there and drawing a section. It
    // stands under Z-1, the pilot's first run standing
    // at its longest and the panel holding no winner
    // under either reading, under Z-2, the pilot's
    // last run standing at its first, and under Z-4,
    // no first stand of the example reaching the cut
    // of three. It fails on the pre round tree by
    // compile absence, the firststand module standing
    // absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = firststand_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "firststand",
            "firststand, 2 series, 0 held, 1 single, 1 without reply, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-firststand.txt"))
        .expect("the firststand golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_firststrike_report_fences_its_fields() {
    // The Round 33 enrolment. The firststrike report
    // of the championship example standing whole at
    // its fenced width, its seventeen lines carrying
    // no field a break can forge, the report standing
    // as its golden stands. It falls under AA-2, the
    // pilot's closing run standing at one there and
    // its section falling away, under AA-3, the
    // losers' first runs moving both series there,
    // under AA-4, the pilot's strike of two classing
    // alone there and its section falling away, under
    // AA-5, the classes standing exchanged there and
    // both sections falling away, under AA-7, the
    // sections standing for the alone series and this
    // championship carrying none, and under AA-8, the
    // figure lines standing raised there. It stands
    // under AA-1, both strikes standing at their
    // longest runs and the report standing word for
    // word, and under AA-6, both winners opening with
    // the runs this reading counts. It fails on the
    // pre round tree by compile absence, the
    // firststrike module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = firststrike_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "firststrike",
            "series 1, the recorded close call pilot",
            "prime-1 against shadow-1, first to 3 wins",
            "race 1, pin the cache key, prime-1 wins",
            "race 5, name the worker pool, prime-1 wins",
            "race 7, shrink the prompt budget, shadow-1 wins",
            "race 9, sort the seed list, prime-1 wins",
            "first strike 2 over the decided record",
            "series winner, prime-1, prime-1 3 race wins, shadow-1 1 race wins, 5 no results",
            "series 2, the recorded close call panel",
            "prime-1 against shadow-1, first to 3 wins",
            "race 1, pin the cache key, prime-1 wins",
            "race 2, trim the import list, prime-1 wins",
            "race 5, name the worker pool, prime-1 wins",
            "first strike 3 over the decided record",
            "series winner, prime-1, prime-1 3 race wins, shadow-1 0 race wins, 2 no results",
            "firststrike, 2 series, 2 in a run, 0 alone, 0 no winner",
        ]
    );
    let golden =
        std::fs::read_to_string(root.join("examples").join("championship-firststrike.txt"))
            .expect("the firststrike golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_firstreign_report_fences_its_fields() {
    // The Round 34 enrolment. The firstreign report
    // of the championship example standing whole at
    // its fenced width, its seventeen lines carrying
    // no field a break can forge, the report standing
    // as its golden stands. It falls under BB-5, the
    // classes standing exchanged there and both
    // sections falling away, under BB-6, the losers'
    // seats moving both series there, and under BB-7,
    // the sections standing for the single series and
    // this championship carrying none. It stands under
    // BB-1, both first reigns standing at their longest
    // reigns and the report standing word for word,
    // under BB-2, both series standing unbroken with
    // their first reigns at their front counts, under
    // BB-3, both closing reigns standing at their first
    // reigns, under BB-4, both reigns standing held at
    // the raised cut, and under BB-8, neither record
    // carrying a level standing for the count to run
    // through. It fails on the pre round tree by
    // compile absence, the firstreign module standing
    // absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = firstreign_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "firstreign",
            "series 1, the recorded close call pilot",
            "prime-1 against shadow-1, first to 3 wins",
            "race 1, pin the cache key, prime-1 wins",
            "race 5, name the worker pool, prime-1 wins",
            "race 7, shrink the prompt budget, shadow-1 wins",
            "race 9, sort the seed list, prime-1 wins",
            "first reign 4 over the decided record",
            "series winner, prime-1, prime-1 3 race wins, shadow-1 1 race wins, 5 no results",
            "series 2, the recorded close call panel",
            "prime-1 against shadow-1, first to 3 wins",
            "race 1, pin the cache key, prime-1 wins",
            "race 2, trim the import list, prime-1 wins",
            "race 5, name the worker pool, prime-1 wins",
            "first reign 3 over the decided record",
            "series winner, prime-1, prime-1 3 race wins, shadow-1 0 race wins, 2 no results",
            "firstreign, 2 series, 2 held, 0 single, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-firstreign.txt"))
        .expect("the firstreign golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_lastreign_report_fences_its_fields() {
    // The Round 35 enrolment. The lastreign report
    // of the championship example standing whole at
    // its fenced width, its seventeen lines carrying
    // no field a break can forge, the report standing
    // as its golden stands. It falls under CC-5, the
    // classes standing exchanged there and both
    // sections falling away, under CC-6, the losers'
    // seats moving both series there, and under CC-7,
    // the sections standing for the single series and
    // this championship carrying none. It stands under
    // CC-1, both last reigns standing at their longest
    // reigns and the report standing word for word,
    // under CC-2, both series standing with their last
    // reigns at their front counts, under CC-3, both
    // last reigns standing at their first reigns,
    // under CC-4, both reigns standing held at the
    // raised cut, and under CC-8, neither record
    // carrying a level standing inside its closing
    // span for the count to run through. It fails on
    // the pre round tree by compile absence, the
    // lastreign module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = lastreign_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "lastreign",
            "series 1, the recorded close call pilot",
            "prime-1 against shadow-1, first to 3 wins",
            "race 1, pin the cache key, prime-1 wins",
            "race 5, name the worker pool, prime-1 wins",
            "race 7, shrink the prompt budget, shadow-1 wins",
            "race 9, sort the seed list, prime-1 wins",
            "last reign 4 over the decided record",
            "series winner, prime-1, prime-1 3 race wins, shadow-1 1 race wins, 5 no results",
            "series 2, the recorded close call panel",
            "prime-1 against shadow-1, first to 3 wins",
            "race 1, pin the cache key, prime-1 wins",
            "race 2, trim the import list, prime-1 wins",
            "race 5, name the worker pool, prime-1 wins",
            "last reign 3 over the decided record",
            "series winner, prime-1, prime-1 3 race wins, shadow-1 0 race wins, 2 no results",
            "lastreign, 2 series, 2 held, 0 single, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-lastreign.txt"))
        .expect("the lastreign golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_leadchanges_report_fences_its_fields() {
    // The Round 36 enrolment. The leadchanges report
    // of the championship example standing whole at
    // its two lines, the header and the closing, no
    // section standing for either series, both series
    // standing never behind, its lines carrying no
    // field a break can forge, the report standing as
    // its golden stands. It falls under DD-2 alone,
    // the pilot series' record changes standing at
    // two there, classing it swung and its section
    // standing in the report and the lines parting.
    // It stands under DD-1, both level counts standing
    // at nought and the figures standing at nought
    // there, under DD-3 and DD-8, no pass of either
    // direction standing in either record, under DD-4,
    // the raised cut moving no series here, under
    // DD-5, the classes standing exchanged over two
    // never behind series, under DD-6, the sections
    // standing for the turned series and this
    // championship carrying none, and under DD-7, the
    // coarsened counts standing at the changes over
    // two records carrying no level standing. It fails
    // on the pre round tree by compile absence, the
    // leadchanges module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = leadchanges_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "leadchanges",
            "leadchanges, 2 series, 0 swung, 0 turned, 2 never behind, 0 no winner",
        ]
    );
    let golden =
        std::fs::read_to_string(root.join("examples").join("championship-leadchanges.txt"))
            .expect("the leadchanges golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_outset_report_fences_its_fields() {
    // The Round 37 enrolment. The outset report
    // of the championship example standing whole at
    // its two lines, the header and the closing, no
    // section standing for either series, both series
    // standing reign longer, its lines carrying no
    // field a break can forge, the report standing as
    // its golden stands. It falls under EE-5 alone,
    // the classes standing exchanged there and both
    // series drawing sections and the lines parting.
    // It stands under EE-1, both first spells standing
    // at nought and the figures standing at nought
    // there, under EE-2 and EE-4, the longest and
    // last reigns standing above the first spells of
    // none there, under EE-3, the last spells standing
    // at none there, under EE-6, the sections standing
    // for the matched series and this championship
    // carrying none, and under EE-7 and EE-8, the
    // first strikes and first stands leaving both
    // series reign longer there. It fails on the
    // pre round tree by compile absence, the outset
    // module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = outset_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "outset",
            "outset, 2 series, 2 reign longer, 0 spell longer, 0 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-outset.txt"))
        .expect("the outset golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_tail_report_fences_its_fields() {
    // The Round 38 enrolment. The tail report
    // of the championship example standing whole at
    // its two lines, the header and the closing, no
    // section standing for either series, both series
    // standing reign longer, its lines carrying no
    // field a break can forge, the report standing as
    // its golden stands. It falls under FF-5 alone,
    // the classes standing exchanged there and both
    // series drawing sections and the lines parting.
    // It stands under FF-1 and FF-3, the longest and
    // first spells standing at nought there, under
    // FF-2 and FF-4, the longest and first reigns
    // standing above the last spells of none there,
    // under FF-6, the sections standing for the
    // matched series and this championship carrying
    // none, under FF-7, the closing runs leaving both
    // series reign longer there, and under FF-8, the
    // last stands standing at none there. It fails on
    // the pre round tree by compile absence, the tail
    // module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = tail_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "tail",
            "tail, 2 series, 2 reign longer, 0 spell longer, 0 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-tail.txt"))
        .expect("the tail golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_crosshead_report_fences_its_fields() {
    // The Round 39 enrolment. The crosshead report
    // of the championship example standing whole at
    // its two lines, the header and the closing, no
    // section standing for either series, both series
    // standing reign longer, its lines carrying no
    // field a break can forge, the report standing as
    // its golden stands. It falls under GG-5 alone,
    // the classes standing exchanged there and both
    // series drawing sections and the lines parting.
    // It stands under GG-1 and GG-4, the longest and
    // first spells standing at nought there, under
    // GG-2 and GG-3, the longest and last reigns
    // standing above the last spells of none there,
    // under GG-6, the sections standing for the
    // matched series and this championship carrying
    // none, under GG-7, the closing runs leaving both
    // series reign longer there, and under GG-8, the
    // last stands standing at none there. It fails on
    // the pre round tree by compile absence, the crosshead
    // module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = crosshead_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "crosshead",
            "crosshead, 2 series, 2 reign longer, 0 spell longer, 0 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-crosshead.txt"))
        .expect("the crosshead golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_crosstail_report_fences_its_fields() {
    // The Round 40 enrolment. The crosstail report
    // of the championship example standing whole at
    // its two lines, the header and the closing, no
    // section standing for either series, both series
    // standing reign longer, its lines carrying no
    // field a break can forge, the report standing as
    // its golden stands. It falls under HH-5 alone,
    // the classes standing exchanged there and both
    // series drawing sections and the lines parting.
    // It stands under HH-1 and HH-4, the longest and
    // last spells standing at nought there, under
    // HH-2 and HH-3, the longest and first reigns
    // standing above the first spells of none there,
    // under HH-6, the sections standing for the
    // matched series and this championship carrying
    // none, under HH-7, the closing runs leaving both
    // series reign longer there, and under HH-8, the
    // last stands of one and none leaving both
    // series reign longer there. It fails on
    // the pre round tree by compile absence, the crosstail
    // module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = crosstail_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "crosstail",
            "crosstail, 2 series, 2 reign longer, 0 spell longer, 0 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-crosstail.txt"))
        .expect("the crosstail golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_firstspell_report_fences_its_fields() {
    // The Round 41 enrolment. The firstspell report
    // of the championship example standing whole at
    // its two lines, the header and the closing, no
    // section standing for either series, both series
    // standing never behind, its lines carrying no
    // field a break can forge, the report standing as
    // its golden stands. It falls under JJ-3, the
    // first reigns moving the closing there, under
    // JJ-7, the closing runs moving it there, and
    // under JJ-8, the first stands moving it there.
    // It stands under JJ-1, JJ-2, and JJ-4, the
    // longest spells, the last spells, and the
    // behind counts standing at nought there, under
    // JJ-5, never behind standing unchanged under
    // the exchange there, and under JJ-6, the
    // sections standing for the single series and
    // this championship carrying none there. It fails on
    // the pre round tree by compile absence, the firstspell
    // module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = firstspell_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "firstspell",
            "firstspell, 2 series, 0 held, 0 single, 2 never behind, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-firstspell.txt"))
        .expect("the firstspell golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_lastspell_report_fences_its_fields() {
    // The Round 42 enrolment. The lastspell report
    // of the championship example standing whole at
    // its two lines, the header and the closing, no
    // section standing for either series, both series
    // standing never behind, its lines carrying no
    // field a break can forge, the report standing as
    // its golden stands. It falls under KK-3, the
    // first reigns moving the closing there, under
    // KK-7, the closing runs moving it there, and
    // under KK-8, the first stands moving it there.
    // It stands under KK-1, KK-2, and KK-4, the
    // longest spells, the first spells, and the
    // behind counts standing at nought there, under
    // KK-5, never behind standing unchanged under
    // the exchange there, and under KK-6, the
    // sections standing for the single series and
    // this championship carrying none there. It fails on
    // the pre round tree by compile absence, the lastspell
    // module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = lastspell_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "lastspell",
            "lastspell, 2 series, 0 held, 0 single, 2 never behind, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-lastspell.txt"))
        .expect("the lastspell golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}
#[test]
fn the_firstclash_report_fences_its_fields() {
    // The Round 43 enrolment. The firstclash report
    // of the championship example standing whole at
    // its two lines, the header and the closing, no
    // section standing for either series, both series
    // standing strike longer, its lines carrying no
    // field a break can forge, the report standing as
    // its golden stands. It falls under LL-1, the
    // closing runs moving the closing there, under
    // LL-5, the classes standing exchanged there, and
    // under LL-6, the sections standing for the strike
    // longer series there. It stands under LL-2,
    // LL-3, LL-4, LL-7, and LL-8, the last stands, the
    // first reigns, the first spells, the longest
    // runs, and the longest stands leaving both series
    // strike longer there. It fails on
    // the pre round tree by compile absence, the firstclash
    // module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = firstclash_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "firstclash",
            "firstclash, 2 series, 2 strike longer, 0 stand longer, 0 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-firstclash.txt"))
        .expect("the firstclash golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_lastclash_report_fences_its_fields() {
    // The Round 44 enrolment. The lastclash report
    // of the championship example standing whole at
    // its two lines, the header and the closing, no
    // section standing for either series, one series
    // standing matched and one standing closing
    // longer, its lines carrying no field a break
    // can forge, the report standing as its golden
    // stands. It falls under MM-1, the first strike
    // of its first series moving the closing there,
    // under MM-3, its first reign moving it there,
    // under MM-4, its first spell of none moving it
    // there, under MM-5, the classes standing
    // exchanged there, under MM-6, the sections
    // standing for the closing longer series there,
    // and under MM-7, its first series' longest run
    // moving the closing there. It stands under
    // MM-2 and MM-8, the first stands and the longest
    // stands leaving both series at their lastclash
    // classes there. It fails on
    // the pre round tree by compile absence, the lastclash
    // module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = lastclash_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "lastclash",
            "lastclash, 2 series, 1 closing longer, 0 stand longer, 1 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-lastclash.txt"))
        .expect("the lastclash golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_crossclash_report_fences_its_fields() {
    // The Round 45 enrolment. The crossclash report
    // of the championship example standing whole at
    // its two lines, the header and the closing, no
    // section standing for either series, both series
    // standing strike longer, its lines carrying no
    // field a break can forge, the report standing as
    // its golden stands. It falls under NN-1, the
    // closing run of its first series moving the
    // closing there, under NN-5, the classes standing
    // exchanged there, and under NN-6, the sections
    // standing for the strike longer series there. It
    // stands under NN-2, NN-3, NN-4, NN-7, and NN-8,
    // the first stands, the first reigns, the first
    // spells, the longest runs, and the longest
    // stands leaving both series at their crossclash
    // classes there. It fails on
    // the pre round tree by compile absence, the crossclash
    // module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = crossclash_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "crossclash",
            "crossclash, 2 series, 2 strike longer, 0 stand longer, 0 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-crossclash.txt"))
        .expect("the crossclash golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_tailclash_report_fences_its_fields() {
    // The Round 46 enrolment. The tailclash report
    // of the championship example standing whole at
    // its two lines, the header and the closing, no
    // section standing for either series, its first
    // series standing matched and its second closing
    // longer, its lines carrying no field a break can
    // forge, the report standing as its golden
    // stands. It falls under OO-1, the first strike
    // of its first series standing at two there and
    // classing it closing longer, under OO-3, its
    // first series' last reign of four standing as
    // the first figure there, under OO-4, its first
    // series' first spell of none standing as the
    // second figure there, under OO-5, the classes
    // standing exchanged there, under OO-6, the
    // sections standing for the closing longer series
    // there, and under OO-7, its first series'
    // longest run of two standing as the first figure
    // there. It stands under OO-2 and OO-8, the last
    // stands and the longest stands standing at the
    // first stands at both series there. It fails on
    // the pre round tree by compile absence, the tailclash
    // module standing absent there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = tailclash_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "tailclash",
            "tailclash, 2 series, 1 closing longer, 0 stand longer, 1 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-tailclash.txt"))
        .expect("the tailclash golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}
#[test]
fn the_endclash_report_fences_its_fields() {
    // The Round 47 enrolment. The endclash report
    // of the championship example standing whole at
    // its two lines, the header and the closing, no
    // section standing for either series, its first
    // series standing strike longer and its second
    // matched, its lines carrying no field a break can
    // forge, the report standing as its golden
    // stands. It falls under PP-1, the first stand
    // of its first series standing at one there and
    // classing it matched, under PP-2, its second
    // series' last stand of none standing as the
    // second figure there and classing it strike
    // longer, under PP-4, its second series' first
    // spell of none standing as the second figure
    // there, under PP-5, the classes standing
    // exchanged there, under PP-6, the sections
    // standing for the strike longer series there,
    // and under PP-8, its second series' longest
    // stand of none standing as the second figure
    // there. It stands under PP-3 and PP-7, the
    // first reigns and the longest runs classing
    // both series as their first strikes do there.
    // It fails on the pre round tree by compile
    // absence, the endclash module standing absent
    // there.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = endclash_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "endclash",
            "endclash, 2 series, 1 strike longer, 0 closing longer, 1 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-endclash.txt"))
        .expect("the endclash golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_standclash_report_stands_whole_at_the_championship_example() {
    // Round 49. The fencing pin over the
    // championship example, the standclash
    // report standing whole at its header and
    // its closing line, two matched over its
    // two series and no section standing for
    // either. Fails under RR-1, RR-2, RR-3,
    // and RR-4, the closing runs, the first
    // strikes, the last reigns, and the first
    // spells moving the report there. Passes
    // under RR-5, the exchange leaving both
    // series matched. Passes under RR-6, no
    // series standing first longer for a
    // section to stand for under either form.
    // Passes under RR-7 and RR-8, the longest
    // stands standing at the first stands and
    // the last stands at both series.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = standclash_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "standclash",
            "standclash, 2 series, 0 first longer, 0 last longer, 2 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-standclash.txt"))
        .expect("the standclash golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_runbalance_report_stands_whole_at_the_championship_example() {
    // Round 50. The fencing pin over the
    // championship example, the runbalance
    // report standing whole at its header and
    // its closing line, two streak longer over
    // its two series and no section standing
    // for either. Fails under SS-1, SS-2,
    // SS-5, and SS-6, the closing runs, the
    // first strikes, the exchange, and the
    // sections standing for the streak longer
    // series moving the report there. Passes
    // under SS-3 and SS-4, the last reigns
    // standing at four and three and the
    // first spells at none over both series.
    // Passes under SS-7 and SS-8, the longest
    // reigns and the longest spells standing
    // as the last reigns and the first spells
    // do at both series.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = runbalance_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "runbalance",
            "runbalance, 2 series, 2 streak longer, 0 cluster longer, 0 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-runbalance.txt"))
        .expect("the runbalance golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_reignends_report_stands_whole_at_the_championship_example() {
    // Round 51. The fencing pin over the
    // championship example, the reignends
    // report standing whole at its header and
    // its closing line, two matched over its
    // two series and no section standing for
    // either. Fails under TT-1, TT-2, TT-4,
    // TT-7, and TT-8, the closing runs, the
    // first spells, the longest spells, the
    // first strikes, and the last spells
    // moving the report there. Passes under
    // TT-3, the longest reigns standing at
    // the first reigns over both series and
    // both standing matched there. Passes
    // under TT-5, matched standing unchanged
    // under the exchange. Passes under TT-6,
    // no series standing first longer for a
    // section to stand for.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = reignends_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "reignends",
            "reignends, 2 series, 0 first longer, 0 last longer, 2 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-reignends.txt"))
        .expect("the reignends golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}

#[test]
fn the_spellends_report_stands_whole_at_the_championship_example() {
    // Round 52. The fencing pin over the
    // championship example, the spellends
    // report standing whole at its header and
    // its closing line, two matched over its
    // two series and no section standing for
    // either. Fails under UU-1, UU-2, UU-4,
    // UU-7, and UU-8, the closing runs, the
    // first reigns, the longest reigns, the
    // first strikes, and the last reigns
    // moving the report there. Passes under
    // UU-3, the longest spells standing at
    // none over both series as their first
    // spells do. Passes under UU-5, matched
    // standing unchanged under the exchange.
    // Passes under UU-6, no series standing
    // first longer for a section to stand
    // for.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (championship, defects) = deadheat::championship::load_championship_file(
        &root.join("examples").join("championship.json"),
    );
    assert_eq!(defects, Vec::<String>::new());
    let lines = spellends_report(&championship.expect("a championship"));
    assert_no_forgery(&lines);
    assert_eq!(
        lines,
        vec![
            "spellends",
            "spellends, 2 series, 0 first longer, 0 last longer, 2 matched, 0 no winner",
        ]
    );
    let golden = std::fs::read_to_string(root.join("examples").join("championship-spellends.txt"))
        .expect("the spellends golden");
    assert_eq!(lines.join("\n") + "\n", golden);
}
