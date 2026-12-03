<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/deadheat-lockup-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/deadheat-lockup-light.svg">
    <img alt="deadheat" src="media/deadheat-lockup-light.svg" width="380">
  </picture>
</p>

# Deadheat Documentation

Head-to-head coding agent duel runner, close-call adjudicator, and forty-four-command series analytics.

<p align="center">
  <img alt="deadheat terminal demo" src="media/money-shot.gif" width="840">
</p>

## Documentation Map

| Document | What it covers |
| --- | --- |
| [THESIS.md](thesis.md) | Architectural thesis for deterministic multi-agent orchestration and the Spectacle Line |
| [GUIDE.md](guide.md) | Installation, 60-second walkthrough, categorized command matrix, and multi-agent pipeline recipes |
| [COOKBOOK.md](cookbook.md) | Five-stage closed-loop Spectacle pipeline (`myriad` -> `grandjury` -> `deadheat` -> `stickler` -> `paceghost`), reusable GitHub Action, and `man` page |
| [ARCHITECTURE.md](architecture.md) | Four-stage processing pipeline, module map, exact arithmetic guarantees, and input fencing |
| [COMPARISON.md](comparison.md) | Spectacle Line 5-tool boundary matrix and comparison against cloud eval SaaS and scripts |
| [PERFORMANCE.md](performance.md) | Measured release binary size, sub-100ms benchmark latencies, and parser memory bounds |
| [FAQ.md](faq.md) | Scope boundaries, exit codes (`0`, `1`, `2`, `120`), determinism, and troubleshooting |
| [DEMO.md](demo.md) | How the terminal demo is recorded from real `deadheat` runs and rendered as a GIF |
| [FORMATS.md](formats.md) | Normative version 1 JSON and text input schemas, field rules, and minimal examples |
| [examples/README.md](https://github.com/david-engelmann/deadheat/blob/main/examples/README.md) | Tour of the synthetic example fixtures, golden outputs, and `examples/verify.sh` |
| [rust/examples/quickstart.rs](https://github.com/david-engelmann/deadheat/blob/main/rust/examples/quickstart.rs) | Runnable in-memory Rust library quickstart (`cargo run --example quickstart`) |
| [schemas/](https://github.com/david-engelmann/deadheat/tree/main/schemas) | Draft 2020-12 JSON Schema definitions (`*.schema.json`) for IDE autocomplete and CI validation |
| [completions/](https://github.com/david-engelmann/deadheat/tree/main/completions) | Ready-to-source `bash`, `zsh`, `fish`, and `PowerShell` tab-completion scripts |
| [man/deadheat.1](https://github.com/david-engelmann/deadheat/blob/main/man/deadheat.1) | Offline `man(1)` manual page covering synopsis, commands, exit codes, and examples |
| [action.yml](https://github.com/david-engelmann/deadheat/blob/main/action.yml) | Root composite GitHub Action for installing and running checks in CI workflows |
| [CONTRACT.md](https://github.com/david-engelmann/deadheat/blob/main/CONTRACT.md) | Normative behavioural specification and numbered round obligations |
| [CHANGELOG.md](https://github.com/david-engelmann/deadheat/blob/main/CHANGELOG.md) | Release history and packaging milestones |

## Design Guarantees

- **Zero network sockets in `deadheat` itself.** `deadheat`'s own code makes zero network calls and phones home nowhere. Its forty-one analytical reading commands are pure read-only functions and `adopt`, `discard`, and `race --standings` touch only the named local files, while external lane commands started by `deadheat run` execute unrestricted in the local shell environment and may use the network.
- **Exact rational timing and margins.** Finish adjustments, the five-percent close-call band, and aggregate championship margins run through `BigInt` and `BigRational` arithmetic with zero float drift.
- **Whole-input defect reporting.** Malformed specifications and records return structured defect lists naming every reachable schema violation before running or printing a report.
- **Single-line output fencing.** Task titles, model identifiers, environment labels, and adjudicator fields reject unpaired UTF-16 surrogates and line breaks (`\n` and `\r`) at both loader and library boundaries, though untrusted text displayed in a terminal should still pass through a pager or sanitizer.

## The Spectacle Line

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/spectacle-showcase-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/spectacle-showcase-light.svg">
    <img alt="The Spectacle Line five-repository portfolio overview" src="media/spectacle-showcase-light.svg" width="880">
  </picture>
</p>
