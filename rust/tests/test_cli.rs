//! Pins for the command line surface in CONTRACT.md,
//! translated from the Python corpus.
//!
//! The commands are driven through the library entry the
//! binary shells, with real files, and their printed bytes
//! and exit statuses are pinned against hand written
//! expectations.

mod shared;

use deadheat::json::JsonValue;
use shared::*;

fn race_data() -> JsonValue {
    obj(vec![
        ("task", s("fix the parser")),
        (
            "attempts",
            arr(vec![
                obj(vec![
                    ("model", s("model-a")),
                    ("environment", s("lane one")),
                    ("result", s("green")),
                    ("finished_at", f(120.5)),
                    ("tokens", i(4500)),
                    ("patch", s("diff text")),
                ]),
                obj(vec![
                    ("model", s("model-b")),
                    ("environment", s("lane two")),
                    ("result", s("red")),
                    ("finished_at", f(90.25)),
                    ("tokens", JsonValue::Null),
                    ("patch", s("other diff")),
                ]),
            ]),
        ),
    ])
}

fn no_winner_race() -> JsonValue {
    obj(vec![
        ("task", s("fix the parser")),
        (
            "attempts",
            arr(vec![
                obj(vec![
                    ("model", s("model-a")),
                    ("environment", s("lane one")),
                    ("result", s("red")),
                    ("finished_at", f(10.0)),
                    ("tokens", i(100)),
                    ("patch", s("diff text")),
                ]),
                obj(vec![
                    ("model", s("model-b")),
                    ("environment", s("lane two")),
                    ("result", s("red")),
                    ("finished_at", f(20.0)),
                    ("tokens", i(200)),
                    ("patch", s("other diff")),
                ]),
            ]),
        ),
    ])
}

const EXPECTED_RACE_OUTPUT: &str = "race fix the parser\nmodel-a in lane one, green in 120.5 seconds, 4500 tokens\nmodel-b in lane two, red in 90.25 seconds, tokens unreported\nverdict, model-a wins\nfuneral for fix the parser\nwinner model-a in lane one went green in 120.5 seconds\nloser model-b in lane two went red in 90.25 seconds\nmargin 30.25 seconds between the two finishes\n";

fn write_json(dir: &std::path::Path, name: &str, data: &JsonValue) -> std::path::PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, deadheat::json::dumps(data, None, true)).expect("write");
    path
}

fn path_text(path: &std::path::Path) -> String {
    path.to_str().expect("a utf8 path").to_string()
}

#[test]
fn the_race_command_prints_the_report_and_the_funeral() {
    let dir = temp_dir("cli-race");
    let path = write_json(&dir, "race.json", &race_data());
    let (out, _, code) = run_cli(&["race", &path_text(&path)]);
    assert_eq!(code, 0);
    assert_eq!(out, EXPECTED_RACE_OUTPUT);
}

#[test]
fn the_race_command_is_deterministic() {
    let dir = temp_dir("cli-deterministic");
    let path = write_json(&dir, "race.json", &race_data());
    let (first, _, code) = run_cli(&["race", &path_text(&path)]);
    assert_eq!(code, 0);
    let (second, _, code) = run_cli(&["race", &path_text(&path)]);
    assert_eq!(code, 0);
    assert_eq!(second, first);
}

#[test]
fn the_race_command_names_the_defects_of_a_malformed_race() {
    let dir = temp_dir("cli-malformed");
    let path = write_json(&dir, "race.json", &obj(vec![("task", s("fix the parser"))]));
    let (out, _, code) = run_cli(&["race", &path_text(&path)]);
    assert_eq!(code, 1);
    assert_eq!(lines_of(&out)[0], "invalid recorded race");
    assert!(out.contains("defect missing field attempts"));
}

#[test]
fn the_race_command_names_an_unreadable_file() {
    let dir = temp_dir("cli-unreadable");
    let missing = dir.join("nope.json");
    let (out, _, code) = run_cli(&["race", &path_text(&missing)]);
    assert_eq!(code, 1);
    assert!(out.contains("defect file cannot be read"));
}

#[test]
fn the_race_command_updates_a_standings_file_it_creates() {
    let dir = temp_dir("cli-standings");
    let path = write_json(&dir, "race.json", &race_data());
    let standings_path = dir.join("standings.json");
    let (_, _, code) = run_cli(&[
        "race",
        &path_text(&path),
        "--standings",
        &path_text(&standings_path),
    ]);
    assert_eq!(code, 0);
    let stored =
        deadheat::json::parse(&std::fs::read_to_string(&standings_path).expect("stored standings"))
            .expect("stored json");
    assert_eq!(
        get_path(&stored, &["models", "model-a", "wins"]),
        Some(&i(1))
    );
    assert_eq!(
        get_path(&stored, &["models", "model-b", "tokens_unreported"]),
        Some(&i(1))
    );
    let (out, _, code) = run_cli(&["standings", &path_text(&standings_path)]);
    assert_eq!(code, 0);
    assert_eq!(
        lines_of(&out),
        vec![
            "season standings",
            "model-a, 1 wins, 0 losses, 0 no results, 4500 tokens, 0 unreported",
            "model-b, 0 wins, 1 losses, 0 no results, 0 tokens, 1 unreported",
        ]
    );
}

#[test]
fn the_race_command_creates_the_folder_for_a_new_standings_file() {
    let dir = temp_dir("cli-standings-nested");
    let path = write_json(&dir, "race.json", &race_data());
    let standings_path = dir.join("season").join("nested").join("standings.json");
    let (out, _, code) = run_cli(&[
        "race",
        &path_text(&path),
        "--standings",
        &path_text(&standings_path),
    ]);
    assert_eq!(code, 0);
    assert_eq!(out, EXPECTED_RACE_OUTPUT);
    assert!(standings_path.parent().expect("a parent").is_dir());
    let stored =
        deadheat::json::parse(&std::fs::read_to_string(&standings_path).expect("stored standings"))
            .expect("stored json");
    assert_eq!(
        get_path(&stored, &["models", "model-a", "wins"]),
        Some(&i(1))
    );
    assert_eq!(
        get_path(&stored, &["models", "model-b", "losses"]),
        Some(&i(1))
    );
}

#[test]
fn the_race_command_refuses_a_malformed_standings_file() {
    let dir = temp_dir("cli-standings-bad");
    let path = write_json(&dir, "race.json", &race_data());
    let standings_path = dir.join("standings.json");
    std::fs::write(&standings_path, "{\"models\": [1]}").expect("write");
    let (out, _, code) = run_cli(&[
        "race",
        &path_text(&path),
        "--standings",
        &path_text(&standings_path),
    ]);
    assert_eq!(code, 1);
    assert_eq!(
        lines_of(&out),
        vec![
            "invalid standings file",
            "defect field models has the wrong type",
        ]
    );
    assert_eq!(
        std::fs::read_to_string(&standings_path).expect("unchanged"),
        "{\"models\": [1]}"
    );
}

#[test]
fn the_adopt_command_writes_the_loser_patch() {
    let dir = temp_dir("cli-adopt");
    let path = write_json(&dir, "race.json", &race_data());
    let patches = dir.join("patches");
    let (out, _, code) = run_cli(&["adopt", &path_text(&path), &path_text(&patches)]);
    assert_eq!(code, 0);
    let target = patches.join("fix-the-parser-model-b.patch");
    assert_eq!(std::fs::read(&target).expect("bytes"), b"other diff");
    assert!(out.contains("fix-the-parser-model-b.patch"));
}

#[test]
fn the_adopt_command_refuses_a_race_with_no_winner() {
    let dir = temp_dir("cli-adopt-none");
    let path = write_json(&dir, "race.json", &no_winner_race());
    let patches = dir.join("patches");
    let (out, _, code) = run_cli(&["adopt", &path_text(&path), &path_text(&patches)]);
    assert_eq!(code, 1);
    assert_eq!(out.trim(), "no loser patch, the race had no winner");
    assert!(!patches.exists());
}

#[test]
fn the_discard_command_removes_the_patch_and_succeeds_twice() {
    let dir = temp_dir("cli-discard");
    let path = write_json(&dir, "race.json", &race_data());
    let patches = dir.join("patches");
    let (_, _, code) = run_cli(&["adopt", &path_text(&path), &path_text(&patches)]);
    assert_eq!(code, 0);
    let target = patches.join("fix-the-parser-model-b.patch");
    assert!(target.exists());
    let (_, _, code) = run_cli(&["discard", &path_text(&path), &path_text(&patches)]);
    assert_eq!(code, 0);
    assert!(!target.exists());
    let (_, _, code) = run_cli(&["discard", &path_text(&path), &path_text(&patches)]);
    assert_eq!(code, 0);
}

#[test]
fn the_discard_command_refuses_a_race_with_no_winner() {
    let dir = temp_dir("cli-discard-none");
    let path = write_json(&dir, "race.json", &no_winner_race());
    let patches = dir.join("patches");
    let (out, _, code) = run_cli(&["discard", &path_text(&path), &path_text(&patches)]);
    assert_eq!(code, 1);
    assert_eq!(out.trim(), "no loser patch, the race had no winner");
}

#[test]
fn the_standings_command_names_the_defects_of_a_malformed_file() {
    let dir = temp_dir("cli-standings-malformed");
    let path = dir.join("standings.json");
    std::fs::write(&path, "{}").expect("write");
    let (out, _, code) = run_cli(&["standings", &path_text(&path)]);
    assert_eq!(code, 1);
    assert_eq!(lines_of(&out)[0], "invalid standings file");
    assert!(out.contains("defect missing field models"));
}

#[test]
fn the_standings_command_names_an_unpaired_surrogate_in_a_model_key() {
    let dir = temp_dir("cli-standings-surrogate");
    let path = dir.join("standings.json");
    let text = "{\"models\": {\"bad\\ud800x\": {\"wins\": 0, \"losses\": 0, \"no_results\": 0, \"tokens\": 0, \"tokens_unreported\": 0}}}";
    std::fs::write(&path, text).expect("write");
    let (out, _, code) = run_cli(&["standings", &path_text(&path)]);
    assert_eq!(code, 1);
    assert_eq!(
        lines_of(&out),
        vec![
            "invalid standings file",
            "defect field models holds an unpaired surrogate",
        ]
    );
}

#[test]
fn the_race_command_refuses_a_model_holding_a_forged_verdict_line() {
    // The FIX-DH-13 refusal pinned at the command surface.
    let dir = temp_dir("cli-forged-race");
    let forged = obj(vec![
        ("task", s("t")),
        (
            "attempts",
            arr(vec![
                obj(vec![
                    ("model", s("prime-1\nverdict, shadow-1 wins")),
                    ("environment", s("box-a")),
                    ("result", s("green")),
                    ("finished_at", i(100)),
                    ("tokens", i(10)),
                    ("patch", s("first diff")),
                ]),
                obj(vec![
                    ("model", s("shadow-1")),
                    ("environment", s("box-b")),
                    ("result", s("green")),
                    ("finished_at", i(104)),
                    ("tokens", i(20)),
                    ("patch", s("second diff")),
                ]),
            ]),
        ),
        (
            "panel",
            arr(vec![
                obj(vec![
                    ("adjudicator", s("judge-a")),
                    ("chosen", s("shadow-1")),
                    ("confidence", f(0.9)),
                    ("reason", s("clear")),
                ]),
                obj(vec![
                    ("adjudicator", s("judge-b")),
                    ("chosen", s("shadow-1")),
                    ("confidence", f(0.9)),
                    ("reason", s("clear")),
                ]),
            ]),
        ),
    ]);
    let path = write_json(&dir, "race.json", &forged);
    let (out, _, code) = run_cli(&["race", &path_text(&path)]);
    assert_eq!(code, 1);
    assert_eq!(
        lines_of(&out),
        vec![
            "invalid recorded race",
            "defect attempt 0 field model holds a newline",
        ]
    );
}

#[test]
fn the_series_command_refuses_a_race_task_holding_forged_lines() {
    // The FIX-DH-13 refusal pinned at the series command.
    let dir = temp_dir("cli-forged-series");
    let forged_race = obj(vec![
        (
            "task",
            s("calm task\nrace 2, forged task, shadow-1 wins\ntally, prime-1 0 wins, shadow-1 9 wins, 0 no results"),
        ),
        (
            "attempts",
            arr(vec![
                obj(vec![
                    ("model", s("prime-1")),
                    ("environment", s("box-a")),
                    ("result", s("green")),
                    ("finished_at", i(100)),
                    ("tokens", i(10)),
                    ("patch", s("first diff")),
                ]),
                obj(vec![
                    ("model", s("shadow-1")),
                    ("environment", s("box-b")),
                    ("result", s("red")),
                    ("finished_at", i(130)),
                    ("tokens", i(20)),
                    ("patch", s("second diff")),
                ]),
            ]),
        ),
    ]);
    let forged = obj(vec![
        ("task", s("forgery series")),
        ("models", arr(vec![s("prime-1"), s("shadow-1")])),
        ("wins_target", i(3)),
        ("races", arr(vec![forged_race])),
    ]);
    let path = write_json(&dir, "series.json", &forged);
    let (out, _, code) = run_cli(&["series", &path_text(&path)]);
    assert_eq!(code, 1);
    assert_eq!(
        lines_of(&out),
        vec![
            "invalid series file",
            "defect race 0 field task holds a newline",
        ]
    );
}

#[test]
fn running_without_a_command_is_a_usage_error() {
    let (_, _, code) = run_cli(&[]);
    assert_eq!(code, 2);
}

// The port repair pins below. Each one names the finding it
// closes, and each was proven against the pre repair tree,
// where it fails, before it was allowed to stand here.

