# Command-line interface

`retirement-cli` builds `retirement-calc` from `src/main.rs`. Read files and the clock at this boundary and pass validated input and today to core.

```sh
cargo run -p retirement-cli -- --scenario crates/cli/examples/basic.json --today 2026-01-01
```

Add `--trace <accountId>` and `--band baseline|positive|negative` for an account's step trace. Success writes one JSON document to stdout. Usage errors and unreadable files exit 1. Scenario and projection errors exit 2 with an `error` object on stdout containing `code` and optional `accountId` and `ruleId`.

## Golden files

- Run `just test -p retirement-cli`. Test CLI behaviour in `tests/cli.rs`. In `tests/golden.rs` every case runs through the CLI with byte-for-byte output comparison.
- The four groups under `tests/golden/` are `examples` (byte-identical to the shipped files in `examples/`), `regressions` from parity with the retired TypeScript engine, `hand-computed` and `generated`.
- To add a case, create its folder with `scenario.json` and `today`, add its sorted `manifest` line, and update the group and total counts in `tests/golden.rs`. Add a new shipped example to `EXAMPLES` in `tests/cli.rs` and give it a matching golden case and date.
- Run `just golden` only for intentional changes. It uses the release CLI to generate expected projections and required traces, then replaces the set under an exclusive lock. Another writer or active readers prevent publication. The next run recovers an interrupted swap. See `tests/publication/`.
- Inspect the diff and explain every changed number in the PR with its case, field, old and new values, and reason. Treat unexplained movement as a bug.

## Lessons From Review

- Test each documented machine-readable command as a subprocess, including launcher, stdout, stderr and exit status. Carry repeated-option tests forward. Exercise shipped examples against expected results or verify their contents against golden inputs.
- Validate the original fixture JSON at first parse. Reject misplaced and unknown keys before extraction can discard them. Apply the same strictness to run options.
- Compare golden figures directly to public output wherever available. Pin expected groups as well as total count. Check candidate names and counts against the committed inventory before replacing fixtures or manifest.
- Publish related fixtures as one generation. Readers must see a complete generation even after failure. Pause a writer before and after every rename, run a second writer and verify a reader can still open a complete generation.
