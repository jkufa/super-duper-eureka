# Projection engine

`retirement-core` is a pure library. Under `src/`, `date.rs` defines calendar dates, `scenario/` parses and validates files, `schedule/` dates deposits, `compound/` handles interest on one month's segment and `project/` builds account and scenario projections, effective and weighted rates and the step trace.

## Boundaries

- Keep file, clock, network, environment, process and async access out of core, including dependencies. Callers pass today. Use civil dates from `jiff-core`. Never depend on `jiff` here.
- `just deny` checks the workspace policy, then checks `crates/core/deny.toml` against the engine's dependency graph alone. Keep the bans on `jiff` and OS-backed proptest features there. GPUI tests may enable proptest's `std` feature elsewhere.
- When adding a dependency, ban its clock and I/O calls by path in `crates/core/clippy.toml` in the same commit.
- Follow `scenario/` from raw deserialisation to validated private fields and accessors. Engine functions have no bad-input path. Return an error enum with one variant per failure carrying the offending account or rule ID without cloning it.
- Sum floats in a fixed, documented order. The CLI golden set compares every digit. Read [the golden protocol](../cli/AGENTS.md) before changing expected results.

## Tests

Use `just test -p retirement-core`. Put unit tests in `tests.rs` beside the module. Build JSON through `fixture.rs` and change one field per case. Keep property tests in `properties.rs` and the pool property in the effective rate tests. Use the valid scenario generators in `arbitrary.rs` and run each property through `crate::arbitrary::check` for a fixed seed and case count.

## Lessons From Review

### Purity

- Check equivalent clock reads, trait defaults, OS-backed builders and hostname resolution alongside named constructors.
- Inspect the locked dependency version. Cover sibling functions that perform I/O, and parsers or trait methods that reach them without naming a banned type. Demonstrate that each call fails `just check`.

### Dates and deposits

- Specify how each timing variant resolves missing and out-of-month days before porting calendar logic.
- When translating legacy bounds, check which dates could actually deposit. Preserve the growth anchor independently and normalise impossible recurring dates before validation.
- Keep a deposit's resolved date separate from its compounding bucket. In partial ranges filter by resolved date before totalling retained deposits by bucket.
- Exercise a nonempty projection in the last supported month through the public entry point.

### Arithmetic and parity

- Specify grouping, summation order and the metadata needed to reproduce both across refactors. Parenthesise the basis division and percentage conversion separately in salary-share formulas.
- Pin every specified float reduction, formula and midpoint with inputs that distinguish a plausible regrouping, reordering, algebraic rewrite or missing finiteness check. Test temporal and arithmetic boundaries, including overflow before a reciprocal.
- Include collection lengths or explicit record boundaries when hashing structured output for parity. If several accounts can overflow, specify which error subjects parity compares or use single-fault inputs.