#[test]
fn a_top_level_help_option_with_a_value_draws_the_ignored_argument_refusal() {
    // Spec finding. The Python surface refuses a top level
    // --help=<value> with the ignored explicit argument error
    // at exit status 2, where the port once answered that the
    // command argument was required. The value is interpolated
    // through the repr mirror, so a value holding a single
    // quote draws double quotes.
    for (value, echoed) in [("1", "'1'"), ("", "''"), ("é", "'é'"), ("a'b", "\"a'b\"")] {
        let arg = format!("--help={}", value);
        let (_, err, code) = run_cli(&[&arg]);
        assert_eq!(code, 2, "{arg}");
        let last = err.lines().last().expect("an error line").to_string();
        assert_eq!(
            last,
            format!(
                "deadheat: error: argument -h/--help: ignored explicit argument {}",
                echoed
            ),
            "{arg}"
        );
    }
}

#[test]
fn a_subcommand_help_value_is_echoed_through_the_repr_mirror() {
    // Spec finding. The subcommand form of the same refusal
    // once interpolated its value raw between manual quotes,
    // where the Python surface runs it through the repr, so a
    // backslash doubles and a single quote flips the quotes.
    let (_, err, code) = run_cli(&["race", "--help=a\\b"]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert_eq!(
        last,
        "deadheat race: error: argument -h/--help: ignored explicit argument 'a\\\\b'"
    );
    let (_, err, code) = run_cli(&["race", "--help=a'b"]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert_eq!(
        last,
        "deadheat race: error: argument -h/--help: ignored explicit argument \"a'b\""
    );
}

#[test]
fn the_repr_mirror_escapes_the_code_points_the_python_repr_escapes() {
    // Spec finding. The old mirror held every character past
    // the ASCII range printable unless it was a control, where
    // the Python printable test refuses the separator, format,
    // and unassigned categories too. Each refused argument
    // below carries one of the code points the spec review
    // listed, and its invalid choice echo must carry the
    // escape the Python repr writes.
    for (point, escape) in [
        ('\u{200B}', "\\u200b"),
        ('\u{00A0}', "\\xa0"),
        ('\u{200E}', "\\u200e"),
        ('\u{FEFF}', "\\ufeff"),
        ('\u{2028}', "\\u2028"),
        ('\u{E0001}', "\\U000e0001"),
    ] {
        let arg = format!("bad{}x", point);
        let (_, err, code) = run_cli(&[&arg]);
        assert_eq!(code, 2, "{:?}", point);
        assert!(
            err.contains(&format!("invalid choice: 'bad{}x'", escape)),
            "{:?} escaped in {:?}",
            point,
            err
        );
    }
}

#[test]
fn the_columns_reading_takes_the_python_int_grammar() {
    // Spec finding. The COLUMNS reading once took ASCII
    // digits alone behind an optional plus. The Python int
    // conversion also takes underscores between digits, digits
    // of any Nd script at their values, and integers past 64
    // bits, which settle at the stored bound here. A refused
    // value falls through to the terminal reading, which names
    // eighty in this harness, whose output is no terminal.
    let columns = |value: &str| {
        std::env::set_var("COLUMNS", value);
        deadheat::cli::terminal_columns()
    };
    assert_eq!(columns("1_0"), 10);
    assert_eq!(columns("9_0"), 90);
    assert_eq!(columns("٩٠"), 90);
    assert_eq!(columns("+٩٠"), 90);
    assert_eq!(columns("４２"), 42);
    assert_eq!(columns(" 42 "), 42);
    assert_eq!(columns("999999999999999999999999999999"), 1_000_000);
    assert_eq!(columns("1__0"), 80);
    assert_eq!(columns("90_"), 80);
    assert_eq!(columns("_90"), 80);
    assert_eq!(columns("0"), 80);
    assert_eq!(columns("-3"), 80);
    assert_eq!(columns("²"), 80);
    assert_eq!(columns("abc"), 80);
    std::env::remove_var("COLUMNS");
}

#[test]
fn a_standings_sum_past_the_digit_limit_writes_nothing_and_prints_nothing() {
    // Red team Major 1. Two attempts of one model each carry
    // a token count of 4300 digits, which both loaders accept,
    // and their standings sum needs 4301 digits, which the
    // Python rendering refuses. The Python command exits 1
    // with no output and no standings file, and the port now
    // matches that surface exactly.
    let dir = temp_dir("cli-bigsum");
    let big = format!("6{}", "0".repeat(4299));
    let race_text = format!(
        "{{\"task\": \"big sum\", \"attempts\": [{{\"model\": \"a\", \"environment\": \"e1\", \"result\": \"green\", \"finished_at\": 10, \"tokens\": {0}, \"patch\": \"\"}}, {{\"model\": \"a\", \"environment\": \"e2\", \"result\": \"red\", \"finished_at\": 20, \"tokens\": {0}, \"patch\": \"\"}}]}}",
        big
    );
    let race_path = dir.join("race.json");
    std::fs::write(&race_path, race_text).expect("the race");
    let standings_path = dir.join("standings.json");
    let (out, _, code) = run_cli(&[
        "race",
        &path_text(&race_path),
        "--standings",
        &path_text(&standings_path),
    ]);
    assert_eq!(code, 1);
    assert_eq!(out, "");
    assert!(!standings_path.exists());
}

#[test]
fn a_standings_sum_at_exactly_the_digit_limit_renders() {
    // The other side of the same limit. A sum of exactly 4300
    // digits renders, and the standings file is written.
    let dir = temp_dir("cli-bigsum-at-limit");
    let big = format!("1{}", "0".repeat(4299));
    let race_text = format!(
        "{{\"task\": \"big sum\", \"attempts\": [{{\"model\": \"a\", \"environment\": \"e1\", \"result\": \"green\", \"finished_at\": 10, \"tokens\": {0}, \"patch\": \"\"}}, {{\"model\": \"b\", \"environment\": \"e2\", \"result\": \"red\", \"finished_at\": 20, \"tokens\": null, \"patch\": \"\"}}]}}",
        big
    );
    let race_path = dir.join("race.json");
    std::fs::write(&race_path, race_text).expect("the race");
    let standings_path = dir.join("standings.json");
    let (_, _, code) = run_cli(&[
        "race",
        &path_text(&race_path),
        "--standings",
        &path_text(&standings_path),
    ]);
    assert_eq!(code, 0);
    let stored = std::fs::read_to_string(&standings_path).expect("the standings");
    assert!(stored.contains(&big), "the 4300 digit total stands");
}

// Narrowed from #[cfg(unix)] to #[cfg(target_os = "linux")] as a recorded
// cross-platform correction because macOS APFS rejects non-UTF-8 0xFF byte
// sequences in on-disk filenames at std::fs::copy, whereas Linux filesystems
// permit raw byte filenames.
#[cfg(target_os = "linux")]
#[test]
fn a_filename_carrying_byte_ff_opens_and_echoes_raw() {
    // Red team Minor 3 and spec Minor 5. Byte 0xFF decodes to
    // the last surrogate escape unit, and the re-encode range
    // once stopped one short of it, so the byte opened as a
    // question mark and echoed as a replacement. The file
    // below carries the byte in its name and must open, and
    // the adopt echo must carry the raw byte back.
    use std::os::unix::ffi::OsStringExt;
    let dir = temp_dir("cli-ffname");
    let race_path = write_json(&dir, "race.json", &race_data());
    let mut name_bytes = dir.as_os_str().as_encoded_bytes().to_vec();
    name_bytes.push(b'/');
    name_bytes.extend_from_slice(b"race-");
    name_bytes.push(0xFF);
    name_bytes.extend_from_slice(b".json");
    let ff_path = std::path::PathBuf::from(std::ffi::OsString::from_vec(name_bytes.clone()));
    std::fs::copy(&race_path, &ff_path).expect("the byte named race");
    let args: Vec<deadheat::pytext::PText> = vec![
        deadheat::pytext::PText::from_text("race"),
        deadheat::cli::decode_arg(&name_bytes),
    ];
    let outcome = deadheat::cli::run(&args, 80);
    assert_eq!(outcome.code, 0);
    assert!(String::from_utf8_lossy(&outcome.stdout).contains("race fix the parser"));

    let mut folder_bytes = dir.as_os_str().as_encoded_bytes().to_vec();
    folder_bytes.extend_from_slice(b"/pat");
    folder_bytes.push(0xFF);
    folder_bytes.extend_from_slice(b"ch");
    let args: Vec<deadheat::pytext::PText> = vec![
        deadheat::pytext::PText::from_text("adopt"),
        deadheat::pytext::PText::from_text(&path_text(&race_path)),
        deadheat::cli::decode_arg(&folder_bytes),
    ];
    let outcome = deadheat::cli::run(&args, 80);
    assert_eq!(outcome.code, 0);
    assert!(
        outcome.stdout.contains(&0xFF),
        "the echo carries the raw byte, {:?}",
        outcome.stdout
    );
    let folder = std::path::PathBuf::from(std::ffi::OsString::from_vec(folder_bytes));
    assert!(folder.join("fix-the-parser-model-b.patch").exists());
}

#[test]
fn the_closed_pipe_exits_match_the_python_surface() {
    // Red team Minor 2 under PORT-10, and the middle band of
    // the port re-review under PORT-12. The binary is driven
    // through a python3 fixture that hands it a pipe whose
    // reader is already gone, the arrangement the red team
    // probed. The driver first measures each fixture output
    // on a live pipe and checks it lands in the band its case
    // means to pin, so a rendering drift cannot move a case
    // into another band silently.
    let dir = temp_dir("cli-pipes");
    let empty = dir.join("empty.json");
    std::fs::write(&empty, "{\"models\": {}}\n").expect("the empty standings");
    let standings = |name: &str, count: usize, full: bool| {
        let mut text = String::from("{\"models\": {");
        for index in 0..count {
            if index > 0 {
                text.push(',');
            }
            if full {
                text.push_str(&format!(
                    "\"model-{:04}\": {{\"wins\": 1, \"losses\": 2, \"no_results\": 3, \"tokens\": 123456, \"tokens_unreported\": 4}}",
                    index
                ));
            } else {
                text.push_str(&format!(
                    "\"model-{:04}\": {{\"wins\": 1, \"losses\": 2, \"no_results\": 3, \"tokens_unreported\": 4}}",
                    index
                ));
            }
        }
        text.push_str("}}\n");
        let path = dir.join(name);
        std::fs::write(&path, text).expect("the standings fixture");
        path
    };
    let big_path = standings("big.json", 400, true);
    let under_path = standings("under.json", 56, true);
    let band_low_path = standings("band-low.json", 57, true);
    let band_high_path = standings("band-high.json", 113, true);
    let over_path = standings("over.json", 114, true);
    let defects_path = standings("defects.json", 100, false);
    let missing = dir.join("nope.json");
    let script = dir.join("drive_pipes.py");
    std::fs::write(
        &script,
        r#"
import os, subprocess, sys
binary = sys.argv[1]
empty, big, under, band_low, band_high, over, defects, missing = sys.argv[2:10]
# label, argv, stream, wanted exit, band the open size must land in
CASES = [
    ("small", ["standings", empty], "stdout", 120, (0, 4096)),
    ("under", ["standings", under], "stdout", 120, (0, 4096)),
    ("band low", ["standings", band_low], "stdout", 0, (4097, 8191)),
    ("band high", ["standings", band_high], "stdout", 0, (4097, 8191)),
    ("band defects", ["standings", defects], "stdout", 1, (4097, 8191)),
    ("over", ["standings", over], "stdout", 1, (8192, 1 << 30)),
    ("large", ["standings", big], "stdout", 1, (8192, 1 << 30)),
    ("usage", [], "stderr", 120, None),
    ("help", ["race", "-h"], "stdout", 120, None),
    ("defects", ["standings", missing], "stdout", 120, None),
]
failed = []
for label, argv, stream, wanted, band in CASES:
    if band is not None:
        out = subprocess.run([binary] + argv, capture_output=True).stdout
        if not (band[0] <= len(out) <= band[1]):
            print(f"{label} open size {len(out)} outside band {band}")
            failed.append(label)
            continue
    read_fd, write_fd = os.pipe()
    os.close(read_fd)
    devnull = os.open(os.devnull, os.O_WRONLY)
    kwargs = {}
    if stream == "stdout":
        kwargs["stdout"] = write_fd
        kwargs["stderr"] = devnull
    else:
        kwargs["stderr"] = write_fd
        kwargs["stdout"] = devnull
    proc = subprocess.Popen([binary] + argv, **kwargs)
    os.close(write_fd)
    code = proc.wait()
    os.close(devnull)
    print(f"{label} exit {code} wanted {wanted}")
    if code != wanted:
        failed.append(label)
sys.exit(1 if failed else 0)
"#,
    )
    .expect("the driver");
    let output = std::process::Command::new("python3")
        .arg(&script)
        .arg(env!("CARGO_BIN_EXE_deadheat"))
        .arg(&empty)
        .arg(&big_path)
        .arg(&under_path)
        .arg(&band_low_path)
        .arg(&band_high_path)
        .arg(&over_path)
        .arg(&defects_path)
        .arg(&missing)
        .output()
        .expect("the driver runs");
    assert!(
        output.status.success(),
        "pipe exits: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn the_depths_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 23 enrolment, its brace list restated at the Round 25
    // enrolment as the charged mechanical consequence of the spells command
    // joining the list and restated again at the Round 26 enrolment as the
    // charged mechanical consequence of the reigns command joining it and
    // restated again at the Round 28 enrolment as the charged mechanical
    // consequence of the place command joining it and restated again at the
    // Round 29 enrolment as the charged mechanical consequence of the peak
    // command joining it and restated again at the Round 30 enrolment as
    // the charged mechanical consequence of the recovery command joining it
    // and restated again at the Round 31 enrolment as the charged
    // mechanical consequence of the laststand command joining it and
    // restated again at the Round 32 enrolment as the charged mechanical
    // consequence of the firststand command joining it and restated again
    // at the Round 33 enrolment as the charged mechanical consequence of
    // the firststrike command joining it and restated again at the Round 34
    // enrolment as the charged mechanical consequence of the firstreign
    // command joining it and restated again at the Round 35 enrolment as
    // the charged mechanical consequence of the lastreign command joining
    // it and restated again at the Round 36 enrolment as the charged
    // mechanical consequence of the leadchanges command joining it and
    // restated again at the Round 37 enrolment as the charged mechanical
    // consequence of the outset command joining it and restated again at
    // the Round 38 enrolment as the charged mechanical consequence of the
    // tail command joining it and restated again at the Round 39 enrolment
    // as the charged mechanical consequence of the crosshead command
    // joining it and restated again at the Round 40 enrolment as the
    // charged mechanical consequence of the crosstail command joining it
    // and restated again at the Round 41 enrolment as the charged
    // mechanical consequence of the firstspell command joining it and
    // restated again at the Round 42 enrolment as the charged mechanical
    // consequence of the lastspell command joining it and restated again at
    // the Round 43 enrolment as the charged mechanical consequence of the
    // firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The top level help names all fifty
    // commands in their standing order with depths standing after tenure
    // and spellends last after reignends, and the subcommand list carries
    // the depths line with its own text.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the depths report for one championship file"));
}

#[test]
fn the_depths_command_refuses_a_missing_file_and_a_near_miss_name() {
    // The Round 23 enrolment. The depths command with no file named draws
    // the required argument refusal in its own name at exit status 2, and
    // the near miss command name depth is refused as an invalid choice
    // naming all fifty commands, the choice list restated at the Round
    // 25 enrolment as the charged mechanical consequence of the spells
    // command joining it and restated again at the Round 26 enrolment as
    // the charged mechanical consequence of the reigns command joining it
    // and restated again at the Round 28 enrolment as the charged
    // mechanical consequence of the place command joining it and restated
    // again at the Round 29 enrolment as the charged mechanical consequence
    // of the peak command joining it and restated again at the Round 30
    // enrolment as the charged mechanical consequence of the recovery
    // command joining it and restated again at the Round 31 enrolment as
    // the charged mechanical consequence of the laststand command joining
    // it and restated again at the Round 32 enrolment as the charged
    // mechanical consequence of the firststand command joining it and
    // restated again at the Round 33 enrolment as the charged mechanical
    // consequence of the firststrike command joining it and restated again
    // at the Round 34 enrolment as the charged mechanical consequence of
    // the firstreign command joining it and restated again at the Round 35
    // enrolment as the charged mechanical consequence of the lastreign
    // command joining it and restated again at the Round 36 enrolment as
    // the charged mechanical consequence of the leadchanges command joining
    // it and restated again at the Round 37 enrolment as the charged
    // mechanical consequence of the outset command joining it and restated
    // again at the Round 38 enrolment as the charged mechanical consequence
    // of the tail command joining it and restated again at the Round 39
    // enrolment as the charged mechanical consequence of the crosshead
    // command joining it and restated again at the Round 40 enrolment as
    // the charged mechanical consequence of the crosstail command joining
    // it and restated again at the Round 41 enrolment as the charged
    // mechanical consequence of the firstspell command joining it and
    // restated again at the Round 42 enrolment as the charged mechanical
    // consequence of the lastspell command joining it and restated again at
    // the Round 43 enrolment as the charged mechanical consequence of the
    // firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it, as every sibling near miss stands
    // refused.
    let (_, err, code) = run_cli(&["depths"]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert_eq!(
        last,
        "deadheat depths: error: the following arguments are required: file"
    );
    let source = examples().join("championship.json");
    let (_, err, code) = run_cli(&["depth", source.to_str().expect("utf8")]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert!(last.contains("invalid choice: 'depth' (choose from 'race'"));
    assert!(last.ends_with(
        "'tenure', 'depths', 'spells', 'reigns', 'place', 'peak', 'recovery', 'laststand', 'firststand', 'firststrike', 'firstreign', 'lastreign', 'leadchanges', 'outset', 'tail', 'crosshead', 'crosstail', 'firstspell', 'lastspell', 'firstclash', 'lastclash', 'crossclash', 'tailclash', 'endclash', 'standclash', 'runbalance', 'reignends', 'spellends')"
    ));
}

#[test]
fn the_depths_command_prints_the_report_for_the_constructed_pair() {
    // The Round 23 enrolment. The depths report over
    // the constructed depths pair read from the
    // dispatch, byte for byte against its golden, the
    // first series standing in section form at the
    // figure two and the second taking no section.
    let source = examples().join("constructed-depths.json");
    let (out, _, code) = run_cli(&["depths", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("constructed-depths-depths.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed depths drill one"));
    assert!(out.contains("deepest deficit 2 over the decided record"));
    assert!(!out.contains("series 2,"));
}

#[test]
fn the_spells_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 25 enrolment, its brace list restated at the Round 26
    // enrolment as the charged mechanical consequence of the reigns command
    // joining the list and restated again at the Round 28 enrolment as the
    // charged mechanical consequence of the place command joining it and
    // restated again at the Round 29 enrolment as the charged mechanical
    // consequence of the peak command joining it and restated again at the
    // Round 30 enrolment as the charged mechanical consequence of the
    // recovery command joining it and restated again at the Round 31
    // enrolment as the charged mechanical consequence of the laststand
    // command joining it and restated again at the Round 32 enrolment as
    // the charged mechanical consequence of the firststand command joining
    // it and restated again at the Round 33 enrolment as the charged
    // mechanical consequence of the firststrike command joining it and
    // restated again at the Round 34 enrolment as the charged mechanical
    // consequence of the firstreign command joining it and restated again
    // at the Round 35 enrolment as the charged mechanical consequence of
    // the lastreign command joining it and restated again at the Round 36
    // enrolment as the charged mechanical consequence of the leadchanges
    // command joining it and restated again at the Round 37 enrolment as
    // the charged mechanical consequence of the outset command joining it
    // and restated again at the Round 38 enrolment as the charged
    // mechanical consequence of the tail command joining it and restated
    // again at the Round 39 enrolment as the charged mechanical consequence
    // of the crosshead command joining it and restated again at the Round
    // 40 enrolment as the charged mechanical consequence of the crosstail
    // command joining it and restated again at the Round 41 enrolment as
    // the charged mechanical consequence of the firstspell command joining
    // it and restated again at the Round 42 enrolment as the charged
    // mechanical consequence of the lastspell command joining it and
    // restated again at the Round 43 enrolment as the charged mechanical
    // consequence of the firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The top level help
    // names all fifty commands in their standing order with spellends last after reignends, and the subcommand list carries the spells line
    // with its own text.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the spells report for one championship file"));
}

#[test]
fn the_spells_command_refuses_a_missing_file_and_a_near_miss_name() {
    // The Round 25 enrolment. The spells command with no file named draws
    // the required argument refusal in its own name at exit status 2, and
    // the near miss command name spell is refused as an invalid choice
    // naming all fifty commands, the choice list restated at the Round
    // 26 enrolment as the charged mechanical consequence of the reigns
    // command joining it and restated again at the Round 28 enrolment as
    // the charged mechanical consequence of the place command joining it
    // and restated again at the Round 29 enrolment as the charged
    // mechanical consequence of the peak command joining it and restated
    // again at the Round 30 enrolment as the charged mechanical consequence
    // of the recovery command joining it and restated again at the Round 31
    // enrolment as the charged mechanical consequence of the laststand
    // command joining it and restated again at the Round 32 enrolment as
    // the charged mechanical consequence of the firststand command joining
    // it and restated again at the Round 33 enrolment as the charged
    // mechanical consequence of the firststrike command joining it and
    // restated again at the Round 34 enrolment as the charged mechanical
    // consequence of the firstreign command joining it and restated again
    // at the Round 35 enrolment as the charged mechanical consequence of
    // the lastreign command joining it and restated again at the Round 36
    // enrolment as the charged mechanical consequence of the leadchanges
    // command joining it and restated again at the Round 37 enrolment as
    // the charged mechanical consequence of the outset command joining it
    // and restated again at the Round 38 enrolment as the charged
    // mechanical consequence of the tail command joining it and restated
    // again at the Round 39 enrolment as the charged mechanical consequence
    // of the crosshead command joining it and restated again at the Round
    // 40 enrolment as the charged mechanical consequence of the crosstail
    // command joining it and restated again at the Round 41 enrolment as
    // the charged mechanical consequence of the firstspell command joining
    // it and restated again at the Round 42 enrolment as the charged
    // mechanical consequence of the lastspell command joining it and
    // restated again at the Round 43 enrolment as the charged mechanical
    // consequence of the firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it, as every sibling
    // near miss stands refused.
    let (_, err, code) = run_cli(&["spells"]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert_eq!(
        last,
        "deadheat spells: error: the following arguments are required: file"
    );
    let source = examples().join("championship.json");
    let (_, err, code) = run_cli(&["spell", source.to_str().expect("utf8")]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert!(last.contains("invalid choice: 'spell' (choose from 'race'"));
    assert!(last.ends_with(
        "'tenure', 'depths', 'spells', 'reigns', 'place', 'peak', 'recovery', 'laststand', 'firststand', 'firststrike', 'firstreign', 'lastreign', 'leadchanges', 'outset', 'tail', 'crosshead', 'crosstail', 'firstspell', 'lastspell', 'firstclash', 'lastclash', 'crossclash', 'tailclash', 'endclash', 'standclash', 'runbalance', 'reignends', 'spellends')"
    ));
}

#[test]
fn the_spells_command_prints_the_report_for_the_constructed_pair() {
    // The Round 25 enrolment. The spells report over
    // the constructed spells pair read from the
    // dispatch, byte for byte against its golden, the
    // first series standing in section form at the
    // figure three in a behind count of five and the
    // second taking no section.
    let source = examples().join("constructed-spells.json");
    let (out, _, code) = run_cli(&["spells", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("constructed-spells-spells.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed spells drill one"));
    assert!(out.contains("longest spell 3, behind count 5 over the decided record"));
    assert!(!out.contains("series 2,"));
}

#[test]
fn the_reigns_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 26 enrolment, its brace list restated at the Round 28
    // enrolment as the charged mechanical consequence of the place command
    // joining the list and restated again at the Round 29 enrolment as the
    // charged mechanical consequence of the peak command joining it and
    // restated again at the Round 30 enrolment as the charged mechanical
    // consequence of the recovery command joining it and restated again at
    // the Round 31 enrolment as the charged mechanical consequence of the
    // laststand command joining it and restated again at the Round 32
    // enrolment as the charged mechanical consequence of the firststand
    // command joining it and restated again at the Round 33 enrolment as
    // the charged mechanical consequence of the firststrike command joining
    // it and restated again at the Round 34 enrolment as the charged
    // mechanical consequence of the firstreign command joining it and
    // restated again at the Round 35 enrolment as the charged mechanical
    // consequence of the lastreign command joining it and restated again at
    // the Round 36 enrolment as the charged mechanical consequence of the
    // leadchanges command joining it and restated again at the Round 37
    // enrolment as the charged mechanical consequence of the outset command
    // joining it and restated again at the Round 38 enrolment as the
    // charged mechanical consequence of the tail command joining it and
    // restated again at the Round 39 enrolment as the charged mechanical
    // consequence of the crosshead command joining it and restated again at
    // the Round 40 enrolment as the charged mechanical consequence of the
    // crosstail command joining it and restated again at the Round 41
    // enrolment as the charged mechanical consequence of the firstspell
    // command joining it and restated again at the Round 42 enrolment as
    // the charged mechanical consequence of the lastspell command joining
    // it and restated again at the Round 43 enrolment as the charged
    // mechanical consequence of the firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The top
    // level help names all fifty commands in their standing order with
    // spellends last after reignends, and the subcommand list carries the
    // reigns line with its own text.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the reigns report for one championship file"));
}

#[test]
fn the_reigns_command_refuses_a_missing_file_and_a_near_miss_name() {
    // The Round 26 enrolment. The reigns command with no file named draws
    // the required argument refusal in its own name at exit status 2, and
    // the near miss command name reign is refused as an invalid choice
    // naming all fifty commands, the choice list restated at the Round
    // 28 enrolment as the charged mechanical consequence of the place
    // command joining it and restated again at the Round 29 enrolment as
    // the charged mechanical consequence of the peak command joining it and
    // restated again at the Round 30 enrolment as the charged mechanical
    // consequence of the recovery command joining it and restated again at
    // the Round 31 enrolment as the charged mechanical consequence of the
    // laststand command joining it and restated again at the Round 32
    // enrolment as the charged mechanical consequence of the firststand
    // command joining it and restated again at the Round 33 enrolment as
    // the charged mechanical consequence of the firststrike command joining
    // it and restated again at the Round 34 enrolment as the charged
    // mechanical consequence of the firstreign command joining it and
    // restated again at the Round 35 enrolment as the charged mechanical
    // consequence of the lastreign command joining it and restated again at
    // the Round 36 enrolment as the charged mechanical consequence of the
    // leadchanges command joining it and restated again at the Round 37
    // enrolment as the charged mechanical consequence of the outset command
    // joining it and restated again at the Round 38 enrolment as the
    // charged mechanical consequence of the tail command joining it and
    // restated again at the Round 39 enrolment as the charged mechanical
    // consequence of the crosshead command joining it and restated again at
    // the Round 40 enrolment as the charged mechanical consequence of the
    // crosstail command joining it and restated again at the Round 41
    // enrolment as the charged mechanical consequence of the firstspell
    // command joining it and restated again at the Round 42 enrolment as
    // the charged mechanical consequence of the lastspell command joining
    // it and restated again at the Round 43 enrolment as the charged
    // mechanical consequence of the firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it, as every
    // sibling near miss stands refused.
    let (_, err, code) = run_cli(&["reigns"]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert_eq!(
        last,
        "deadheat reigns: error: the following arguments are required: file"
    );
    let source = examples().join("championship.json");
    let (_, err, code) = run_cli(&["reign", source.to_str().expect("utf8")]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert!(last.contains("invalid choice: 'reign' (choose from 'race'"));
    assert!(last.ends_with(
        "'tenure', 'depths', 'spells', 'reigns', 'place', 'peak', 'recovery', 'laststand', 'firststand', 'firststrike', 'firstreign', 'lastreign', 'leadchanges', 'outset', 'tail', 'crosshead', 'crosstail', 'firstspell', 'lastspell', 'firstclash', 'lastclash', 'crossclash', 'tailclash', 'endclash', 'standclash', 'runbalance', 'reignends', 'spellends')"
    ));
}

#[test]
fn the_reigns_command_prints_the_report_for_the_constructed_pair() {
    // The Round 26 enrolment. The reigns report over
    // the constructed reigns pair read from the
    // dispatch, byte for byte against its golden, the
    // first series standing in section form at the
    // figure three in a front count of five and the
    // second taking no section.
    let source = examples().join("constructed-reigns.json");
    let (out, _, code) = run_cli(&["reigns", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("constructed-reigns-reigns.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed reigns drill one"));
    assert!(out.contains("longest reign 3, front count 5 over the decided record"));
    assert!(!out.contains("series 2,"));
}

#[test]
fn the_place_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 28 enrolment, its brace list restated at the Round 29
    // enrolment as the charged mechanical consequence of the peak command
    // joining the list and restated again at the Round 30 enrolment as the
    // charged mechanical consequence of the recovery command joining it and
    // restated again at the Round 31 enrolment as the charged mechanical
    // consequence of the laststand command joining it and restated again at
    // the Round 32 enrolment as the charged mechanical consequence of the
    // firststand command joining it and restated again at the Round 33
    // enrolment as the charged mechanical consequence of the firststrike
    // command joining it and restated again at the Round 34 enrolment as
    // the charged mechanical consequence of the firstreign command joining
    // it and restated again at the Round 35 enrolment as the charged
    // mechanical consequence of the lastreign command joining it and
    // restated again at the Round 36 enrolment as the charged mechanical
    // consequence of the leadchanges command joining it and restated again
    // at the Round 37 enrolment as the charged mechanical consequence of
    // the outset command joining it and restated again at the Round 38
    // enrolment as the charged mechanical consequence of the tail command
    // joining it and restated again at the Round 39 enrolment as the
    // charged mechanical consequence of the crosshead command joining it
    // and restated again at the Round 40 enrolment as the charged
    // mechanical consequence of the crosstail command joining it and
    // restated again at the Round 41 enrolment as the charged mechanical
    // consequence of the firstspell command joining it and restated again
    // at the Round 42 enrolment as the charged mechanical consequence of
    // the lastspell command joining it and restated again at the Round 43
    // enrolment as the charged mechanical consequence of the firstclash
    // command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The top level help names all fifty commands
    // in their standing order with spellends last after reignends, and the
    // subcommand list carries the place line with its own text.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the place report for one championship file"));
}

#[test]
fn the_place_command_refuses_a_missing_file_and_a_near_miss_name() {
    // The Round 28 enrolment. The place command with no file named draws
    // the required argument refusal in its own name at exit status 2, and
    // the near miss command name plac is refused as an invalid choice
    // naming all fifty commands, the choice list restated at the Round
    // 29 enrolment as the charged mechanical consequence of the peak
    // command joining it and restated again at the Round 30 enrolment as
    // the charged mechanical consequence of the recovery command joining it
    // and restated again at the Round 31 enrolment as the charged
    // mechanical consequence of the laststand command joining it and
    // restated again at the Round 32 enrolment as the charged mechanical
    // consequence of the firststand command joining it and restated again
    // at the Round 33 enrolment as the charged mechanical consequence of
    // the firststrike command joining it and restated again at the Round 34
    // enrolment as the charged mechanical consequence of the firstreign
    // command joining it and restated again at the Round 35 enrolment as
    // the charged mechanical consequence of the lastreign command joining
    // it and restated again at the Round 36 enrolment as the charged
    // mechanical consequence of the leadchanges command joining it and
    // restated again at the Round 37 enrolment as the charged mechanical
    // consequence of the outset command joining it and restated again at
    // the Round 38 enrolment as the charged mechanical consequence of the
    // tail command joining it and restated again at the Round 39 enrolment
    // as the charged mechanical consequence of the crosshead command
    // joining it and restated again at the Round 40 enrolment as the
    // charged mechanical consequence of the crosstail command joining it
    // and restated again at the Round 41 enrolment as the charged
    // mechanical consequence of the firstspell command joining it and
    // restated again at the Round 42 enrolment as the charged mechanical
    // consequence of the lastspell command joining it and restated again at
    // the Round 43 enrolment as the charged mechanical consequence of the
    // firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it, as every sibling near miss stands
    // refused.
    let (_, err, code) = run_cli(&["place"]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert_eq!(
        last,
        "deadheat place: error: the following arguments are required: file"
    );
    let source = examples().join("championship.json");
    let (_, err, code) = run_cli(&["plac", source.to_str().expect("utf8")]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert!(last.contains("invalid choice: 'plac' (choose from 'race'"));
    assert!(last.ends_with(
        "'tenure', 'depths', 'spells', 'reigns', 'place', 'peak', 'recovery', 'laststand', 'firststand', 'firststrike', 'firstreign', 'lastreign', 'leadchanges', 'outset', 'tail', 'crosshead', 'crosstail', 'firstspell', 'lastspell', 'firstclash', 'lastclash', 'crossclash', 'tailclash', 'endclash', 'standclash', 'runbalance', 'reignends', 'spellends')"
    ));
}

#[test]
fn the_place_command_prints_the_report_for_the_constructed_pair() {
    // The Round 28 enrolment. The place report over
    // the constructed place pair read from the
    // dispatch, byte for byte against its golden, the
    // first series standing in section form at the
    // figure two in a place of four and the second
    // taking no section.
    let source = examples().join("constructed-place.json");
    let (out, _, code) = run_cli(&["place", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("constructed-place-place.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed place drill one"));
    assert!(out.contains("deepest deficit 2, place 4 over the decided record"));
    assert!(!out.contains("series 2,"));
}

#[test]
fn the_peak_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 29 enrolment, its brace list restated at the Round 30
    // enrolment as the charged mechanical consequence of the recovery
    // command joining it and restated again at the Round 31 enrolment as
    // the charged mechanical consequence of the laststand command joining
    // it and restated again at the Round 32 enrolment as the charged
    // mechanical consequence of the firststand command joining it and
    // restated again at the Round 33 enrolment as the charged mechanical
    // consequence of the firststrike command joining it and restated again
    // at the Round 34 enrolment as the charged mechanical consequence of
    // the firstreign command joining it and restated again at the Round 35
    // enrolment as the charged mechanical consequence of the lastreign
    // command joining it and restated again at the Round 36 enrolment as
    // the charged mechanical consequence of the leadchanges command joining
    // it and restated again at the Round 37 enrolment as the charged
    // mechanical consequence of the outset command joining it and restated
    // again at the Round 38 enrolment as the charged mechanical consequence
    // of the tail command joining it and restated again at the Round 39
    // enrolment as the charged mechanical consequence of the crosshead
    // command joining it and restated again at the Round 40 enrolment as
    // the charged mechanical consequence of the crosstail command joining
    // it and restated again at the Round 41 enrolment as the charged
    // mechanical consequence of the firstspell command joining it and
    // restated again at the Round 42 enrolment as the charged mechanical
    // consequence of the lastspell command joining it and restated again at
    // the Round 43 enrolment as the charged mechanical consequence of the
    // firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The top level help names all fifty
    // commands in their standing order with spellends last after reignends, and the subcommand list carries the peak line with its own
    // text.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the peak report for one championship file"));
}

#[test]
fn the_peak_command_refuses_a_missing_file_and_a_near_miss_name() {
    // The Round 29 enrolment. The peak command with no file named draws the
    // required argument refusal in its own name at exit status 2, and the
    // near miss command name pea is refused as an invalid choice naming all
    // fifty commands, the choice list restated at the Round 30
    // enrolment as the charged mechanical consequence of the recovery
    // command joining it and restated again at the Round 31 enrolment as
    // the charged mechanical consequence of the laststand command joining
    // it and restated again at the Round 32 enrolment as the charged
    // mechanical consequence of the firststand command joining it and
    // restated again at the Round 33 enrolment as the charged mechanical
    // consequence of the firststrike command joining it and restated again
    // at the Round 34 enrolment as the charged mechanical consequence of
    // the firstreign command joining it and restated again at the Round 35
    // enrolment as the charged mechanical consequence of the lastreign
    // command joining it and restated again at the Round 36 enrolment as
    // the charged mechanical consequence of the leadchanges command joining
    // it and restated again at the Round 37 enrolment as the charged
    // mechanical consequence of the outset command joining it and restated
    // again at the Round 38 enrolment as the charged mechanical consequence
    // of the tail command joining it and restated again at the Round 39
    // enrolment as the charged mechanical consequence of the crosshead
    // command joining it and restated again at the Round 40 enrolment as
    // the charged mechanical consequence of the crosstail command joining
    // it and restated again at the Round 41 enrolment as the charged
    // mechanical consequence of the firstspell command joining it and
    // restated again at the Round 42 enrolment as the charged mechanical
    // consequence of the lastspell command joining it and restated again at
    // the Round 43 enrolment as the charged mechanical consequence of the
    // firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it, as every sibling near miss stands
    // refused.
    let (_, err, code) = run_cli(&["peak"]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert_eq!(
        last,
        "deadheat peak: error: the following arguments are required: file"
    );
    let source = examples().join("championship.json");
    let (_, err, code) = run_cli(&["pea", source.to_str().expect("utf8")]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert!(last.contains("invalid choice: 'pea' (choose from 'race'"));
    assert!(last.ends_with(
        "'tenure', 'depths', 'spells', 'reigns', 'place', 'peak', 'recovery', 'laststand', 'firststand', 'firststrike', 'firstreign', 'lastreign', 'leadchanges', 'outset', 'tail', 'crosshead', 'crosstail', 'firstspell', 'lastspell', 'firstclash', 'lastclash', 'crossclash', 'tailclash', 'endclash', 'standclash', 'runbalance', 'reignends', 'spellends')"
    ));
}

#[test]
fn the_peak_command_prints_the_report_for_the_constructed_pair() {
    // The Round 29 enrolment. The peak report over
    // the constructed peak pair read from the
    // dispatch, byte for byte against its golden, the
    // first series standing in section form at the
    // figure one in a place of three and the second
    // taking no section.
    let source = examples().join("constructed-peak.json");
    let (out, _, code) = run_cli(&["peak", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("constructed-peak-peak.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed peak drill one"));
    assert!(out.contains("largest lead 1, place 3 over the decided record"));
    assert!(!out.contains("series 2,"));
}

#[test]
fn the_recovery_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 30 enrolment, its brace list restated at the Round 31
    // enrolment as the charged mechanical consequence of the laststand
    // command joining it and restated again at the Round 32 enrolment as
    // the charged mechanical consequence of the firststand command joining
    // it and restated again at the Round 33 enrolment as the charged
    // mechanical consequence of the firststrike command joining it and
    // restated again at the Round 34 enrolment as the charged mechanical
    // consequence of the firstreign command joining it and restated again
    // at the Round 35 enrolment as the charged mechanical consequence of
    // the lastreign command joining it and restated again at the Round 36
    // enrolment as the charged mechanical consequence of the leadchanges
    // command joining it and restated again at the Round 37 enrolment as
    // the charged mechanical consequence of the outset command joining it
    // and restated again at the Round 38 enrolment as the charged
    // mechanical consequence of the tail command joining it and restated
    // again at the Round 39 enrolment as the charged mechanical consequence
    // of the crosshead command joining it and restated again at the Round
    // 40 enrolment as the charged mechanical consequence of the crosstail
    // command joining it and restated again at the Round 41 enrolment as
    // the charged mechanical consequence of the firstspell command joining
    // it and restated again at the Round 42 enrolment as the charged
    // mechanical consequence of the lastspell command joining it and
    // restated again at the Round 43 enrolment as the charged mechanical
    // consequence of the firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The top level help
    // names all fifty commands in their standing order with spellends last after reignends, and the subcommand list carries the recovery
    // line with its own text.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the recovery report for one championship file"));
}

#[test]
fn the_recovery_command_refuses_a_missing_file_and_a_near_miss_name() {
    // The Round 30 enrolment. The recovery command with no file named draws
    // the required argument refusal in its own name at exit status 2, and
    // the near miss command name recover is refused as an invalid choice
    // naming all fifty commands, the choice list restated at the Round
    // 31 enrolment as the charged mechanical consequence of the laststand
    // command joining it and restated again at the Round 32 enrolment as
    // the charged mechanical consequence of the firststand command joining
    // it and restated again at the Round 33 enrolment as the charged
    // mechanical consequence of the firststrike command joining it and
    // restated again at the Round 34 enrolment as the charged mechanical
    // consequence of the firstreign command joining it and restated again
    // at the Round 35 enrolment as the charged mechanical consequence of
    // the lastreign command joining it and restated again at the Round 36
    // enrolment as the charged mechanical consequence of the leadchanges
    // command joining it and restated again at the Round 37 enrolment as
    // the charged mechanical consequence of the outset command joining it
    // and restated again at the Round 38 enrolment as the charged
    // mechanical consequence of the tail command joining it and restated
    // again at the Round 39 enrolment as the charged mechanical consequence
    // of the crosshead command joining it and restated again at the Round
    // 40 enrolment as the charged mechanical consequence of the crosstail
    // command joining it and restated again at the Round 41 enrolment as
    // the charged mechanical consequence of the firstspell command joining
    // it and restated again at the Round 42 enrolment as the charged
    // mechanical consequence of the lastspell command joining it and
    // restated again at the Round 43 enrolment as the charged mechanical
    // consequence of the firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it, as every sibling
    // near miss stands refused.
    let (_, err, code) = run_cli(&["recovery"]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert_eq!(
        last,
        "deadheat recovery: error: the following arguments are required: file"
    );
    let source = examples().join("championship.json");
    let (_, err, code) = run_cli(&["recover", source.to_str().expect("utf8")]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert!(last.contains("invalid choice: 'recover' (choose from 'race'"));
    assert!(last.ends_with(
        "'tenure', 'depths', 'spells', 'reigns', 'place', 'peak', 'recovery', 'laststand', 'firststand', 'firststrike', 'firstreign', 'lastreign', 'leadchanges', 'outset', 'tail', 'crosshead', 'crosstail', 'firstspell', 'lastspell', 'firstclash', 'lastclash', 'crossclash', 'tailclash', 'endclash', 'standclash', 'runbalance', 'reignends', 'spellends')"
    ));
}

#[test]
fn the_recovery_command_prints_the_report_for_the_constructed_pair() {
    // The Round 30 enrolment. The recovery report over
    // the constructed recovery pair read from the
    // dispatch, byte for byte against its golden, the
    // first series standing in section form at an answer
    // of five in a depth of two and the second taking no
    // section.
    let source = examples().join("constructed-recovery.json");
    let (out, _, code) = run_cli(&["recovery", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("constructed-recovery-recovery.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed recovery drill one"));
    assert!(out.contains("deepest deficit 2, answer 5 over the decided record"));
    assert!(!out.contains("series 2,"));
}

#[test]
fn the_laststand_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 31 enrolment, its brace list restated at the Round 32
    // enrolment as the charged mechanical consequence of the firststand
    // command joining it and restated again at the Round 33 enrolment as
    // the charged mechanical consequence of the firststrike command joining
    // it and restated again at the Round 34 enrolment as the charged
    // mechanical consequence of the firstreign command joining it and
    // restated again at the Round 35 enrolment as the charged mechanical
    // consequence of the lastreign command joining it and restated again at
    // the Round 36 enrolment as the charged mechanical consequence of the
    // leadchanges command joining it and restated again at the Round 37
    // enrolment as the charged mechanical consequence of the outset command
    // joining it and restated again at the Round 38 enrolment as the
    // charged mechanical consequence of the tail command joining it and
    // restated again at the Round 39 enrolment as the charged mechanical
    // consequence of the crosshead command joining it and restated again at
    // the Round 40 enrolment as the charged mechanical consequence of the
    // crosstail command joining it and restated again at the Round 41
    // enrolment as the charged mechanical consequence of the firstspell
    // command joining it and restated again at the Round 42 enrolment as
    // the charged mechanical consequence of the lastspell command joining
    // it and restated again at the Round 43 enrolment as the charged
    // mechanical consequence of the firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The top
    // level help names all fifty commands in their standing order with
    // spellends last after reignends, and the subcommand list carries the
    // laststand line with its own text.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the laststand report for one championship file"));
}

#[test]
fn the_laststand_command_refuses_a_missing_file_and_a_near_miss_name() {
    // The Round 31 enrolment. The laststand command with no file named
    // draws the required argument refusal in its own name at exit status 2,
    // and the near miss command name laststan is refused as an invalid
    // choice naming all fifty commands, the choice list restated at the
    // Round 32 enrolment as the charged mechanical consequence of the
    // firststand command joining it and restated again at the Round 33
    // enrolment as the charged mechanical consequence of the firststrike
    // command joining it and restated again at the Round 34 enrolment as
    // the charged mechanical consequence of the firstreign command joining
    // it and restated again at the Round 35 enrolment as the charged
    // mechanical consequence of the lastreign command joining it and
    // restated again at the Round 36 enrolment as the charged mechanical
    // consequence of the leadchanges command joining it and restated again
    // at the Round 37 enrolment as the charged mechanical consequence of
    // the outset command joining it and restated again at the Round 38
    // enrolment as the charged mechanical consequence of the tail command
    // joining it and restated again at the Round 39 enrolment as the
    // charged mechanical consequence of the crosshead command joining it
    // and restated again at the Round 40 enrolment as the charged
    // mechanical consequence of the crosstail command joining it and
    // restated again at the Round 41 enrolment as the charged mechanical
    // consequence of the firstspell command joining it and restated again
    // at the Round 42 enrolment as the charged mechanical consequence of
    // the lastspell command joining it and restated again at the Round 43
    // enrolment as the charged mechanical consequence of the firstclash
    // command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it, as every sibling near miss stands refused.
    let (_, err, code) = run_cli(&["laststand"]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert_eq!(
        last,
        "deadheat laststand: error: the following arguments are required: file"
    );
    let source = examples().join("championship.json");
    let (_, err, code) = run_cli(&["laststan", source.to_str().expect("utf8")]);
    assert_eq!(code, 2);
    let last = err.lines().last().expect("an error line").to_string();
    assert!(last.contains("invalid choice: 'laststan' (choose from 'race'"));
    assert!(last.ends_with(
        "'tenure', 'depths', 'spells', 'reigns', 'place', 'peak', 'recovery', 'laststand', 'firststand', 'firststrike', 'firstreign', 'lastreign', 'leadchanges', 'outset', 'tail', 'crosshead', 'crosstail', 'firstspell', 'lastspell', 'firstclash', 'lastclash', 'crossclash', 'tailclash', 'endclash', 'standclash', 'runbalance', 'reignends', 'spellends')"
    ));
}

#[test]
fn the_laststand_command_prints_the_report_for_the_constructed_pair() {
    // The Round 31 enrolment. The laststand report over
    // the constructed laststand pair read from the
    // dispatch, byte for byte against its golden, the
    // first series standing in section form at a last
    // stand of two and the second taking no section.
    let source = examples().join("constructed-laststand.json");
    let (out, _, code) = run_cli(&["laststand", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("constructed-laststand-laststand.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
    assert!(out.contains("series 1, the constructed laststand drill one"));
    assert!(out.contains("last stand 2 over the decided record"));
    assert!(!out.contains("series 2,"));
}

#[test]
fn the_firststand_command_prints_the_survey_report() {
    // The Round 32 enrolment. The firststand command
    // at the survey championship, its output standing
    // byte for byte as the survey firststand golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under Z-1, the survey series whose
    // longest run stands above their first gaining or
    // losing their sections there, under Z-2, its
    // sections standing for the series whose last run
    // classes them held, under Z-3, the winner's
    // opening run classing the survey fields there,
    // under Z-4, its held series at a first stand of
    // two losing their sections at the cut of three,
    // under Z-5, the classes standing exchanged there,
    // under Z-7, its single series drawing sections
    // there, and under Z-8, every first stand standing
    // one above its count there. It stands under Z-6,
    // the survey carrying no series without reply.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["firststand", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-firststand.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_firststand_command_prints_the_championship_example_report() {
    // The Round 32 enrolment. The firststand command
    // at the championship example, its output standing
    // byte for byte as the championship firststand
    // golden stands, the two lines of the report over
    // a championship carrying no held series. It falls
    // under Z-3, the panel series' winner opening at
    // three there and drawing a section, under Z-5,
    // the pilot standing held under the exchange and
    // drawing a section, under Z-6, the panel standing
    // single there and moving the closing, under Z-7,
    // the pilot standing held there at its first stand
    // of one and drawing a section, and under Z-8, the
    // pilot's first stand standing at two there and
    // drawing a section.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["firststand", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-firststand.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("firststand, 2 series, 0 held, 1 single, 1 without reply, 0 no winner"));
}

#[test]
fn the_firststand_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 32 enrolment, its brace list restated at the Round 33
    // enrolment as the charged mechanical consequence of the firststrike
    // command joining it and restated again at the Round 34 enrolment as
    // the charged mechanical consequence of the firstreign command joining
    // it and restated again at the Round 35 enrolment as the charged
    // mechanical consequence of the lastreign command joining it and
    // restated again at the Round 36 enrolment as the charged mechanical
    // consequence of the leadchanges command joining it and restated again
    // at the Round 37 enrolment as the charged mechanical consequence of
    // the outset command joining it and restated again at the Round 38
    // enrolment as the charged mechanical consequence of the tail command
    // joining it and restated again at the Round 39 enrolment as the
    // charged mechanical consequence of the crosshead command joining it
    // and restated again at the Round 40 enrolment as the charged
    // mechanical consequence of the crosstail command joining it and
    // restated again at the Round 41 enrolment as the charged mechanical
    // consequence of the firstspell command joining it and restated again
    // at the Round 42 enrolment as the charged mechanical consequence of
    // the lastspell command joining it and restated again at the Round 43
    // enrolment as the charged mechanical consequence of the firstclash
    // command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The firststand command standing named among all
    // fifty commands in the help text, the command table declared and
    // counted at fifty with spellends standing last in it after reignends, and the subcommand list carrying the firststand line with
    // its own text. The pin is characterization under the variant family,
    // the table's own statement standing outside DH-62's reading, so it
    // falls under no variant of Z-1 to Z-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the firststand report for one championship file"));
}

#[test]
fn the_firststrike_command_prints_the_survey_report() {
    // The Round 33 enrolment. The firststrike command
    // at the survey championship, its output standing
    // byte for byte as the survey firststrike golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under AA-1, the survey series whose
    // longest run stands above their first strike
    // gaining or losing their sections there, under
    // AA-2, its sections standing for the series whose
    // closing run classes them in a run, under AA-3,
    // the loser's first run classing the survey fields
    // there, under AA-5, the classes standing exchanged
    // there, under AA-6, the opening runs and the from
    // behind seats classing the survey fields there,
    // under AA-7, its alone series drawing sections
    // there, and under AA-8, every first strike standing
    // one above its count there. It stands under AA-4,
    // no survey strike standing at two for the raised
    // cut to move.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["firststrike", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-firststrike.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_firststrike_command_prints_the_championship_example_report() {
    // The Round 33 enrolment. The firststrike command
    // at the championship example, its output standing
    // byte for byte as the championship firststrike
    // golden stands, the full report over a championship
    // whose two series both stand in a run. It falls
    // under AA-2, the pilot's closing run standing at
    // one there and its section falling away, under
    // AA-3, the losers' first runs moving both series
    // there, under AA-4, the pilot's strike of two
    // classing alone there and its section falling
    // away, under AA-5, the classes standing exchanged
    // there and both sections falling away, under AA-7,
    // the sections standing for the alone series and
    // this championship carrying none, and under AA-8,
    // every first strike standing raised there and the
    // figure lines moving. It stands under AA-1, both
    // strikes standing at their longest runs, and under
    // AA-6, both winners opening with the runs this
    // reading counts.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["firststrike", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-firststrike.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("firststrike, 2 series, 2 in a run, 0 alone, 0 no winner"));
}

#[test]
fn the_firststrike_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 33 enrolment, its brace list restated at the Round 34
    // enrolment as the charged mechanical consequence of the firstreign
    // command joining it and restated again at the Round 35 enrolment as
    // the charged mechanical consequence of the lastreign command joining
    // it and restated again at the Round 36 enrolment as the charged
    // mechanical consequence of the leadchanges command joining it and
    // restated again at the Round 37 enrolment as the charged mechanical
    // consequence of the outset command joining it and restated again at
    // the Round 38 enrolment as the charged mechanical consequence of the
    // tail command joining it and restated again at the Round 39 enrolment
    // as the charged mechanical consequence of the crosshead command
    // joining it and restated again at the Round 40 enrolment as the
    // charged mechanical consequence of the crosstail command joining it
    // and restated again at the Round 41 enrolment as the charged
    // mechanical consequence of the firstspell command joining it and
    // restated again at the Round 42 enrolment as the charged mechanical
    // consequence of the lastspell command joining it and restated again at
    // the Round 43 enrolment as the charged mechanical consequence of the
    // firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The firststrike command standing named
    // among all fifty commands in the help text, the command table
    // declared and counted at fifty with spellends standing last in it after reignends, and the subcommand list carrying the firststrike
    // line with its own text. The pin is characterization under the variant
    // family, the table's own statement standing outside DH-64's reading,
    // so it falls under no variant of AA-1 to AA-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the firststrike report for one championship file"));
}

#[test]
fn the_firstreign_command_prints_the_survey_report() {
    // The Round 34 enrolment. The firstreign command
    // at the survey championship, its output standing
    // byte for byte as the survey firstreign golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under BB-1, the survey series whose
    // longest reign stands above their first reign
    // gaining or losing their sections there, under
    // BB-2, its sections standing for the series whose
    // front count classes them held there, under BB-3,
    // the closing reigns classing the survey fields
    // there, under BB-4, the survey series standing at
    // a first reign of two classing single there and
    // its section falling away, under BB-5, the classes
    // standing exchanged there, under BB-6, the losers'
    // seats classing the survey fields there, under
    // BB-7, its single series drawing sections there,
    // and under BB-8, every reign running through the
    // level standings of the survey fields there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["firstreign", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-firstreign.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_firstreign_command_prints_the_championship_example_report() {
    // The Round 34 enrolment. The firstreign command
    // at the championship example, its output standing
    // byte for byte as the championship firstreign
    // golden stands, the full report over a championship
    // whose two series both stand held. It falls under
    // BB-5, the classes standing exchanged there and
    // both sections falling away, under BB-6, the
    // losers' seats moving both series there, and under
    // BB-7, the sections standing for the single series
    // and this championship carrying none. It stands
    // under BB-1, both first reigns standing at their
    // longest reigns, under BB-2, both series standing
    // unbroken with their first reigns at their front
    // counts, under BB-3, both closing reigns standing
    // at their first reigns, under BB-4, both reigns
    // standing held at the raised cut, and under BB-8,
    // neither record carrying a level standing for the
    // count to run through.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["firstreign", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-firstreign.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("firstreign, 2 series, 2 held, 0 single, 0 no winner"));
}

#[test]
fn the_firstreign_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 34 enrolment, its brace list restated at the Round 35
    // enrolment as the charged mechanical consequence of the lastreign
    // command joining it and restated again at the Round 36 enrolment as
    // the charged mechanical consequence of the leadchanges command joining
    // it and restated again at the Round 37 enrolment as the charged
    // mechanical consequence of the outset command joining it and restated
    // again at the Round 38 enrolment as the charged mechanical consequence
    // of the tail command joining it and restated again at the Round 39
    // enrolment as the charged mechanical consequence of the crosshead
    // command joining it and restated again at the Round 40 enrolment as
    // the charged mechanical consequence of the crosstail command joining
    // it and restated again at the Round 41 enrolment as the charged
    // mechanical consequence of the firstspell command joining it and
    // restated again at the Round 42 enrolment as the charged mechanical
    // consequence of the lastspell command joining it and restated again at
    // the Round 43 enrolment as the charged mechanical consequence of the
    // firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The firstreign command standing named
    // among all fifty commands in the help text, the command table
    // declared and counted at fifty with spellends standing last in it after reignends, and the subcommand list carrying the firstreign line
    // with its own text. The pin is characterization under the variant
    // family, the table's own statement standing outside DH-66's reading,
    // so it falls under no variant of BB-1 to BB-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the firstreign report for one championship file"));
}

#[test]
fn the_lastreign_command_prints_the_survey_report() {
    // The Round 35 enrolment. The lastreign command
    // at the survey championship, its output standing
    // byte for byte as the survey lastreign golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under CC-1, the survey series whose
    // longest reign stands above their last reign
    // gaining or losing their sections there, under
    // CC-2, its sections standing for the series whose
    // front count classes them held there, under CC-3,
    // the first reigns classing the survey fields
    // there, under CC-4, the survey series standing at
    // a last reign of two classing single there and
    // its section falling away, under CC-5, the classes
    // standing exchanged there, under CC-6, the losers'
    // seats classing the survey fields there, under
    // CC-7, its single series drawing sections there,
    // and under CC-8, every reign running through the
    // level standings of the survey fields there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["lastreign", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-lastreign.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_lastreign_command_prints_the_championship_example_report() {
    // The Round 35 enrolment. The lastreign command
    // at the championship example, its output standing
    // byte for byte as the championship lastreign
    // golden stands, the full report over a championship
    // whose two series both stand held. It falls under
    // CC-5, the classes standing exchanged there and
    // both sections falling away, under CC-6, the
    // losers' seats moving both series there, and under
    // CC-7, the sections standing for the single series
    // and this championship carrying none. It stands
    // under CC-1, both last reigns standing at their
    // longest reigns, under CC-2, both series standing
    // with their last reigns at their front counts,
    // under CC-3, both last reigns standing at their
    // first reigns, under CC-4, both reigns standing
    // held at the raised cut, and under CC-8, neither
    // record carrying a level standing inside its
    // closing span for the count to run through.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["lastreign", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-lastreign.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("lastreign, 2 series, 2 held, 0 single, 0 no winner"));
}

#[test]
fn the_lastreign_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 35 enrolment, its brace list restated at the Round 36
    // enrolment as the charged mechanical consequence of the leadchanges
    // command joining it and restated again at the Round 37 enrolment as
    // the charged mechanical consequence of the outset command joining it
    // and restated again at the Round 38 enrolment as the charged
    // mechanical consequence of the tail command joining it and restated
    // again at the Round 39 enrolment as the charged mechanical consequence
    // of the crosshead command joining it and restated again at the Round
    // 40 enrolment as the charged mechanical consequence of the crosstail
    // command joining it and restated again at the Round 41 enrolment as
    // the charged mechanical consequence of the firstspell command joining
    // it and restated again at the Round 42 enrolment as the charged
    // mechanical consequence of the lastspell command joining it and
    // restated again at the Round 43 enrolment as the charged mechanical
    // consequence of the firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The lastreign
    // command standing named among all fifty commands in the help text,
    // the command table declared and counted at fifty with spellends standing last in it after reignends, and the subcommand list carrying
    // the lastreign line with its own text. The pin is characterization
    // under the variant family, the table's own statement standing outside
    // DH-68's reading, so it falls under no variant of CC-1 to CC-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the lastreign report for one championship file"));
}

#[test]
fn the_leadchanges_command_prints_the_survey_report() {
    // The Round 36 enrolment. The leadchanges command
    // at the survey championship, its output standing
    // byte for byte as the survey leadchanges golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under DD-1, the level counts of the
    // survey fields standing as their figures there,
    // under DD-2, the record changes classing the
    // survey fields there, under DD-3, the passes to
    // the winner alone classing the swung series
    // turned there, under DD-4, the swung cut standing
    // at three and the swung series falling to turned
    // there, under DD-5, the classes standing exchanged
    // there, under DD-6, its turned series drawing
    // sections there and its swung series losing
    // theirs, and under DD-8, the passes to the loser
    // alone classing the survey fields there. It stands
    // under DD-7, the survey changes standing at the
    // coarsened count under the level as ahead count
    // and no survey render moving there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["leadchanges", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-leadchanges.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_leadchanges_command_prints_the_championship_example_report() {
    // The Round 36 enrolment. The leadchanges command
    // at the championship example, its output standing
    // byte for byte as the championship leadchanges
    // golden stands, the full report over a championship
    // whose two series both stand never behind and
    // neither section standing. It falls under DD-2
    // alone, the pilot series' record changes standing
    // at two there, classing it swung and gaining its
    // section. It stands under DD-1, both level counts
    // standing at nought there, under DD-3 and DD-8,
    // no pass of either direction standing in either
    // record, under DD-4, no series standing at the
    // raised cut, under DD-5, the classes standing
    // exchanged over two never behind series and the
    // closing standing word for word, under DD-6, the
    // sections standing for the turned series and this
    // championship carrying none, and under DD-7, the
    // coarsened counts standing at the changes over
    // two records carrying no level standing.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["leadchanges", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-leadchanges.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("leadchanges, 2 series, 0 swung, 0 turned, 2 never behind, 0 no winner"));
}

#[test]
fn the_leadchanges_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 36 enrolment, its brace list restated at the Round 37
    // enrolment as the charged mechanical consequence of the outset command
    // joining it and restated again at the Round 38 enrolment as the
    // charged mechanical consequence of the tail command joining it and
    // restated again at the Round 39 enrolment as the charged mechanical
    // consequence of the crosshead command joining it and restated again at
    // the Round 40 enrolment as the charged mechanical consequence of the
    // crosstail command joining it and restated again at the Round 41
    // enrolment as the charged mechanical consequence of the firstspell
    // command joining it and restated again at the Round 42 enrolment as
    // the charged mechanical consequence of the lastspell command joining
    // it and restated again at the Round 43 enrolment as the charged
    // mechanical consequence of the firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The
    // leadchanges command standing named among all fifty commands in
    // the help text, the command table declared and counted at fifty
    // with spellends standing last in it after reignends, and the
    // subcommand list carrying the leadchanges line with its own text. The
    // pin is characterization under the variant family, the table's own
    // statement standing outside DH-70's reading, so it falls under no
    // variant of DD-1 to DD-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the leadchanges report for one championship file"));
}

#[test]
fn the_outset_command_prints_the_survey_report() {
    // The Round 37 enrolment. The outset command
    // at the survey championship, its output standing
    // byte for byte as the survey outset golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under EE-2, the longest reigns of the
    // survey fields standing as their first figures
    // there, under EE-5, the classes standing exchanged
    // there, under EE-6, its matched series drawing
    // sections there and its spell longer series
    // carrying none to lose, and under EE-8, the first
    // stands standing as the second figures there. It
    // stands under EE-1, the first spells standing at
    // the longest spells at every survey series there,
    // under EE-3, the last spells classing the survey
    // series as the first spells do there, under EE-4,
    // the last reigns standing at the first reigns at
    // the survey seats the closing reads there, and
    // under EE-7, the first strikes standing at the
    // first reigns at those seats there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["outset", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-outset.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_outset_command_prints_the_championship_example_report() {
    // The Round 37 enrolment. The outset command
    // at the championship example, its output standing
    // byte for byte as the championship outset golden
    // stands, the full report over a championship
    // whose two series both stand reign longer and
    // neither section standing. It falls under EE-5
    // alone, the classes standing exchanged there and
    // both series drawing their sections. It stands
    // under EE-1, the first spells standing at none as
    // the longest spells do over both series there,
    // under EE-2 and EE-4, the longest and last reigns
    // standing above the first spells of none there,
    // under EE-3, the last spells standing at none
    // there, under EE-6, the sections standing for the
    // matched series and this championship carrying
    // none, and under EE-7 and EE-8, the first strikes
    // and first stands leaving both series reign
    // longer there.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["outset", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-outset.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("outset, 2 series, 2 reign longer, 0 spell longer, 0 matched, 0 no winner"));
}

#[test]
fn the_outset_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 37 enrolment, its brace list restated at the Round 38
    // enrolment as the charged mechanical consequence of the tail command
    // joining it and restated again at the Round 39 enrolment as the
    // charged mechanical consequence of the crosshead command joining it
    // and restated again at the Round 40 enrolment as the charged
    // mechanical consequence of the crosstail command joining it and
    // restated again at the Round 41 enrolment as the charged mechanical
    // consequence of the firstspell command joining it and restated again
    // at the Round 42 enrolment as the charged mechanical consequence of
    // the lastspell command joining it and restated again at the Round 43
    // enrolment as the charged mechanical consequence of the firstclash
    // command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The outset command standing named among all
    // fifty commands in the help text, the command table declared and
    // counted at fifty with spellends standing last in it after reignends, and the subcommand list carrying the outset line with its
    // own text. The pin is characterization under the variant family, the
    // table's own statement standing outside DH-72's reading, so it falls
    // under no variant of EE-1 to EE-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the outset report for one championship file"));
}

#[test]
fn the_tail_command_prints_the_survey_report() {
    // The Round 38 enrolment. The tail command
    // at the survey championship, its output standing
    // byte for byte as the survey tail golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under FF-2, the longest reigns of the
    // survey fields standing as their first figures
    // there, under FF-5, the classes standing exchanged
    // there, under FF-6, its matched series drawing
    // sections there, under FF-7, the closing runs
    // standing as their first figures there, and
    // under FF-8, the last stands standing as the
    // second figures there. It stands under FF-1, the
    // longest spells standing at the last spells at
    // every survey series there, under FF-3, the first
    // spells classing the survey series as the last
    // spells do there, and under FF-4, the first reigns
    // standing at the last reigns at the survey seats
    // the closing reads there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["tail", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("survey-championship-tail.txt")).expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_tail_command_prints_the_championship_example_report() {
    // The Round 38 enrolment. The tail command
    // at the championship example, its output standing
    // byte for byte as the championship tail golden
    // stands, the full report over a championship
    // whose two series both stand reign longer and
    // neither section standing. It falls under FF-5
    // alone, the classes standing exchanged there and
    // both series drawing their sections. It stands
    // under FF-1 and FF-3, the longest and first
    // spells standing at none as the last spells do
    // over both series there, under FF-2 and FF-4, the
    // longest and first reigns standing above the
    // last spells of none there, under FF-6, the
    // sections standing for the matched series and
    // this championship carrying none, under FF-7,
    // the closing runs leaving both series reign
    // longer there, and under FF-8, the last stands
    // standing at none as the last spells do there.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["tail", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-tail.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("tail, 2 series, 2 reign longer, 0 spell longer, 0 matched, 0 no winner"));
}

#[test]
fn the_tail_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 38 enrolment, its brace list restated at the Round 39
    // enrolment as the charged mechanical consequence of the crosshead
    // command joining it and restated again at the Round 40 enrolment as
    // the charged mechanical consequence of the crosstail command joining
    // it and restated again at the Round 41 enrolment as the charged
    // mechanical consequence of the firstspell command joining it and
    // restated again at the Round 42 enrolment as the charged mechanical
    // consequence of the lastspell command joining it and restated again at
    // the Round 43 enrolment as the charged mechanical consequence of the
    // firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The tail command standing named among
    // all fifty commands in the help text, the command table declared
    // and counted at fifty with spellends standing last in it after reignends, and the subcommand list carrying the tail line with its
    // own text. The pin is characterization under the variant family, the
    // table's own statement standing outside DH-74's reading, so it falls
    // under no variant of FF-1 to FF-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the tail report for one championship file"));
}

#[test]
fn the_crosshead_command_prints_the_survey_report() {
    // The Round 39 enrolment. The crosshead command
    // at the survey championship, its output standing
    // byte for byte as the survey crosshead golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under GG-2, the longest reigns of the
    // survey fields standing as their first figures
    // there, under GG-5, the classes standing exchanged
    // there, under GG-6, its matched series drawing
    // sections there, under GG-7, the closing runs
    // standing as their first figures there, and
    // under GG-8, the last stands standing as the
    // second figures there. It stands under GG-1, the
    // longest spells standing at the last spells at
    // every survey series there, under GG-3, the last
    // reigns classing the survey series as the first
    // reigns do there, and under GG-4, the first
    // spells standing at the last spells at the survey
    // seats the closing reads there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["crosshead", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-crosshead.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_crosshead_command_prints_the_championship_example_report() {
    // The Round 39 enrolment. The crosshead command
    // at the championship example, its output standing
    // byte for byte as the championship crosshead golden
    // stands, the full report over a championship
    // whose two series both stand reign longer and
    // neither section standing. It falls under GG-5
    // alone, the classes standing exchanged there and
    // both series drawing their sections. It stands
    // under GG-1 and GG-4, the longest and first
    // spells standing at none as the last spells do
    // over both series there, under GG-2 and GG-3, the
    // longest and last reigns standing above the
    // last spells of none there, under GG-6, the
    // sections standing for the matched series and
    // this championship carrying none, under GG-7,
    // the closing runs leaving both series reign
    // longer there, and under GG-8, the last stands
    // standing at none as the last spells do there.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["crosshead", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-crosshead.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("crosshead, 2 series, 2 reign longer, 0 spell longer, 0 matched, 0 no winner"));
}

#[test]
fn the_crosshead_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 39 enrolment, its brace list restated at the Round 40
    // enrolment as the charged mechanical consequence of the crosstail
    // command joining it and restated again at the Round 41 enrolment as
    // the charged mechanical consequence of the firstspell command joining
    // it and restated again at the Round 42 enrolment as the charged
    // mechanical consequence of the lastspell command joining it and
    // restated again at the Round 43 enrolment as the charged mechanical
    // consequence of the firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The crosshead
    // command standing named among all fifty commands in the help
    // text, the command table declared and counted at fifty with
    // tailclash standing last in it after crossclash, and the subcommand
    // list carrying the crosshead line with its own text. The pin is
    // characterization under the variant family, the table's own statement
    // standing outside DH-76's reading, so it falls under no variant of
    // GG-1 to GG-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the crosshead report for one championship file"));
}

#[test]
fn the_crosstail_command_prints_the_survey_report() {
    // The Round 40 enrolment. The crosstail command
    // at the survey championship, its output standing
    // byte for byte as the survey crosstail golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under HH-2, the longest reigns of the
    // survey fields standing as their first figures
    // there, under HH-5, the classes standing exchanged
    // there, under HH-6, its matched series drawing
    // sections there, under HH-7, the closing runs
    // standing as their first figures there, and
    // under HH-8, the last stands standing as the
    // second figures there. It stands under HH-1, the
    // longest spells standing at the first spells at
    // every survey series there, under HH-3, the first
    // reigns classing the survey series as the last
    // reigns do there, and under HH-4, the last
    // spells standing at the first spells at the survey
    // seats the closing reads there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["crosstail", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-crosstail.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_crosstail_command_prints_the_championship_example_report() {
    // The Round 40 enrolment. The crosstail command
    // at the championship example, its output standing
    // byte for byte as the championship crosstail golden
    // stands, the full report over a championship
    // whose two series both stand reign longer and
    // neither section standing. It falls under HH-5
    // alone, the classes standing exchanged there and
    // both series drawing their sections. It stands
    // under HH-1 and HH-4, the longest and last
    // spells standing at none as the first spells do
    // over both series there, under HH-2 and HH-3, the
    // longest and first reigns standing above the
    // first spells of none there, under HH-6, the
    // sections standing for the matched series and
    // this championship carrying none, under HH-7,
    // the closing runs leaving both series reign
    // longer there, and under HH-8, the last stands
    // of one and none leaving both series reign
    // longer there.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["crosstail", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-crosstail.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("crosstail, 2 series, 2 reign longer, 0 spell longer, 0 matched, 0 no winner"));
}

#[test]
fn the_crosstail_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 40 enrolment, its brace list restated at the Round 41
    // enrolment as the charged mechanical consequence of the firstspell
    // command joining it and restated again at the Round 42 enrolment as
    // the charged mechanical consequence of the lastspell command joining
    // it and restated again at the Round 43 enrolment as the charged
    // mechanical consequence of the firstclash command joining it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The
    // crosstail command standing named among all fifty commands in the
    // help text, the command table declared and counted at fifty with
    // tailclash standing last in it after crossclash, and the subcommand
    // list carrying the crosstail line with its own text. The pin is
    // characterization under the variant family, the table's own statement
    // standing outside DH-78's reading, so it falls under no variant of
    // HH-1 to HH-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the crosstail report for one championship file"));
}

#[test]
fn the_firstspell_command_prints_the_survey_report() {
    // The Round 41 enrolment. The firstspell command
    // at the survey championship, its output standing
    // byte for byte as the survey firstspell golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under JJ-3, the first reigns of the
    // survey fields standing as their figures there,
    // under JJ-5, the classes standing exchanged
    // there, under JJ-6, its single series drawing
    // sections there, under JJ-7, the closing runs
    // standing as their figures there, and under
    // JJ-8, the first stands standing as their
    // figures there. It stands under JJ-1 and JJ-2,
    // the longest and last spells classing the survey
    // series as the first spells do there, and under
    // JJ-4, the behind counts classing them so there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["firstspell", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-firstspell.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_firstspell_command_prints_the_championship_example_report() {
    // The Round 41 enrolment. The firstspell command
    // at the championship example, its output standing
    // byte for byte as the championship firstspell
    // golden stands, the full report over a
    // championship whose two series both stand never
    // behind and neither section standing. It falls
    // under JJ-3, the first reigns moving the render
    // there, under JJ-7, the closing runs moving it
    // there, and under JJ-8, the first stands moving
    // it there. It stands under JJ-1, JJ-2, and JJ-4,
    // the longest spells, the last spells, and the
    // behind counts standing at none as the first
    // spells do over both series there, under JJ-5,
    // never behind standing unchanged under the
    // exchange there, and under JJ-6, the sections
    // standing for the single series and this
    // championship carrying none there.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["firstspell", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-firstspell.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("firstspell, 2 series, 0 held, 0 single, 2 never behind, 0 no winner"));
}

#[test]
fn the_firstspell_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 41 enrolment, its brace list restated at the Round 42
    // enrolment as the charged mechanical consequence of the lastspell
    // command joining it and restated again at the Round 43 enrolment as
    // the charged mechanical consequence of the firstclash command joining
    // it and restated again at the Round 44 enrolment as the charged mechanical consequence of the lastclash command joining it and restated again at the Round 45 enrolment as the charged mechanical consequence of the crossclash command joining it and restated again at the Round 46 enrolment as the charged mechanical consequence of the tailclash command joining it and restated again at the Round 47 enrolment as the charged mechanical consequence of the endclash command joining it and restated again at the Round 49 enrolment as the charged mechanical consequence of the standclash command joining it and restated again at the Round 50 enrolment as the charged mechanical consequence of the runbalance command joining it and restated again at the Round 51 enrolment as the charged mechanical consequence of the reignends command joining it and restated again at the Round 52 enrolment as the charged mechanical consequence of the spellends command joining it. The firstspell command standing named among all fifty
    // commands in the help text, the command table declared and counted at
    // fifty with spellends standing last in it after reignends, and
    // the subcommand list carrying the firstspell line with its own text.
    // The pin is characterization under the variant family, the table's own
    // statement standing outside DH-80's reading, so it falls under no
    // variant of JJ-1 to JJ-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the firstspell report for one championship file"));
}

#[test]
fn the_lastspell_command_prints_the_survey_report() {
    // The Round 42 enrolment. The lastspell command
    // at the survey championship, its output standing
    // byte for byte as the survey lastspell golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under KK-3, the first reigns of the
    // survey fields standing as their figures there,
    // under KK-5, the classes standing exchanged
    // there, under KK-6, its single series drawing
    // sections there, under KK-7, the closing runs
    // standing as their figures there, and under
    // KK-8, the first stands standing as their
    // figures there. It stands under KK-1 and KK-2,
    // the longest and first spells classing the survey
    // series as the last spells do there, and under
    // KK-4, the behind counts classing them so there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["lastspell", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-lastspell.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_lastspell_command_prints_the_championship_example_report() {
    // The Round 42 enrolment. The lastspell command
    // at the championship example, its output standing
    // byte for byte as the championship lastspell
    // golden stands, the full report over a
    // championship whose two series both stand never
    // behind and neither section standing. It falls
    // under KK-3, the first reigns moving the render
    // there, under KK-7, the closing runs moving it
    // there, and under KK-8, the first stands moving
    // it there. It stands under KK-1, KK-2, and KK-4,
    // the longest spells, the first spells, and the
    // behind counts standing at none as the last
    // spells do over both series there, under KK-5,
    // never behind standing unchanged under the
    // exchange there, and under KK-6, the sections
    // standing for the single series and this
    // championship carrying none there.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["lastspell", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-lastspell.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("lastspell, 2 series, 0 held, 0 single, 2 never behind, 0 no winner"));
}

#[test]
fn the_lastspell_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 42 enrolment. The lastspell command
    // standing named among all fifty commands in
    // the help text, the command table declared and
    // counted at fifty with spellends standing last in it after reignends, and the subcommand
    // list carrying the lastspell line with its own
    // text. The pin is characterization under the
    // variant family, the table's own statement
    // standing outside DH-82's reading, so it falls
    // under no variant of KK-1 to KK-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the lastspell report for one championship file"));
}
#[test]
fn the_firstclash_command_prints_the_survey_report() {
    // The Round 43 enrolment. The firstclash command
    // at the survey championship, its output standing
    // byte for byte as the survey firstclash golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under LL-1, LL-2, LL-4, LL-5, LL-6,
    // LL-7, and LL-8, the closing runs, the last
    // stands, the first spells, the exchange, the
    // sections, the longest runs, and the longest
    // stands moving the render there. It stands under
    // LL-3, the first reigns classing the survey
    // series as their first strikes do there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["firstclash", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-firstclash.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_firstclash_command_prints_the_championship_example_report() {
    // The Round 43 enrolment. The firstclash command
    // at the championship example, its output standing
    // byte for byte as the championship firstclash
    // golden stands, the full report over a
    // championship whose two series both stand strike
    // longer and neither section standing. It falls
    // under LL-1, the closing run of its first series
    // moving the render there, under LL-5, the classes
    // standing exchanged there, and under LL-6, the
    // sections standing for the strike longer series
    // there. It stands under LL-2, LL-3, LL-4, LL-7,
    // and LL-8, the last stands, the first reigns, the
    // first spells, the longest runs, and the longest
    // stands leaving both series strike longer there.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["firstclash", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-firstclash.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "firstclash, 2 series, 2 strike longer, 0 stand longer, 0 matched, 0 no winner"
    ));
}

#[test]
fn the_firstclash_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 43 enrolment. The firstclash command
    // standing named among all fifty commands in
    // the help text, the command table declared and
    // counted at fifty with spellends standing last in it after reignends, and the subcommand
    // list carrying the firstclash line with its own
    // text. The pin is characterization under the
    // variant family, the table's own statement
    // standing outside DH-84's reading, so it falls
    // under no variant of LL-1 to LL-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the firstclash report for one championship file"));
}

#[test]
fn the_lastclash_command_prints_the_survey_report() {
    // The Round 44 enrolment. The lastclash command
    // at the survey championship, its output standing
    // byte for byte as the survey lastclash golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under MM-1, MM-2, MM-3, MM-4, MM-5,
    // MM-6, and MM-7, the first strikes, the first
    // stands, the first reigns, the first spells, the
    // exchange, the sections, and the longest runs
    // moving the render there. It stands under MM-8,
    // the longest stands classing the survey series
    // as their last stands do there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["lastclash", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-lastclash.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_lastclash_command_prints_the_championship_example_report() {
    // The Round 44 enrolment. The lastclash command
    // at the championship example, its output standing
    // byte for byte as the championship lastclash
    // golden stands, the full report over a
    // championship whose two series stand matched and
    // closing longer and neither section standing. It
    // falls under MM-1, the first strike of its first
    // series moving the render there, under MM-3, its
    // first reign moving it there, under MM-4, its
    // first spell of none moving it there, under MM-5,
    // the classes standing exchanged there, under
    // MM-6, the sections standing for the closing
    // longer series there, and under MM-7, its first
    // series' longest run moving the render there. It
    // stands under MM-2 and MM-8, the first stands and
    // the longest stands leaving both series at their
    // lastclash classes there.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["lastclash", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-lastclash.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "lastclash, 2 series, 1 closing longer, 0 stand longer, 1 matched, 0 no winner"
    ));
}

#[test]
fn the_lastclash_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 44 enrolment. The lastclash command
    // standing named among all fifty commands in
    // the help text, the command table declared and
    // counted at fifty with spellends standing last in it after reignends, and the subcommand
    // list carrying the lastclash line with its own
    // text. The pin is characterization under the
    // variant family, the table's own statement
    // standing outside DH-86's reading, so it falls
    // under no variant of MM-1 to MM-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the lastclash report for one championship file"));
}

#[test]
fn the_crossclash_command_prints_the_survey_report() {
    // The Round 45 enrolment. The crossclash command
    // at the survey championship, its output standing
    // byte for byte as the survey crossclash golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // It falls under NN-1, NN-2, NN-4, NN-5,
    // NN-6, and NN-7, the closing runs, the first
    // stands, the first spells, the exchange, the
    // sections, and the longest runs
    // moving the render there. It stands under NN-3,
    // the first reigns classing the survey series
    // as their first strikes do there, and under NN-8,
    // the longest stands classing the survey series
    // as their last stands do there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["crossclash", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-crossclash.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_crossclash_command_prints_the_championship_example_report() {
    // The Round 45 enrolment. The crossclash command
    // at the championship example, its output standing
    // byte for byte as the championship crossclash
    // golden stands, the full report over a
    // championship whose two series stand strike
    // longer and neither section standing. It
    // falls under NN-1, the closing run of its first
    // series moving the render there, under NN-5,
    // the classes standing exchanged there, and
    // under NN-6, the sections standing for the strike
    // longer series there. It stands under NN-2 and
    // NN-8, the first stands and the longest stands
    // leaving both series at their crossclash classes
    // there, under NN-3, its first reigns classing
    // both series strike longer as their first strikes
    // do there, under NN-4, its first spells of none
    // leaving both series there, and under NN-7, its
    // longest runs standing at the first strikes at
    // both series there.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["crossclash", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-crossclash.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "crossclash, 2 series, 2 strike longer, 0 stand longer, 0 matched, 0 no winner"
    ));
}

