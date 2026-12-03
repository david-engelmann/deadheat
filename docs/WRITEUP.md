# Deadheat write-up

This page tells the story of deadheat in the order a listener asks the questions. What is the problem, why does it matter now, how does the tool work, and what did it do when run. Every output below was captured from a real run on the commit this page ships with. Every command can be reproduced from a clone after `cargo build`.

## The problem

A team gives one task to two coding agents, or to one agent on two models, and keeps the better result. The choice is usually made by reading both patches and going with a feeling. Nothing is recorded about why one result won. A week later nobody can say whether the choice was fair, whether a close finish was a real difference, or what each attempt cost in tokens.

Deadheat takes the two attempts as recorded facts and applies one written rule to them. The rule gives the same answer every time for the same files.

## Why it matters now

Running two attempts at the same task is cheap to set up and easy to repeat. Deciding between them is the part that stays informal. A recorded decision can be shown to someone else, replayed, and counted across many tasks. Deadheat supplies that decision step and nothing more. It does not run an evaluation service, it does not call a model, and it does not hold credentials.

## How it works

A race record names a task and holds exactly two attempts. Each attempt carries a model, an environment label, a result of green, red, or unfinished, an elapsed time in seconds when finished (omitted on unfinished attempts), a token count or null when unreported, and a patch.

The rule for one race has four steps.

1. An attempt that went green beats one that did not.
2. Between two green attempts, the earlier adjusted finish wins. An optional per attempt adjustment in seconds is applied before the finishes are compared.
3. If two green attempts differ by a nonzero gap of at most five percent of the slower adjusted finish, or if both attempts hold the same non-green result (both red or both unfinished), the race is a close call. A close call has no winner unless a recorded adjudication entry or recorded panel decides it at a confidence of four fifths or higher.
4. An exact tie of adjusted finishes is not a close call. It goes to the attempt that stands first in the record.

Series and championship records stack many races on top of this rule. A series stops counting once one model reaches its wins target, so races recorded after the deciding race never change a tally. All arithmetic on times and margins is exact, so a gap that lands on the five percent line is decided by the numbers and not by floating point rounding.

The command line reads these files and prints reports. `deadheat run` can also build a race record by running one shell command per attempt, each in its own directory, and `adopt` and `discard` write or remove the losing patch.

## Results from real runs

### One decided race

```sh
./target/debug/deadheat race examples/shadow-wins.json
```

```text
race land the settings migration
prime-1 in home worktree, red in 812.4 seconds, 152300 tokens
shadow-1 in shadow worktree, green in 640.75 seconds, 121900 tokens
verdict, shadow-1 wins
funeral for land the settings migration
winner shadow-1 in shadow worktree went green in 640.75 seconds
loser prime-1 in home worktree went red in 812.4 seconds
margin 171.65 seconds between the two finishes
```

### The edges of the close call band

Three records in `docs/walkthrough/` sit on the edges of the rule. Each record was written for this page and each output below is the file beside it. The first is an exact tie at 200 seconds. The second has a gap of 10 seconds on a slower finish of 200, which is exactly five percent. The third has a gap of 11 seconds on the same slower finish, which is just past five percent.

```sh
./target/debug/deadheat closecall docs/walkthrough/exact-tie.json
./target/debug/deadheat closecall docs/walkthrough/edge-of-band.json
./target/debug/deadheat closecall docs/walkthrough/past-the-band.json
```

```text
closecall rename the config key
outside the band, the finish times are tied and the tie goes to the first attempt in the record
verdict, prime-1 wins
closecall shorten the cache expiry
in the band, both attempts went green and the gap of 10 seconds is within five percent of the slower finish of 200 seconds
no adjudication on record, the race stands as no result
verdict, no winner
closecall drop the unused import
outside the band, the gap of 11 seconds is wider than five percent of the slower finish of 200 seconds
verdict, shadow-1 wins
```

A gap of exactly five percent is inside the band and has no winner. One more second and the faster attempt wins outright.

### A close call decided by a recorded entry

```sh
./target/debug/deadheat closecall examples/close-call-decided.json
```

