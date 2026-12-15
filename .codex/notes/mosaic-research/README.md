# Mosaic · A field of individual tiles

The retirement planner should answer a question when you touch the artwork. At a glance you see the balance and date. At arm’s length you can recognize your accounts. Look closely and each tile rewards the attention with a different drawing. Follow one tile to a calculation, then come back to the same place.

**The tiles are programmatic.** Each of the five builds needs its own Rust geometry generator and its own planning interaction. A fixed decorative panel fails the [review rubric](rubric.md), however beautiful. The work starts from the single-design Mosaic app at `971e89a`. Earlier studies refer to a selector that has since been removed.

## What to carry over from the workshop

**Start at a cut.** [A workshop account from Fez](https://archive.aramcoworld.com/issue/200103/zillij.in.fez.htm) describes glazing in one color, cutting and sorting pieces, then laying them face down from the center. The [cut-clay study](cut-clay.md) treats white as another carefully fitted piece. Draw the spaces between colored pieces with equal care. Generate a single field, then clip it to money boundaries and finish those edges. Preserve narrow holdings even when a joint would obscure the whole slice. Borrow the method and acknowledge the tradition. Use original geometry.

**A small number of decisions can make a large family.** At the [Parco dei Principi in Sorrento](https://www.hotelparcoprincipi.com/it/a-gio-ponti-state-of-mind/), Gio Ponti composed different rooms from thirty blue majolica designs. [The Denver Art Museum’s Rome example](https://www.denverartmuseum.org/es/node/11849) shows the same thinking in green, black and white. Give each screen a particular composition made from the same parts. Onboarding can show a large uninterrupted field. A monthly calculation might need only a single identifying cut next to the account.

**Specify what is forbidden at a join.** A [curator’s account of Athos Bulcão’s instructions to installers](https://fundathos.org.br/arquivos/saiumidia/iDeia%20Design%20-%20Athos%20Bulcao.pdf#page=3) describes a rule against forming a circle out of adjacent semicircles in one arrangement. That is an excellent design constraint for software. Decide which meetings are beautiful, which are accidental and what closes an outside edge. A local rule can change the whole image, as [Truchet tilings](https://mathworld.wolfram.com/TruchetTiling.html) demonstrate. Show the rejected arrangements in a test.

**Let the seam do some work.** In a [hydraulic cement tile](press.md), a removable divider keeps different wet pigments apart. The press leaves color against color. Four independently made corners can complete one flower when laid. Generate one decision at each shared vertex and let its four neighbors inherit it. A flower can bridge two accounts. The actual boundary between their assets must remain exact.

**Draw at two distances.** The [painted ceramics study](painted-panels.md) distinguishes a picture painted across joints from a picture that emerges when you step back from many separate motifs. The [Lisbon Oceanarium wall](https://segd.org/?p=2977) uses differences in dark and light coverage for that second effect. [Viúva Lamego’s plain fill tile](https://www.viuvalamego.com/pt/colecoes-e-azulejos/azulejo-de-preenchimento/86/) is equally instructive. Leave room for an edge, a name or a pause. The original three shares appear in the field, key, plot and breakdown. Each repeated view should answer a different question or earn its space by helping the user act.

## Three independent decisions in code

| Decision | Inputs | What must stay true |
| --- | --- | --- |
| Whose money is this? | Typed local account ID or a distinct aggregate, component or band key | A small, recognizable mark follows the owner from sidebar to legend, breakdown and inspection. No balance, name, account number, brokerage ID, clock or display rank in the seed. |
| Which face is this? | Versioned design seed, board purpose, logical cell and shared edge or junction constraints | A single account owning the whole field still gets visibly different faces. Resizing changes scale. A fractional slice reveals the underlying drawing without squeezing it. |
| How much does it represent? | Exact existing projected values, named date and explicit denominator | Clip the field in proportion to the value. Neither the number of inked pixels nor the complexity of a face changes the amount. No decoration on an empty board that resembles a holding. |

[Identity experiments](identity.md) found that 256 four-triangle cuts reduce to only 27 families after symmetry and inversion. A search found 19 distinct faces on two boards and 25 compatible joins. Use this as a calibration exercise. **Generate the composition**, even if you use the sample masks for unit tests. Enumerate possible faces, reject symmetry twins and incompatible neighbors, then choose among the survivors in a reproducible order. Bound the work and define a deterministic fallback. Build geometry when inputs change and reuse it across frames. Keep seed material out of logs, screenshots, exports and the accessibility tree.

Build the account assignment over the full roster before filtering. Resolve collisions deterministically. Do not merge two accounts or change the visible account order. Rename, reorder, balance updates, exclusion and reopening the same roster must preserve identity. Explain what happens on addition or removal. With limited inks, pair the mark with an unambiguous name, including the distinguishing suffix. Grouped accounts need their own key and a way to inspect each member. A new plan format is unnecessary.

## Interaction and legibility

The [interaction study](interaction.md) found two different dates on the same screen. The example can show $630,309 under the crosshair in September 2040 while the field still represents $1,970,223 in January 2056. Any comparison must say which figure belongs to which date. If the pinned subject is an account, show its own value, independent of the height at which it sits in the stack.

- Give the artwork a visible invitation to act. The same action must work through its text key, including for a sliver. Hover or focus previews. A click, Return or Space commits a selection. Show selection and keyboard focus separately. Escape or a visible control restores context. Handle cancelled pointer gestures and changes to the underlying plan.
- Keep the financial value in text. Give the field a concise accessible summary, then one named keyboard control per logical choice. Use the full date, subject, units, state and outcome when needed. Verify the accessibility tree and actual focus travel. State explicitly if spoken VoiceOver output is untested.
- Preserve fractional areas. Never widen a tiny holding for visibility. Give it a readable inspection target elsewhere. An undefined share needs an explanation. A negative component needs a signed figure or a different visual scale. Return bands are alternatives, never parts of one whole.
- Make a room for the number. Check all designs at 1000 × 650 before adding detail at 1240 × 840. Keep hard square corners on the interface, visible focus and the chart crosshair. Curved brushwork or a petal is welcome inside a tile. Keep dense tables, validation and credential fields on quiet, high-contrast surfaces. Every effect must still make sense with motion reduced.

## Five commissions

Each commission owns the complete native experience. The following describes the intended visual experiment and the problem to solve. Give the work its own voice. Edit these directions down if that sharpens them. Keep the distinctive question, the programmatic construction and its proof.

### 01 · Facet — Follow one account

Build a [cut-glaze field](cut-clay.md) from angular fragments. Work from shared edges inward. Compose voids and interlocks from darts, rhombi and diamonds, with a few facets of neighboring glaze values. Make the characteristic negative space survive as a tiny account key. Explore deep greens or mineral blues against bone and ink. Test at actual compact scale before choosing the lattice density. The research prototype found 1,008 symmetry classes. Its 40-cell boards failed with a strict 20% difference between nearby faces and succeeded at 15%. Recheck the Rust generator under several seeds and bound the search.

**Which part of this curve is mine?** Select a fragment to pin the account, expose its exact value and percentage and follow it across actual forecast dates. Keep the other accounts legible as context. Coordinate the field, plot, breakdown and dated readout. Let the person inspect a thin or grouped holding and return without editing the plan. A stationary selection while the pointer crosses the chart is the critical difference from the old hover. If you show a glazed portion of an outlined plan-end balance, label both dates and explicitly handle earlier balances above the final value or a zero ending balance.

### 02 · Press — Compare two dates

Use [the press study](press.md) to generate corner junctions and center stamps. Make a composition that reads as one floor at small scale and as individual molds at full size. Limit the number of pigments. Give the boundary tiles a deliberate finish. Test the board without pigment before introducing color.

**How can a balance rise while its share falls?** A pressed account opens two aligned fields on a common scale, one for each named date. Allow an actual forecast date to change, with presets or stepping and a keyboard path. Show the two balances, two shares and signed change in percentage points. The example Workplace 401(k) rises from about $389,791 on Sep 1, 2040 to $1,189,733 on Jan 1, 2056 while its share falls from 61.8% to 60.4%. Verify against core. Test equal dates and zero denominators. Preserve the original overview when the comparison closes.

### 03 · Panel — Read a year of deposits

Make the forecast chart itself the [painted ceramic panel](painted-panels.md). Remove the separate allocation poster in this study. From a distance, read the exact projected curve. Up close, find a different procedurally drawn face in each tile. Generate strokes across shared edges and clip the composition to the data. Preserve exact values between the joints. Keep the curve, crosshair and series readable with cobalt washes, contours, stable account marks, direct labels and deliberate white space. Avoid assigning meaning to invented staining, age or wear. Check that eight accounts remain distinguishable without relying on subtle changes in blue.

**Which deposits explain this month?** Select a joint on the chart with the pointer or arrow keys. Let that date open a twelve-month tile calendar for the corresponding year, then the selected month’s projected deposits and calculation. Label the period covered, especially for an end boundary on the first day of the next month. Preserve account and rule identity. Distinguish a partial year, an empty month and a date outside the projection. Use real trace details on demand. Back restores the month and focus. A paused rule must never look like a scheduled payment.

### 04 · Portico — Compare two accounts

Take the architectural approach of Ponti and Bulcão. Use distinct procedural reliefs, recesses and apertures on a strict module. Develop a rule for joining two neighbors and a rule preventing an accidental repeated shape. Try raking light and contrasting flat planes. Give the welcome, portfolio and account spaces distinct elevations. The controls stay flat and square.

**What makes these two accounts finish differently?** Select two accounts directly or through labeled keys. Pair their fields and place the opening balance, deposits, signed interest and closing balance together on a common basis. Let the person replace one, swap sides and clear. Explicitly identify the period and any exclusions. Keep a path to individual members of a group. A single account still needs an excellent solo view. Guard against equal values with nearly identical names.

### 05 · Traverse — Find the first crossing

Use [oriented paths and local connection rules](https://pmc.ncbi.nlm.nih.gov/articles/PMC7660392/) to grow an original tile network with distinct ports, turns and endpoints. Let the pattern resolve into strong graphic routes across several cells. Use a restrained signal color and a crisp terminal mark. Empty space is part of the drawing. Route length or turns must never masquerade as elapsed time or probability.

**When would each projection first reach this amount?** Enter or choose a temporary dollar figure. Let the tiles reveal the first qualifying boundary for Lower, Baseline and Higher. Selecting a band should reveal the preceding and qualifying values or an honest miss. Search real rows including the opening with ≥ before rounding. Handle a path that later falls, a partial final month, invalid input and zero variance. The [interaction study](interaction.md) supplies a small equality fixture. Clear restores the previous view. This is a lookup, with no target saved.

## Handoff and acceptance

Use [the native preview](../../../README.md#explore-mosaic) and [the review protocol](rubric.md). The same fixed synthetic accounts and calendar date appear in every review. Each candidate must supply the full evidence, including the generator proof, both native sizes and the action sequence. An independent design review and a separate code review must clear the same build. Revise each unsuccessful candidate and repeat. Keep the user’s saved plan, brokerage, installed app and unrelated local work untouched.