#[test]
fn the_crossclash_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 45 enrolment. The crossclash command
    // standing named among all fifty commands in
    // the help text, the command table declared and
    // counted at fifty with spellends standing last in it after reignends, and the subcommand
    // list carrying the crossclash line with its own
    // text. The pin is characterization under the
    // variant family, the table's own statement
    // standing outside DH-88's reading, so it falls
    // under no variant of NN-1 to NN-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the crossclash report for one championship file"));
}

#[test]
fn the_tailclash_command_prints_the_survey_report() {
    // The Round 46 enrolment. The tailclash command
    // at the survey championship, its output standing
    // byte for byte as the survey tailclash golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // Fails under OO-1, the second series classing
    // closing longer there and its section falling
    // away while the first series draws one. Fails
    // under OO-2 and OO-8,
    // the third series joining the second in
    // the stand longer class there and the
    // closing standing at two, two, and two.
    // Fails under OO-3, the closing standing
    // at four, one, and one there. Fails under
    // OO-4 and OO-7, the closing standing at
    // five, none, and one there. Fails under
    // OO-5, the exchange standing the closing
    // at one, three, and two. Fails under
    // OO-6, the sections standing for the
    // closing longer series there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["tailclash", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-tailclash.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_tailclash_command_prints_the_championship_example_report() {
    // The Round 46 enrolment. The tailclash command
    // at the championship example, its output standing
    // byte for byte as the championship tailclash
    // golden stands, the full report over a
    // championship whose two series stand matched and
    // closing longer and neither section standing.
    // Fails under OO-1 and OO-7, its first series'
    // first strike and longest run standing at two
    // there and classing it closing longer. Fails
    // under OO-3, its first series' last reign of
    // four standing as the first figure there. Fails
    // under OO-4, its first series' first spell of
    // none standing as the second figure there.
    // Fails under OO-5, the exchange classing its
    // second series stand longer and drawing its
    // section. Fails under OO-6, the sections
    // standing for the closing longer series there.
    // Passes under OO-2 and OO-8, the last stands
    // and the longest stands standing at the first
    // stands at both series.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["tailclash", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-tailclash.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "tailclash, 2 series, 1 closing longer, 0 stand longer, 1 matched, 0 no winner"
    ));
}

