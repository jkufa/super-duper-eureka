# Mosaic review rubric

The goal is a retirement planner that looks unmistakable from across a room and rewards close use. A user should be able to tell which account they are looking at, explain its contribution to the forecast and make a useful comparison without risking a saved edit. Every candidate must earn its own score.

## Required construction

**Every tile must be generated programmatically.** Design the algorithm as carefully as the resulting field. Write a deterministic Rust generator that produces paths, masks or polygons from a small vocabulary of operations. Feed those shapes to GPUI. Vary structure, cuts, stroke, adjacency or another meaningful parameter. The same code must handle new identities and additional cells. A fixed poster, an atlas of finished glyphs, a table assigning one premade drawing to each square, recoloring or rotating one motif, and noise over identical geometry all fail. A small authored set of primitives, palettes and admissible combinations is fine.

Prove it with a reproducible monochrome sheet of at least 24 generated faces with a second seed or layout, the source path to the generator, a concise explanation of how it works and tests for reproducibility, visible differences, seams or bounds, and collisions. Compare silhouette and internal geometry after accounting for reflections, rotation and color. Decorative detail alone cannot carry identity. A deliberately repeated **account key** is desirable. Within the same board each **tile face** must differ, even with one owner. Programmatic variation must never imply a difference in money or a real-world signal the data lacks.

## Scoring

Use four questions across the six scored dimensions. In the verdict, answer each question with one concrete example from the build. Score each dimension once, with no second set of points for these questions.

| Lens | Question for the reviewer | Where to score it |
| --- | --- | --- |
| Design | Does the composition lead the eye to the right figure, from the welcome screen down to a single calculation? | Art direction and craft · Whole app and typography |
| Usability | Can someone discover, complete and reverse the task without coaching, by mouse or keyboard? | Interaction · Inclusive use and resilience |
| Creativity | What original rule gives the tiles their character, and what can a person learn by using them? | Tile individuality and family · Art direction and craft · Interaction |
| Content | Can someone explain the result in their own words, tell what is projected, and recover from a mistake using the words on screen? | Content and financial clarity · Whole app and typography · Inclusive use and resilience |

An independent design reviewer scores the actual native build from the evidence below. For each row award an integer 0–10, explain the strongest piece of visible evidence and the largest remaining weakness, then multiply by the weight. Divide the sum by 100 to get the overall score out of ten. Keep two decimals and compare before rounding. A beautiful welcome screen cannot stand in for a missing screen.

| Dimension | Weight | What earns 9 or 10 |
| --- | ---: | --- |
| Art direction and craft | 20 | Immediately recognizable as its own work. A specific making process shapes the drawing, composition and use of light or negative space. It survives both a thumbnail and a close crop. Original artwork, no stock texture or arbitrary embellishment. |
| Tile individuality and family | 15 | An original construction rule creates an unmistakable family. Each large face is distinct in monochrome. A small account mark remains recognizable after renaming, reordering, changing value and restarting. No visible twinning in the test field. |
| Content and financial clarity | 15 | Plain language distinguishes reported balances from estimates and projections. The amount, date, assumptions and account ownership are easy to find. Comparisons name their units and reference. Area, time and color agree with the figures. Tiny, grouped or excluded accounts retain exact values. Concise labels explain actions. Empty states and errors give a specific next step. |
| Interaction | 20 | Someone can discover a useful question, explore it directly through the artwork, read a coordinated answer and undo or exit. Hover, focus, selection, cancellation and loss of a target have deliberate states. A reviewer can describe the benefit over the existing hover highlight in one sentence. |
| Whole app and typography | 15 | Deliberate alignment, type hierarchy and spacing across onboarding, portfolio, account, legend, details, editing, Fidelity and errors. Dense controls stay quiet. Intentional shifts in emphasis between screens. The UI holds together at both window sizes. |
| Inclusive use and resilience | 15 | Reachable, visible focus and keyboard parity. Meaning survives grayscale and reduced motion. Clear names, values, states, and recovery. Handles zero, crowded, long-label and extreme-value plans without hiding the way forward. |

Score anchors apply per row. **10** means no material improvement apparent in the inspected states. **9** means exceptional with only local polish left. **8** means strong with one meaningful weakness. **7** means competent with a visible compromise. **5–6** means only partially solved or inconsistent. **0–4** means absent, broken, or misleading. Report missing evidence as unverified and request it. Do not infer a pass.

## Acceptance and iteration

1. The builder describes a distinctive visual rule, a planning question, the state transitions, the first thing a user will see and one thing deliberately omitted. Build it in GPUI. Critique it at small scale and full size, improve it, run the checks, and commit the exact candidate locally.
2. An independent Fable 5.2 Medium reviewer inspects the native renders and interaction evidence without seeing builder effort or prior scores. An Opus 5.5 High reviewer assesses code against the common base and verifies relevant behavior. Both identify the full commit. Neither grades its own edits.
3. Design passes at **9.00/10 or above**, every dimension at least 8, all evidence present and no blocking failure. Code must have no unresolved correctness, privacy, data-loss, accessibility or regression blocker. A design score cannot override code review. A rejection states specific changes, how to verify each and what to keep.
4. Revise and recapture the failed candidate. Use a fresh independent review on the revised build, with the same rubric, and verify every objection. Recheck changed code. Keep each round’s numbers, commit, findings, changes and evidence. A rerender of an unchanged design cannot replace a failed score. No pass by rounding, self-rating, averaging rounds or picking the best judge. Repeat for each candidate until accepted. If a required provider, verification environment or access genuinely fails, record the interruption and leave the candidate unapproved until it can be resolved.

**Blocking failures** include a materially false number or visual encoding, accidental mutation of a plan or account, exposure of private data, an unreachable essential control, a core interaction with no keyboard equivalent, indistinguishable account actions, a broken build, or failure of the programmatic construction requirement. A themed header with no new interactive capability cannot pass.

## Evidence for each revision

Run `just check`. Use only local synthetic data. The following commands exercise the same native Mosaic path as the offline preview.

```sh
cargo run --locked -p retirement-app --features screens -- --screens --mosaic
cargo run --locked -p retirement-app --features screens -- --screens --mosaic --compact
```

The outputs in `target/mosaic-review/wide` and `target/mosaic-review/compact` cover 1240 × 840 and 1000 × 650. Use fixed fixture IDs and the same date. Check the regular portfolio against the original Mosaic projection of $1,970,223 on Jan 1, 2056. Keep the overview, hover, growth, range, account, rule, crowded, zero, welcome, Fidelity setup and error captures. Add a deliberate before, during and after sequence for the signature interaction at both sizes, plus visible keyboard focus. If a state is identical to an existing capture, point to that capture. Include tests for tiny and equal shares, zero, repeated updates, reorder, exclusion, long labels, keyboard operation, the accessibility tree and a returning user. Verify that setup, editing, drill-down and exit from the example still work.

**Reviewer walkthrough** — Identify the projected total, its date and largest account before touching anything. Trace a mark from sidebar to chart and details. Complete the candidate’s signature task using the pointer, then the keyboard. Exit and recover the original state. Inspect a rule, trigger a validation message and inspect the smallest and most crowded cases. Inspect the field cropped close enough to tell where two neighbors meet. List exactly what was observed, tested or unverified. A static image alone cannot establish interaction or screen-reader behavior.

**Content check** — Before reading the builder’s explanation, write one sentence answering the planning question using only what the screen tells you. Quote the label or comparison that made the answer clear. Then quote one empty state or validation message and describe the next action it suggests. Flag any meaning that came only from the brief.
