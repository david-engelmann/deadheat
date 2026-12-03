# Examples

Every file in this directory is a synthetic record written for this repository. Each JSON fixture sits beside the exact text output `deadheat` prints for it, so all forty-one analytical readings can be verified offline byte for byte.

## Verify the 126 standing golden outputs

Build the release binary from the root of a clone and run `examples/verify.sh` to rerun the recorded race, close-call, series, flip, and championship readings against their committed `.txt` files.

```sh
cargo build --release --bin deadheat
bash examples/verify.sh
```

The script exits with status `0` when every checked golden matches byte for byte, status `1` when any output differs, and status `2` when an explicit `DEADHEAT=/path/to/deadheat` override is not executable or building `deadheat` fails.

## Output naming rules

| Golden file pattern | Command that prints it |
| --- | --- |
| `NAME.txt` beside a race JSON | `deadheat race examples/NAME.json` |
| `NAME-closecall.txt` | `deadheat closecall examples/NAME.json` |
| `NAME.txt` beside a series JSON | `deadheat series examples/NAME.json` |
| `handicap-series-flip.txt` | `deadheat flip examples/handicap-series.json` |
| `NAME.txt` beside a championship JSON | `deadheat championship examples/NAME.json` |
| `NAME-READING.txt` beside a championship JSON | `deadheat READING examples/NAME.json` (where filename suffix `comebacks` maps to command `deadheat comeback` and `pairings` maps to `deadheat pairing`) |

## Races, series, and championships

| Record | What it demonstrates |
| --- | --- |
| `shadow-wins.json` | A green attempt defeating a red attempt regardless of elapsed time |
| `neither-green.json` | Two non-green finishes producing `verdict, no winner` |
| `handicapped.json` | Per-attempt `adjustment` seconds applied before comparing finishes |
| `close-call-decided.json` | Two green finishes inside the five-percent band decided by a `>= 0.8` judge seat |
| `close-call-abstained.json` | A close call whose judge confidence falls below `0.8`, leaving `no winner` |
| `close-call-unadjudicated.json` | A close call inside the five-percent band with no adjudication entry |
| `outside-band-adjudicated.json` | An adjudication entry ignored because the finish gap exceeds five percent |
| `series-decided.json` and `series-unfinished.json` | Decided and unfinished `first to N` race series |
| `handicap-series.json` | A handicapped series paired with its `flip` report |
| `championship.json`, `league-championship.json`, `survey-championship.json` | Multi-series championships exercised across all thirty-six championship readings (`championship`, `totals`, `pairing`, plus the thirty-three momentum, reign, spell, and clash readings through `crossclash`) |
| `constructed-*.json` | Focused synthetic championships isolating individual trajectory and clash classes |

## Running a live local duel (`duel-spec.json`)

`duel-spec.json` is an input specification for `deadheat run`. Running it creates `duel-workspace/attempt-1` and `duel-workspace/attempt-2` and writes `duel-record.json` in the current working directory. Run it inside a temporary directory so your checkout stays clean, and see [FORMATS.md](../FORMATS.md) for the full specification.
