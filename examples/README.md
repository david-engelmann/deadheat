# Examples

Every file here is a synthetic record written for this repo. Each JSON record sits beside the output deadheat prints for it, and the test suite checks those outputs. Run any command below from the root of a clone after `cargo build`, with `./target/debug/deadheat` in place of `deadheat` if it is not installed.

## How the output files are named

| File | Command that prints it |
|---|---|
| `NAME.txt` beside a race record | `deadheat race examples/NAME.json` |
| `NAME-closecall.txt` | `deadheat closecall examples/NAME.json` |
| `NAME.txt` beside a series record | `deadheat series examples/NAME.json` |
| `NAME.txt` beside a championship record | `deadheat championship examples/NAME.json` |
| `NAME-READING.txt` beside a championship record | `deadheat READING examples/NAME.json`, where the file says `comebacks` for `comeback` and `pairings` for `pairing` |
| `handicap-series-flip.txt` | `deadheat flip examples/handicap-series.json` |

## Races

| Record | What it shows |
|---|---|
| `shadow-wins.json` | The green attempt beats the red one |
| `neither-green.json` | Neither suite went green, so there is no winner |
| `handicapped.json` | A per attempt adjustment in seconds applied before the finishes are compared |
| `close-call-decided.json` | A close call decided by a recorded adjudication entry |
| `close-call-abstained.json` | A close call whose recorded entry falls below the four fifths threshold, so there is no winner |
| `close-call-unadjudicated.json` | A close call with no adjudication entry |
| `outside-band-adjudicated.json` | An adjudication entry that is not needed because the gap is outside the band |

## Series and championships

| Record | What it shows |
|---|---|
| `series-decided.json` | A series that reaches its wins target |
| `series-unfinished.json` | A series that stops before either model reaches the target |
| `handicap-series.json` | A series with adjustments, with its flip report |
| `panel-series.json` and `pilot-series.json` | The recorded close call panel and pilot series |
| `panel/` and `pilot/` | The per race records of the panel and the pilot, with the pilot's recorded adjudicator call envelopes and run record |
| `championship.json` | The two series above in one championship, used by the Quickstart |
| `league-championship.json` and `survey-championship.json` | Championships over the `league-series-*` and `survey-series-*` files |
| `constructed-*.json` | Small constructed championships, each built to exercise one reading |

## Running attempts

`duel-spec.json` is a race specification for `deadheat run`. Its two attempts are shell commands that each write a patch file in their own directory, and the second one exits 1. Running it empties `duel-workspace/attempt-1` and `duel-workspace/attempt-2` before the attempts start and writes `duel-record.json`, replacing any file of that name, all in the current directory. It is the one example not to run from the clone root. Run it from an empty directory and pass the path to `duel-spec.json` in your clone, with the absolute path to `target/debug/deadheat` in your clone if deadheat is not installed.

## Check the outputs

From the root of a clone after `cargo build`, this loop reruns the race, closecall, series, flip, and championship commands for the records in the tables above and compares each output with the file beside it. It needs bash.

```sh
export PATH="$PWD/target/debug:$PATH"
checked=0; differ=0
check() {
  checked=$((checked + 1))
  $1 2>&1 | diff -q - "examples/$2" > /dev/null || { echo "differs: $2"; differ=$((differ + 1)); }
}
check "deadheat race examples/shadow-wins.json" shadow-wins.txt
check "deadheat race examples/neither-green.json" neither-green.txt
check "deadheat race examples/handicapped.json" handicapped.txt
check "deadheat race examples/close-call-decided.json" close-call-decided.txt
check "deadheat closecall examples/close-call-decided.json" close-call-decided-closecall.txt
check "deadheat race examples/close-call-abstained.json" close-call-abstained.txt
check "deadheat closecall examples/close-call-abstained.json" close-call-abstained-closecall.txt
check "deadheat race examples/close-call-unadjudicated.json" close-call-unadjudicated.txt
check "deadheat closecall examples/close-call-unadjudicated.json" close-call-unadjudicated-closecall.txt
check "deadheat race examples/outside-band-adjudicated.json" outside-band-adjudicated.txt
check "deadheat closecall examples/outside-band-adjudicated.json" outside-band-adjudicated-closecall.txt
check "deadheat series examples/series-decided.json" series-decided.txt
check "deadheat series examples/series-unfinished.json" series-unfinished.txt
check "deadheat series examples/handicap-series.json" handicap-series.txt
check "deadheat flip examples/handicap-series.json" handicap-series-flip.txt
check "deadheat championship examples/championship.json" championship.txt
echo "checked $checked outputs, $differ differ"
```

```text
checked 16 outputs, 0 differ
```
