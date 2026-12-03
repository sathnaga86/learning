# Learnloop

A "learn anything, a little every day" app, written in Rust while learning Rust.

A learner says what they want to learn, their level, how many minutes a day
they have and when to be reminded. Learnloop has an AI model write a
curriculum, delivers one lesson a day, adapts to quiz results and tracks
streaks.

This repo starts almost empty on purpose: each evening's lesson adds one
real piece to it.

## Run it

```sh
cargo run -p learnloop-cli     # prints the welcome banner
cargo test                     # runs the tests
```

You need Rust installed (https://rustup.rs). Until Day 13 the lessons run in
the Rust Playground (https://play.rust-lang.org), so you won't need this repo
before then.

## Layout

```
learnloop/
├── crates/
│   ├── learnloop-core/    shared types and logic (no I/O)
│   ├── learnloop-cli/     the `learnloop` command-line tool
│   ├── learnloop-server/  axum REST API + Postgres      (added Day 59)
│   └── learnloop-app/     Android app, Rust UI           (added Day 71)
└── Cargo.toml             workspace
```

## Roadmap

| Days  | Phase                | What Learnloop gains                                                   |
|-------|----------------------|------------------------------------------------------------------------|
| 1–14  | Foundations          | Welcome banner, schedule printer, core types, `learnloop today`         |
| 15–35 | Core abstractions    | Saved progress, custom errors, traits, iterators, tests; CLI v0.1       |
| 36–51 | Design patterns      | Newtypes, builder, typestate onboarding, strategy, command + undo, DI, repository |
| 52–70 | Concurrency + server | Scheduler actor, async Claude API calls, axum + Postgres, auth, push    |
| 71–80 | Android + launch     | Onboarding, today, quiz and streak screens; deploy; Play Store testing  |

## One rule

The AI API key lives only on the server, read from an environment variable.
It never goes into the app or into git.
