# Paired Execution Duels, Noise Bands, and Defeated-Patch Salvage

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/spectacle-arc-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/spectacle-arc-light.svg">
    <img alt="Spectacle Line ecosystem map" src="media/spectacle-arc-light.svg" width="840">
  </picture>
</p>

## Why Leaderboard `pass@1` Averages Mislead Engineering Teams

When an organisation evaluates whether to switch coding models, upgrade an agent system prompt, or change tool harnesses, aggregate `pass@1` percentages over static benchmark suites hide the three things practitioners actually care about.

1. **Paired task dominance** gets lost in averages. Two models can both score `72%` overall while failing on disjoint subsets of migrations, concurrency fixes, and refactors.
2. **Wall-clock jitter masquerades as speed wins.** Declaring Attempt B "faster" because it finished in `294` seconds against Attempt A's `300` seconds confuses `2%` OS and API jitter with genuine algorithmic efficiency.
3. **Defeated attempts get thrown away.** Even when Attempt A loses on speed or misses one edge assertion, its generated diff frequently contains a clean test fixture or helper worth keeping.

Deadheat models coding evaluation as a **paired two-lane duel** (`deadheat run` and `deadheat race`) backed by exact rational finish rules, a formal `5%` close-call noise band, loser-patch salvage, and forty-one analytical series and championship readings.

| Epistemic question | Wrong collapse | Spectacle instrument | Core invariant |
| --- | --- | --- | --- |
| What does the search space look like before candidate answers exist? | Forcing early majority votes or head-to-head races that prune novel branches | [myriad](https://github.com/david-engelmann/myriad) | `open`, `taken` (`+ finding`), and `abandoned` (`+ reason`) trees with `dibs` worker claims that never declare a winner |
| Does this diff violate unambiguous hygiene or sit on a contextual boundary? | Paying frontier models to catch `except:` or letting rigid regexes reject intentional idioms | [stickler](https://github.com/david-engelmann/stickler) | Six zero-token deterministic smell rules paired with confidence-gated model escalation on three borderline patterns |
| What does a diverse panel conclude on a finite choice without forced guessing? | Simple majority voting over uncalibrated guesses that turns coin-flips into fake certainty | [grandjury](https://github.com/david-engelmann/grandjury) | Sub-`0.5` confidence responses convert to explicit abstentions, spoiled ballots stay isolated, and shares stay exact `Ratio<BigInt>` |
| Which of two concrete implementations actually wins on the task? | Single-sample `pass@1` leaderboards that confound harness jitter with model strength | [deadheat](https://github.com/david-engelmann/deadheat) | Paired workspace duels where `green` beats non-`green`, `<= 5%` gaps require `>= 0.8` adjudication, and loser patches survive via `adopt` |
| Will an active run finish inside its rate-limit or latency window? | IEEE-754 floating-point dashboards that drift across hosts and miss mid-run burn cliffs | [paceghost](https://github.com/david-engelmann/paceghost) | Arbitrary-precision `BigRational` checkpoint projections (`usage * window / elapsed`), standing ghosts, and multi-day meet order statistics |

## The Exact Winner Hierarchy and the `5%` Close-Call Band

Under `DH-1` through `DH-7`, Deadheat scores every two-attempt race through a deterministic, float-free decision tree using exact `Ratio<BigInt>` arithmetic.

- **Verification dominates the clock.** A `green` test suite beats a `red` or `unfinished` attempt regardless of how fast the broken attempt exited (`examples/shadow-wins.json`).
- **Clear gaps go to the faster handicap-adjusted finish.** When both attempts go `green`, optional per-attempt `adjustment` seconds (`handicapped.json`) normalize known hardware or harness overhead before comparing finishes, and `deadheat flip` audits every race where the handicap inverted the scratch winner.
- **Exact zero-gap ties stay deterministic.** If two `green` attempts finish at the exact same rational timestamp (`gap == 0`), Attempt 1 wins by explicit contract rule rather than triggering spurious close-call escalation.
- **Nonzero gaps within `5%` of the slower finish enter the close-call band.** When `0 < slower - faster <= slower / 20`, wall-clock timing alone is statistically indistinguishable from noise. Deadheat refuses to crown a clock winner and instead checks recorded adjudication seats (`>= 4/5`, `0.80` confidence) or two-judge panel arbitration (`races.rs` and `panels.rs`, following a single `>= 0.80` judge when the other abstains below `0.80` or stands alone). When all panel entries abstain or two deciding judges split, the race honestly stands as `no winner`.

## Salvaging Value From the Funeral (`adopt` and `discard`)

Every decided race prints a structured `funeral` naming the winner, the loser, and the exact margin. Because defeated coding attempts still represent paid compute and real engineering work, `deadheat adopt <race.json> <patches-dir>` extracts the losing attempt's unified diff into a deterministically slugged `.patch` file (`<task>-<loser-model>.patch`), and `deadheat discard` removes it cleanly once inspected.

## Trajectory Physics Across `First-to-N` Series (`44` Commands)

Single duels can still turn on one lucky tool call, so Deadheat composes races into `first to N` **series** and multi-series **championships**. Beyond win tables (`championship`), token efficiency (`totals`), and pairwise records (`pairing`), thirty-three trajectory readings (`comeback`, `distance`, `rally`, `deadlock`, `streak`, `cluster`, `opening`, `closing`, `turns`, `lead`, `crossings`, `tenure`, `depths`, `spells`, `reigns`, `place`, `peak`, `recovery`, `firststrike`, `firststand`, `laststand`, `firstreign`, `lastreign`, `leadchanges`, `outset`, `tail`, `crosshead`, `crosstail`, `firstspell`, `lastspell`, `firstclash`, `lastclash`, and `crossclash`) classify *how* a model wins, separating wire-to-wire front-runners from resilient comeback engines.