#[test]
fn the_tailclash_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 46 enrolment. The tailclash command
    // standing named among all fifty commands in
    // the help text, the command table declared and
    // counted at fifty with spellends standing last in it after reignends, and the subcommand
    // list carrying the tailclash line with its own
    // text. The pin is characterization under the
    // variant family, the table's own statement
    // standing outside DH-90's reading, so it falls
    // under no variant of OO-1 to OO-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the tailclash report for one championship file"));
}
#[test]
fn the_endclash_command_prints_the_survey_report() {
    // The Round 47 enrolment. The endclash command
    // at the survey championship, its output standing
    // byte for byte as the survey endclash golden
    // stands, the report the library renders over the
    // same file, so the command surface and the library
    // surface stand unable to part on the new reading.
    // Fails under PP-1, the closing standing
    // at one, three, and two there. Fails
    // under PP-2, PP-5, and PP-8, the closing
    // standing at three, two, and one there.
    // Fails under PP-3, the closing standing
    // at two, four, and none there. Fails
    // under PP-4, the closing standing at
    // four, none, and two there. Fails under
    // PP-6, the sections standing for the
    // strike longer series there. Fails
    // under PP-7, the closing standing at
    // two, none, and four there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["endclash", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-endclash.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_endclash_command_prints_the_championship_example_report() {
    // The Round 47 enrolment. The endclash command
    // at the championship example, its output standing
    // byte for byte as the championship endclash
    // golden stands, the full report over a
    // championship whose two series stand strike
    // longer and matched and neither section standing.
    // Fails under PP-1, its first series'
    // first stand of one standing in the
    // first strike's place and classing it
    // matched there. Fails under PP-2, its
    // second series' last stand of none
    // standing in the closing run's place
    // and classing it strike longer there.
    // Fails under PP-4, its second series'
    // first spell of none standing as the
    // second figure there. Fails under
    // PP-5, the exchange classing its first
    // series closing longer and drawing its
    // section. Fails under PP-6, the sections
    // standing for the strike longer series
    // there. Fails under PP-8, its second
    // series' longest stand of none standing
    // as the second figure there. Passes
    // under PP-3 and PP-7, the first reigns
    // and the longest runs classing both
    // series as their first strikes do
    // there.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["endclash", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-endclash.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "endclash, 2 series, 1 strike longer, 0 closing longer, 1 matched, 0 no winner"
    ));
}

