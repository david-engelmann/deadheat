//! Minimal library example for `deadheat`.
//!
//! Run from a clone with `cargo run --quiet --example quickstart`.

use deadheat::races::{close_call_report, is_close_call, load_race_text, race_report};

fn main() {
    let close_duel = r#"{
  "version": 1,
  "task": "tighten the retry budget",
  "attempts": [
    {"model": "prime-1", "environment": "lane-a", "result": "green", "finished_at": 300, "tokens": 88100, "patch": ""},
    {"model": "shadow-1", "environment": "lane-b", "result": "green", "finished_at": 288, "tokens": 91400, "patch": ""}
  ],
  "adjudication": {
    "adjudicator": "judge-1",
    "chosen": "prime-1",
    "confidence": 0.88,
    "reason": "cleaner backoff invariants"
  }
}"#;

    let (race, defects) = load_race_text(close_duel);
    assert!(defects.is_empty(), "unexpected defects {:?}", defects);
    let race = race.expect("valid race");
    assert!(is_close_call(&race));

    for line in race_report(&race) {
        println!("{}", line);
    }
    for line in close_call_report(&race) {
        println!("{}", line);
    }
}