```text
closecall tighten the retry budget
in the band, both attempts went green and the gap of 12 seconds is within five percent of the slower finish of 300 seconds
adjudication by judge-2 chose prime-1 at confidence 0.87, the race is decided for prime-1
verdict, prime-1 wins
```

### A series that stops at its target

```sh
./target/debug/deadheat series examples/series-decided.json
```

```text
series the nightly import saga
prime-1 against shadow-1, first to 3 wins
race 1, import race one, prime-1 wins
tally, prime-1 1 wins, shadow-1 0 wins, 0 no results
race 2, import race two, shadow-1 wins
tally, prime-1 1 wins, shadow-1 1 wins, 0 no results
race 3, import race three, no result
tally, prime-1 1 wins, shadow-1 1 wins, 1 no results
race 4, import race four, prime-1 wins
tally, prime-1 2 wins, shadow-1 1 wins, 1 no results
race 5, import race five, prime-1 wins
tally, prime-1 3 wins, shadow-1 1 wins, 1 no results
race 6, import race six, beyond the decision
series winner, prime-1
```

Race 6 is in the record and is reported, and it changes no tally.

### Totals over a championship

```sh
./target/debug/deadheat totals examples/championship.json
```

```text
totals
prime-1, 14 races, 6 wins, 1 losses, 7 no results, 1017000 tokens
shadow-1, 14 races, 1 wins, 6 losses, 7 no results, 1073200 tokens
totals, 2 series, 14 races, 2 models
```

### Running two attempts

From an empty directory, with the absolute path to your clone in place of `CLONE`.

```sh
CLONE/target/debug/deadheat run CLONE/examples/duel-spec.json
CLONE/target/debug/deadheat race duel-record.json
```

```text
race the example duel
duel-1 in local shell, green in 0.002268 seconds, tokens unreported
duel-2 in local shell, red in 0.002432 seconds, tokens unreported
verdict, duel-1 wins
funeral for the example duel
winner duel-1 in local shell went green in 0.002268 seconds
loser duel-2 in local shell went red in 0.002432 seconds
margin 0.000164 seconds between the two finishes
```

The two commands in the spec are `printf` lines, one of which exits 1, so the verdict is fixed. The elapsed times are measured and differ on every run, so a second run prints other times. The times above are from that one run on that machine.

### Taking the losing patch

```sh
./target/debug/deadheat adopt examples/shadow-wins.json patches
./target/debug/deadheat discard examples/shadow-wins.json patches
./target/debug/deadheat adopt examples/neither-green.json patches
```

```text
adopted the loser patch to patches/land-the-settings-migration-prime-1.patch
discarded the loser patch at patches/land-the-settings-migration-prime-1.patch
no loser patch, the race had no winner
```

The first two commands exit 0 and the third exits 1, because a race with no winner has no loser patch to take.

### Checks that were run

On a clean clone of the commit this page ships with, `cargo test --workspace --no-fail-fast` passed 1455 tests with none failing. The check script in [examples/README.md](../examples/README.md) is `examples/verify.sh`, which reruns the committed golden outputs, and the loop in [docs/walkthrough/README.md](walkthrough/README.md) reran 6 walkthrough outputs and found 0 that differ.

### One timing

On one machine (macOS 14.6, arm64) with the debug binary, three runs of `./target/debug/deadheat totals examples/championship.json` took 4.19 ms, 3.95 ms, and 3.84 ms of wall clock time measured around the process from a script. Those are three runs on that one machine and they are not a benchmark. They say that reading the championship example is not a noticeable wait, and nothing more.

```sh
time ./target/debug/deadheat totals examples/championship.json
```

## What it does not do

- It does not race three or more attempts.
- It does not rerun an attempt or score a suite again.
- It does not ask a model to adjudicate a close call. A close call is decided only by an entry already in the record.
- It does not sandbox the commands that `run` starts. They run in the local shell and can reach the network.
- It does not check the patches folder for symlinks.

## Where to go next

- [GUIDE.md](GUIDE.md) is the command guide.
- [FAQ.md](FAQ.md) covers scope, exit codes, and determinism.
- [../FORMATS.md](../FORMATS.md) defines every input file.
- [../CONTRACT.md](../CONTRACT.md) is the specification the rules above are held to.