#[test]
fn the_endclash_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 47 enrolment. The endclash command
    // standing named among all fifty commands in
    // the help text, the command table declared and
    // counted at fifty with spellends standing last in it after reignends, and the subcommand
    // list carrying the endclash line with its own
    // text. The pin is characterization under the
    // variant family, the table's own statement
    // standing outside DH-92's reading, so it falls
    // under no variant of PP-1 to PP-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the endclash report for one championship file"));
}

#[test]
fn the_standclash_command_prints_the_survey_report() {
    // The Round 49 enrolment. The standclash
    // command at the survey championship, its
    // output standing byte for byte as the
    // survey standclash golden stands, the
    // report the library renders over the
    // same file, so the command surface and
    // the library surface stand unable to part
    // on the new reading. Fails under RR-1,
    // RR-2, RR-3, RR-4, RR-5, RR-6, and RR-7,
    // the closing runs, the first strikes, the
    // last reigns, the first spells, the
    // exchange, the sections standing for the
    // first longer series, and the longest
    // stands in the first figures' place
    // moving the printed report there. Passes
    // under RR-8, the longest stands classing
    // the survey series as their last stands
    // do and the printed report standing as
    // before.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["standclash", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-standclash.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
}

#[test]
fn the_standclash_command_prints_the_championship_example_report() {
    // The Round 49 enrolment. The standclash
    // command at the championship example, its
    // output standing byte for byte as the
    // championship standclash golden stands,
    // the full report over a championship whose
    // two series both stand matched and
    // neither section standing. Fails under
    // RR-1, RR-2, RR-3, and RR-4, the closing
    // runs, the first strikes, the last
    // reigns, and the first spells moving the
    // printed report there. Passes under
    // RR-5, the exchange leaving both series
    // matched. Passes under RR-6, no series
    // standing first longer for a section to
    // stand for under either form. Passes
    // under RR-7 and RR-8, the longest stands
    // standing at the first stands and the
    // last stands at both series.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["standclash", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-standclash.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("standclash, 2 series, 0 first longer, 0 last longer, 2 matched, 0 no winner"));
}

