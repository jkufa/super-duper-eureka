# Repository guidelines

This is a macOS retirement calculator in Rust and GPUI. Start with [the redesign plan](implementation/rust-redesign/README.md), then read the relevant spec. This replaces the gpuix port. There is no web target.

Before editing or reviewing a crate, read its local AGENTS.md if present, even when starting from the repo root. For cross-crate changes, read each affected guide.

- [Engine](crates/core/AGENTS.md) covers validation, pure projections, arithmetic and property tests.
- [CLI](crates/cli/AGENTS.md) covers the command contract, examples and golden files. Read it before running `just golden`.
- [Desktop](crates/app/AGENTS.md) covers GPUI state, rendering and UI tests.
- [Sync](crates/sync/AGENTS.md) covers brokerage access, private data and offline tests.

## Workflow

- See the [justfile](justfile) for setup. Use `just --list` and run focused tests while iterating, e.g. `just test -p retirement-core`. Use `just fix` for automatic formatting and Clippy fixes.
- Run `just check` before review. It stops on the first failed step in formatting, Clippy, nextest, cargo-deny and cargo-shear. PRs targeting `rust-redesign` run the same command on macOS. Resolve dependency changes explicitly and include the updated lockfile.
- Use the btca CLI for questions about external codebases. Record substantial problems and solutions briefly in `.codex/notes/`. Older specs and rollout records live in `implementation/` and `qa/`.
- Keep commits focused on one concern with concise imperative messages, e.g. `test(cli): cover repeated options`.
- In PRs explain what changed and why, include test results and relevant UI screenshots or video, and link or update docs when behaviour or rollout changes. For each new dependency explain its purpose and why the standard library and existing dependencies fall short.
- End the completion report with one to three next steps.

## Code and tests

- In every language, redesign code that needs a comment justifying it. Do the same for lint suppressions such as `#[expect]`. Document field units and invariants when present. Omit other field comments.
- Before writing a new module, read the exemplars in `crates/core/src/date.rs` and `crates/core/src/scenario/` (raw, mod, account, rule, error and tests). Match their ownership, validation and test patterns.
- Convert raw input once to validated types with private fields and accessors. Only validated input reaches the engine. Use distinct types for IDs and dates, and enums for closed sets such as account kind, frequency, compounding, band and bucket. Never match on strings.
- Forbid `unsafe` in all crates. Reserve catch-all errors such as `anyhow` for binaries. Introduce a trait or generic parameter only when two real callers need it.
- Restructure ownership instead of cloning to satisfy the borrow checker. Accept slices and `&str` in place of `&Vec<T>` and `&String`. Return owned values or iterators.
- Every bug fix needs a regression test that fails without it.

## Rust redesign

### Branches

Target `rust-redesign`, the integration branch cut from `gpuix-port`. Stacked PRs may target the PR below them if the bottom targets `rust-redesign`. The live site runs from `main`. Merge needed fixes from `main` into `rust-redesign`. Merge back once, only when the Rust app replaces the live site.

### Models

Fable 5.2 orchestrates and Opus 5.5 implements. The orchestrator states the [plan's review effort](implementation/rust-redesign/README.md#orchestration) at handoff. Use GPT 6.2 Sol for low or medium effort and GPT 6.2 Astra for high. Only if GPT is out of usage, use Grok 4.7 through Cursor at the same effort until GPT resets. Ask before any other reviewer change.

### Lessons From Review

Only PR review agents may read or write `implementation/rust-redesign/code-review-log.md`. Orchestration and implementation agents must never open it.

Review agents check all applicable rules on every Rust PR. Search the log before recording each smell or habit, one finding per entry. For a repeat, promote the guideline under “Lessons From Review” in the relevant crate guide or here for a shared rule. Mark both the earlier and new entries as promoted.

- Test comparisons at equality as well as on the failing side.
- Exercise every parsed enum variant and both present and absent optional values. Check the parsed value against the original input and its round trip.
- Check the concrete types at each call site before introducing or retaining a generic parameter. Specialize helpers used with a single type at a single site.