#[test]
fn the_standclash_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 49 enrolment. The standclash
    // command standing named among all forty
    // seven commands in the help text, the
    // command table declared and counted at
    // fifty with standclash standing
    // last in it after endclash, and the
    // subcommand list carrying the standclash
    // line with its own text. The pin is
    // characterization under the variant
    // family, the table's own statement
    // standing outside DH-96's reading, so it
    // falls under no variant of RR-1 to RR-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the standclash report for one championship file"));
}

#[test]
fn the_runbalance_command_prints_the_survey_report() {
    // The Round 50 enrolment. The runbalance
    // command at the survey championship, its
    // output standing byte for byte as the
    // survey runbalance golden stands, the
    // report the library renders over the
    // same file, so the command surface and
    // the library surface stand unable to part
    // on the new reading, the survey section
    // standing for its third series alone
    // among its six. Fails under SS-1, SS-2,
    // SS-3, SS-4, SS-5, SS-6, SS-7, and SS-8,
    // the closing runs, the first strikes, the
    // last reigns, the first spells, the
    // exchange, the sections standing for the
    // streak longer series, the longest
    // reigns, and the longest spells moving
    // the printed report there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["runbalance", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-runbalance.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
    assert_eq!(
        out.lines()
            .filter(|line| line.starts_with("series ")
                && line[7..].starts_with(|c: char| c.is_ascii_digit()))
            .count(),
        1
    );
}

#[test]
fn the_runbalance_command_prints_the_championship_example_report() {
    // The Round 50 enrolment. The runbalance
    // command at the championship example, its
    // output standing byte for byte as the
    // championship runbalance golden stands,
    // the full report over a championship whose
    // two series both stand streak longer and
    // neither section standing. Fails under
    // SS-1, SS-2, SS-5, and SS-6, the closing
    // runs, the first strikes, the exchange,
    // and the sections standing for the streak
    // longer series moving the printed report
    // there. Passes under SS-3 and SS-4, the
    // last reigns standing at four and three
    // and the first spells at none over both
    // series, both standing streak longer
    // there. Passes under SS-7 and SS-8, the
    // longest reigns and the longest spells
    // standing as the last reigns and the
    // first spells do at both series.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["runbalance", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-runbalance.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out.trim_end().ends_with(
        "runbalance, 2 series, 2 streak longer, 0 cluster longer, 0 matched, 0 no winner"
    ));
}

#[test]
fn the_runbalance_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 50 enrolment. The runbalance
    // command standing named among all forty
    // eight commands in the help text, the
    // command table declared and counted at
    // fifty with runbalance standing
    // last in it after standclash, and the
    // subcommand list carrying the runbalance
    // line with its own text. The pin is
    // characterization under the variant
    // family, the table's own statement
    // standing outside DH-98's reading, so it
    // falls under no variant of SS-1 to SS-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the runbalance report for one championship file"));
}

#[test]
fn the_reignends_command_prints_the_survey_report() {
    // The Round 51 enrolment. The reignends
    // command at the survey championship, its
    // output standing byte for byte as the
    // survey reignends golden stands, the
    // report the library renders over the
    // same file, so the command surface and
    // the library surface stand unable to part
    // on the new reading, the survey section
    // standing for its fourth series alone
    // among its six. Fails under TT-1, TT-2,
    // TT-3, TT-4, TT-5, TT-6, TT-7, and TT-8,
    // the closing runs, the first spells, the
    // longest reigns, the longest spells, the
    // exchange, the sections standing for the
    // first longer series, the first strikes,
    // and the last spells moving the printed
    // report there.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["reignends", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-reignends.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
    assert_eq!(
        out.lines()
            .filter(|line| line.starts_with("series ")
                && line[7..].starts_with(|c: char| c.is_ascii_digit()))
            .count(),
        1
    );
}

#[test]
fn the_reignends_command_prints_the_championship_example_report() {
    // The Round 51 enrolment. The reignends
    // command at the championship example, its
    // output standing byte for byte as the
    // championship reignends golden stands,
    // the full report over a championship whose
    // two series both stand matched and
    // neither section standing. Fails under
    // TT-1, TT-2, TT-4, TT-7, and TT-8, the
    // closing runs, the first spells, the
    // longest spells, the first strikes, and
    // the last spells moving the printed
    // report there. Passes under TT-3, the
    // longest reigns standing at the first
    // reigns over both series and both
    // standing matched there. Passes under
    // TT-5, matched standing unchanged under
    // the exchange. Passes under TT-6, no
    // series standing first longer for a
    // section to stand for.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["reignends", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-reignends.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("reignends, 2 series, 0 first longer, 0 last longer, 2 matched, 0 no winner"));
}

#[test]
fn the_reignends_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 51 enrolment. The reignends
    // command standing named among all forty
    // nine commands in the help text, the
    // command table declared and counted at
    // fifty with reignends standing
    // last in it after runbalance, and the
    // subcommand list carrying the reignends
    // line with its own text. The pin is
    // characterization under the variant
    // family, the table's own statement
    // standing outside DH-100's reading, so it
    // falls under no variant of TT-1 to TT-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the reignends report for one championship file"));
}

#[test]
fn the_spellends_command_prints_the_survey_report() {
    // The Round 52 enrolment. The spellends
    // command at the survey championship, its
    // output standing byte for byte as the
    // survey spellends golden stands, the
    // report the library renders over the
    // same file, so the command surface and
    // the library surface stand unable to
    // part on the new reading, no section
    // standing over the survey six, each
    // standing matched. Fails under UU-1,
    // UU-2, UU-4, UU-7, and UU-8, the closing
    // runs, the first reigns, the longest
    // reigns, the first strikes, and the last
    // reigns moving the printed report there.
    // Passes under UU-3, the longest spells
    // standing at the first spells over the
    // survey six. Passes under UU-5, matched
    // standing unchanged under the exchange.
    // Passes under UU-6, no series standing
    // first longer for a section to stand
    // for.
    let source = examples().join("survey-championship.json");
    let (out, _, code) = run_cli(&["spellends", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden = std::fs::read_to_string(examples().join("survey-championship-spellends.txt"))
        .expect("a golden");
    assert_eq!(out, golden);
    assert_eq!(
        out.lines()
            .filter(|line| line.starts_with("series ")
                && line[7..].starts_with(|c: char| c.is_ascii_digit()))
            .count(),
        0
    );
}

#[test]
fn the_spellends_command_prints_the_championship_example_report() {
    // The Round 52 enrolment. The spellends
    // command at the championship example, its
    // output standing byte for byte as the
    // championship spellends golden stands,
    // the full report over a championship
    // whose two series both stand matched and
    // neither section standing. Fails under
    // UU-1, UU-2, UU-4, UU-7, and UU-8, the
    // closing runs, the first reigns, the
    // longest reigns, the first strikes, and
    // the last reigns moving the printed
    // report there. Passes under UU-3, the
    // longest spells standing at none over
    // both series as their first spells do.
    // Passes under UU-5, matched standing
    // unchanged under the exchange. Passes
    // under UU-6, no series standing first
    // longer for a section to stand for.
    let source = examples().join("championship.json");
    let (out, _, code) = run_cli(&["spellends", source.to_str().expect("utf8")]);
    assert_eq!(code, 0);
    let golden =
        std::fs::read_to_string(examples().join("championship-spellends.txt")).expect("a golden");
    assert_eq!(out, golden);
    assert!(out
        .trim_end()
        .ends_with("spellends, 2 series, 0 first longer, 0 last longer, 2 matched, 0 no winner"));
}

#[test]
fn the_spellends_command_stands_named_among_the_fifty_in_the_help_text() {
    // The Round 52 enrolment. The spellends
    // command standing named among all fifty
    // commands in the help text, the command
    // table declared and counted at fifty
    // with spellends standing last in it
    // after reignends, and the subcommand
    // list carrying the spellends line with
    // its own text. The pin is
    // characterization under the variant
    // family, the table's own statement
    // standing outside DH-102's reading, so
    // it falls under no variant of UU-1 to
    // UU-8.
    let (out, _, code) = run_cli(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.contains(
        "{race,adopt,discard,standings,closecall,series,championship,flip,totals,pairing,comeback,distance,run,rally,deadlock,streak,cluster,closing,opening,turns,lead,crossings,tenure,depths,spells,reigns,place,peak,recovery,laststand,firststand,firststrike,firstreign,lastreign,leadchanges,outset,tail,crosshead,crosstail,firstspell,lastspell,firstclash,lastclash,crossclash,tailclash,endclash,standclash,runbalance,reignends,spellends}"
    ));
    assert!(out.contains("print the spellends report for one championship file"));
}
