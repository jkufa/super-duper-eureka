# Cut clay · Research for 01 Facet

Phase 1 research, 14 December 2026. Research only. No app code changed. This note feeds [commission 01 Facet](README.md#01--facet--follow-one-account) and follows the [review rubric](rubric.md).

Every claim below carries one of three labels. **Loaded** means I fetched the source and read the relevant part. **Viewed** means I downloaded the image and looked at it. **Inference** means a design decision of mine that no source makes. Sources I could not load are listed at the end and support nothing here.

## Short answer

Cut-tile mosaic is a counting and joining craft. A Fez workshop glazes a whole square tile in one colour, cuts it into named shapes, sorts the pieces by shape and colour, and lays them face down from the centre out. Colour changes only where a cut falls. White is a cut piece like any other. Fields stop at a plain band, with half and quarter figures at the crop.

For the app that gives one rule set. Draw every face from three atoms on an octagon and diamond lattice, at 45° multiples only. Generate each face from its shared edges inward and reject the joins the craft would not make. Keep every share exact by clipping, and finish each data boundary as a panel joint. Let a pin hold one account still while the date moves, and show the date by how much of the field is laid.

I simulated the generator outside the repo. It yields 18,180 admissible faces in 1,008 symmetry classes. With near faces held 15% apart it filled a 10 × 4 board within two restarts on all 24 seeds.

## What the current Mosaic does

Observed in the synthetic captures at [portfolio](../../../target/studios/mosaic/portfolio.png), [compact portfolio](../../../target/studios/mosaic/compact/portfolio.png), [hover](../../../target/studios/mosaic/hover.png) and [welcome](../../../target/studios/mosaic/welcome.png), and in [mosaic.rs](../../../crates/app/src/design/mosaic.rs), [allocation.rs](../../../crates/app/src/forecast/chart/allocation.rs) and [headers.rs](../../../crates/app/src/forecast/chart/headers.rs). I read the [desktop guide](../../../crates/app/AGENTS.md) first.

- The header is a 5 × 2 board of squares, 62 to 90 logical pixels a side. `tile_slices` clips each square at the exact share. Area is correct to the existing `1e-7` tolerance. Keep that.
- Five fixed motifs sit in a table. `Star` uses 1:2 slopes, which puts 26.57° lines beside 45° ones. `Fold` inks 75% of its square and the rest ink 50%.
- A share boundary cuts a motif wherever it falls and leaves no finished edge. In the capture a cobalt sliver about 2.5 px wide sits at the left of the second top square.
- Equal colours merge across square edges because there are no joints. Each account also brings its own pastel tint, so the field has six grounds for three accounts.
- The 14 px keys read by colour alone. `swatch()` gives `Rotor` to cobalt, `Steps` to vermilion and `Diamond` to all eight other series.
- Amber on white measures 1.88:1 and fails the 3:1 benchmark for graphics.
- Hover dims other series to 14% opacity. The field describes Jan 1, 2056 while the tooltip describes Nov 1, 2040, with no label tying each to its date.

## Historical evidence

### Traditions and attribution

These are different crafts that share one idea, a picture assembled from cut glazed pieces. I name them separately and copy none of them.

| Tradition | Place and date | What the sources establish | Label |
| --- | --- | --- | --- |
| Hammadid | Qal'at Bani Hammad, Algeria, 11th c. | Large green star pieces with lustre crosses. Two shapes carry the panel. | Viewed |
| Zayyanid | Tachfiniya madrasa, Tlemcen, 14th c. | White strap pieces over coloured fills. The museum floats the fragments in plain plaster and leaves losses blank. | Viewed |
| Marinid | Al-Attarine and Bou Inania, Fez, 14th c. | A dado on the lowest quarter of the wall under a black calligraphic frieze. Each field has its own frame. | Viewed |
| Nasrid alicatado | Alhambra, Granada, 14th c. | "Assembled from cut sections of fired, glazed earthenware slabs". Five colours. A merlon band caps the dados. | Loaded, viewed |
| Saadian | Saadian Tombs and El Badi, Marrakesh, 16th c. | Lead glazes in green, blue, yellow, white and black. Three generations of work sit on one wall. | Loaded, viewed |
| Fez workshop practice | Fez, recorded 2001 | The full making sequence, the roles, the counts and the layout order. | Loaded |
| Tétouan | Tétouan | Pieces cut before the first firing, then glazed and refired one by one. Reported by an interested party. | Loaded, secondary |
| Seljuk Anatolia and Iran | 13th to 14th c. | Cut plate tiles set in plaster. Wide white mortar joints act as drawn line. | Loaded, viewed |
| Spanish single-tile imitation | The Met's Nasrid device tile, early 16th c. | "Earthenware, impressed and glazed". One pressed tile imitates the strapwork. No joints. | Loaded record, viewed |

Dynasty and date for the Commons images come from their file descriptions.

### How the work is made

Loaded, from Werner's 2001 account of three Fez craftsmen, Abdelatif Benslimane, Ahmad Burqadi and Muhammad Rashidi.

- The workshop starts with 10 cm square tiles of Fez clay, fired twice, with one face dipped in a single glaze.
- A cutter draws each shape from a template, scores it with a chisel-headed hammer on an anvil and snaps it. A finisher bevels the back "so that only the furmah's glazed edges will touch". The face stays flat and the bevel is hidden.
- Pieces are "cut and bagged by shape and color". A one metre square panel on a 24-point star needs about 5,000 pieces in 32 shapes and 8 colours. The master works backward from those counts to order tiles. One count puts the named shapes at about 360.
- The layout artist works face down on the floor from a pencilled partial diagram. The centre goes first, then the small eight-point stars that act as coordinates, then the connecting pieces. From the back the pattern is "almost impossible to discern".
- The panel is dusted with cement, backed with about 7 cm of mortar and mounted as one slab.
- Not every family is a star. Werner lists honeycombs, webs, "steps and shoulders" and checkerboards.

Archaeometry agrees on the sequence. Loaded: Seljuk bodies were fired low, under 972 °C, which keeps them soft enough to cut. Saadian zellij came from calcareous Fez clay carried about 400 km, fired at 600 to 900 °C. A secondary report of a 2003 study says 14th century Chellah pieces have no glaze drips on their edges, so they were cut after glazing.

### Organising a field

- Loaded. Star families set the spacing. "A 50-point star… needs room for its 24- and 12-point satellite stars". The pattern decides the module, and the wall decides the crop.
- Loaded. Castera builds a Comares panel by recursion. A simple line becomes interlaced bands, and the bands break into smaller pieces at a ratio of (√2 − 1)/2. He also shows that a tiling of squares and 45° rhombi can serve as the skeleton of many zellij patterns.
- Viewed. In the V&A Alhambra fragment colour follows concentric rings around a rosette. In the El Badi fragment whole rosettes alternate blue and honey, centres are black and green appears only at the small stars between them.

### Boundaries

- Viewed. At Al-Attarine three different fields meet only at a column or a corner. Each is framed by a plain turquoise band of rectangles with a thin white fillet. The field is cropped at the frame and a plain skirting runs below.
- Viewed. The El Badi fragment ends in half rosettes at the edges and quarter rosettes at the corners.
- Loaded. Alhambra dados usually end in a band of small merlons, and originals also carry it up the vertical sides.
- Loaded. Contreras's 19th century stucco replacement plates have joints that cut straight through pieces. Orihuela treats that as a sign of the copy.

### Negative space

- Viewed. In the V&A fragment the white stars and kites are cut tin-glazed pieces. Nothing in the field is a gap.
- Tertiary lead only. Saadian work reverses the usual scheme with a coloured strap on a white ground.
- Viewed. In the Iranian panel at the Met, wide white mortar joints do the drawing between turquoise and cobalt pieces.

### Variation

- Viewed. One rosette in the V&A Alhambra fragment has two petals visibly lighter than their neighbours. In the second V&A fragment the petals of a single colour run from turquoise to deep green.
- Loaded. Seljuk tone differences come from sintering temperature and copper content, 2.9 to 4.4 wt%.
- Viewed. Joints are hairlines and slightly irregular. The geometry holds. The variation is in tone.

### Scale

- Viewed. The Bou Inania minaret carries a large relief lattice with turquoise infill above a fine polychrome band. Al-Attarine uses a different pattern scale on its piers than on the dado.
- Tertiary lead only. Pieces on the Kutubiyya minaret are large for distance and pieces at the Lindaraja are as small as 2 mm.

### Repair and honesty

- Loaded. Contreras wrote that his copies kept "la forma del trazado, el colorido y distribución, omitiendo tan solo la materia". Orihuela calls them "fácilmente distinguibles por el experto" and invisible to ordinary visitors.
- Loaded. Later practice replaces losses in a different material, simplified, so old and new stay distinguishable. Torres Balbás reproduced volumes and main lines but no ornament.
- Loaded. In Marrakesh the replacement tiles differ technically from the originals and decay faster.

### Ownership, sacred content and protected designs

- Loaded. UNESCO inscribed Algeria's "art of architectural ornamentation in zellidje" in 2026 under decision 21.COM 7.b.32.
- Loaded. In 2022 Morocco's culture ministry sent Adidas a legal warning over an Algeria jersey. Adidas said the design was inspired by zellige. I found no court ruling.
- Loaded, interested party. Morocco announced a nomination project for Fez and Tétouan zellige in November 2025.
- Loaded. Calligraphy belongs to the craft. Werner describes the word Allah inlaid under 2 cm across at the Attarine. The Met mihrab of 1354 to 1355 is a sacred object. The Met's Nasrid tile carries a dynastic Arabic motto.

Inference. The technique of cut glaze is shared across a thousand years and several countries. The named panels, inscriptions, mihrab forms and dynastic emblems are not ours to take. So the app copies no panel, draws no script, completes no eight-point star, uses no merlon band and does not call its artwork zellij or Moroccan. Credit the sources in the design notes.

### Visual log

| Image | What I saw | Licence or holder |
| --- | --- | --- |
| [V&A C.130-1938](https://collections.vam.ac.uk/item/O161480/tile-unknown), Alhambra fragment | Hairline joints. Black, honey, copper green and two paler turquoise petals. White pieces are cut. | V&A |
| [V&A O86876](https://collections.vam.ac.uk/item/O86876/tile-unknown), southern Spain | 16-petal rosette, uneven greens, black zigzag ring, ochre centre | V&A |
| [Met 452791](https://www.metmuseum.org/art/collection/search/452791), Iran | Turquoise and cobalt pieces, wide white joints | The Met |
| [Met 479484](https://www.metmuseum.org/art/collection/search/479484), Nasrid device tile | Strapwork pressed into one tile, no joints | The Met |
| [Al-Attarine courtyard](https://commons.wikimedia.org/wiki/File:Al-Attarine_Madrasa_DSCF3546_(R_Prazeres).jpg) | Dado on the lowest quarter under a black frieze | R. Prazeres, CC BY-SA 4.0 |
| [Al-Attarine detail](https://commons.wikimedia.org/wiki/File:Al-Attarine_Madrasa_DSCF3564_(R_Prazeres).jpg) | Three fields, each framed and cropped | R. Prazeres, CC BY-SA 4.0 |
| [El Badi fragment](https://commons.wikimedia.org/wiki/File:Badi_Palace_zellij_DSCF6566.jpg) | Alternating rosettes, half and quarter figures at the crop | R. Prazeres, CC BY-SA 4.0 |
| [Bou Inania minaret](https://commons.wikimedia.org/wiki/File:Bou_Inania_Minaret_detail_(cropped)_DSCF8374.jpg) | Coarse lattice above a fine band | R. Prazeres, CC BY-SA 4.0 |
| [Fountain laid in reverse](https://commons.wikimedia.org/wiki/File:A_new_mosaic_fountain_being_made_in_reverse.jpg) | Only terracotta backs visible during layout | Secretum Mundi, CC BY-SA 4.0 |
| [Tachfiniya panel](https://commons.wikimedia.org/wiki/File:Panneau_de_mosa%C3%AFque_de_fa%C3%AFence_de_la_m%C3%A9dersa_Tachfiniya_de_Tlemcen.jpg) | Fragments floated in plaster, losses left blank | Riad Salih, CC BY 4.0 |
| [Qal'at Bani Hammad panel](https://commons.wikimedia.org/wiki/File:Panneau_de_mosa%C3%AFque_en_fa%C3%AFence_Kal%C3%A2a_des_B%C3%A9ni_Hammad.jpg) | Two shapes, green stars and lustre crosses | Riad Salih, CC BY 4.0 |

## Design inference

Everything from here on is my proposal.

### From evidence to rule

| Evidence | Rule for the app |
| --- | --- |
| One tile, one glaze, then cut | A piece has one flat colour. Colour changes only at a cut. No gradients, gloss, bevel or shadow. |
| White pieces are cut | One shared bone ground for every account. Drop the per-account tints. |
| A small named set of shapes | Three atoms and 15 cuts. Every edge lies at a multiple of 45°. |
| Centre, then coordinates, then connecting pieces | Place the diamonds on the lattice first. Fill faces from the rim and the shared edges inward. |
| Fields cropped at a plain band | The outside edge closes in ground. A data boundary clips the drawing and gets a fillet. |
| Tone varies, geometry holds | A bounded tonal step on some pieces. Never wobble an edge. |
| Scale follows distance | Choose the module from the pixel size. Never shrink a drawing below a 5 px edge. |
| Layout is face down | Money not yet reached at a date is drawn but not laid. |
| Repairs stay distinguishable | Context accounts go matte. Nothing fades by opacity. |
| The count rules the order | Rejected. Rounding shares to whole pieces breaks the README rule on exact areas. |

### Lattice and atoms

Work in a unit cell with y down. Let `c = 1 − 1/√2 ≈ 0.292893` and `t = √2 − 1 ≈ 0.414214`.

- The cell holds a regular octagon with vertices `V0 (1, 1−c)`, `V1 (1−c, 1)`, `V2 (c, 1)`, `V3 (0, 1−c)`, `V4 (0, c)`, `V5 (c, 0)`, `V6 (1−c, 0)`, `V7 (1, c)`. Its side is `t`.
- Edge midpoints are `M0 (1, ½)`, `M1 (1−c/2, 1−c/2)`, `M2 (½, 1)`, `M3 (c/2, 1−c/2)`, `M4 (0, ½)`, `M5 (c/2, c/2)`, `M6 (½, 0)`, `M7 (1−c/2, c/2)`. The centre is `O (½, ½)`.
- Sector `i` lies between `M[i]` and `M[i+1]` around vertex `V[i]`. Let `P[i] = M[i] + M[i+1] − V[i]`.
- The **rhombus** `R[i]` is `V[i], M[i], P[i], M[i+1]`. Its angles are 135° and 45°. Area 0.0303301.
- The **dart** `K[i]` is `O, M[i], P[i], M[i+1]`. It is concave at `P[i]`. Area 0.0732233.
- The **diamond** is the square left at each lattice vertex by four cell corners. Side `t`, area 0.1715729.

Eight darts and eight rhombi tile the octagon, area 0.8284271. Octagon plus diamond is 1. Sides `E, S, W, N` touch sectors `(7,0)`, `(1,2)`, `(3,4)`, `(5,6)`.

The eight darts together outline the star made of two overlapped squares. I treat that figure as off limits because of its religious and national uses. That caution is mine and I did not source it. The face rules below make it impossible to glaze.

### Faces and cuts

A face is two bytes. Bit `i` of `darts` and of `rhombi` says whether that atom is glazed or ground. Equal neighbours inside the octagon merge into one piece. A dart joins the next dart and its own rhombus. Rhombi never join each other. That gives 14 piece shapes, a run of one to four darts with some of their rhombi attached or a lone rhombus. The diamond is the fifteenth cut.

A face is admissible when all of these hold.

1. Glazed area is 0.40 to 0.52 of the cell, so the field keeps an even weight.
2. No run of equal darts is longer than four. This forbids the whole star and the empty one.
3. Not every rhombus is glazed.
4. At least two sectors have a dart and rhombus that differ. No face can then equal an account key.
5. The face has 6 to 12 pieces and no piece has more than five atoms.

Of 65,536 words, 18,180 pass. They fall into 1,008 classes under the eight rotations and reflections of the octagon plus glaze and ground inversion. The smallest visible change is one rhombus, 3.7% of the octagon. One dart is 8.8%.

### Joins, rim and rejected meetings

- **Side node.** Eight atoms meet at the midpoint of a shared side, 45° each. Read them in a ring. No run of equal state may exceed four. A monochrome pinwheel fails.
- **Vertex ring.** Eight rhombi surround each interior diamond. No run of equal state may exceed six. A full ring would draw a rosette around every diamond.
- **Rim.** Rhombi that touch the outside edge are ground, and rim diamonds are ground. The board ends in a plain sawtooth band.
- **Neighbours.** Two faces that share a side differ on at least 30% of the octagon area, compared as placed.
- **Twins.** A board uses each class once. Faces within two cells of each other differ by at least 15% after the best rotation or reflection, or 20% on boards of up to 16 cells. Any two faces on the board differ by at least 10%.

Hairline seams run along octagon edges and around diamonds, 1 px in a tone just darker than the ground. Equal glazes in neighbouring cells stay separate pieces.

### Building a board

1. Order the cells by distance from the rim. Corners first, then the rest of the rim, then inward, row by row within a ring.
2. For each cell draw 16-bit words from a pinned hash stream over a version tag, the board purpose, the tier, the attempt, the cell and the draw index. Reuse the FNV-1a 64 from [identity.md](identity.md) and take high bits. The low bits of FNV-1a mix poorly.
3. Force the rim rhombi to ground. Take the first word that is admissible and passes every join and distance rule against the cells already placed.
4. If 4,096 draws fail, restart the board with the next attempt number. After 8 attempts drop one tier.
5. Tiers for neighbour, near and far distance are `0.30/0.20/0.10`, `0.30/0.15/0.10`, `0.20/0.10/0` and `0/0/0`. Boards of up to 16 cells start at the first tier and larger boards at the second. Class uniqueness, the node rule, the ring rule and the rim never relax. Refuse boards over 64 cells.

No account ID, name, balance, rank or date enters the stream. Build when the board size or purpose changes and reuse the paths across frames.

The threshold matters more than the order. At 20% between near faces a 10 × 4 board failed on every seed in either order. At 15% both orders filled all 24 seeds, rim-first within two restarts and row-major within three. I keep rim-first because rim cells have the fewest options and because the commission asks for edges inward.

### Diamonds and the account key

Diamonds take the owner's deep value, the base glaze mixed 35% toward black. They are the "facets of neighbouring glaze values" in the commission, and they give the field its octagon and dot rhythm.

I tried drawing the account key inside each diamond. At a 31 px module the key is 12.8 px across and sits among cuts of the same size. It read as noise. Keep the key out of the field.

The key is the coarse form of a face. Draw a square in the account glaze, inscribe the octagon and leave some of the eight full sectors as ground. The void is the mark. Words with three to five glazed sectors and no run over four give 18 classes under the square's symmetries and inversion. Twelve of them differ pairwise on at least two sectors, 25% of the octagon. The first five differ on at least four.

Read each word left to right as sectors 0 to 7.

`00001111 00110011 01010101 01011010 01100110 00011110 00101101 00010111 00011101 00101011 01010110 00011011`

Use the first ten for the ten slots in the order above, the eleventh for the group and the twelfth as a spare. Take slot assignment and collision handling from [identity.md](identity.md) unchanged. At 14 px the octagon side is 5.8 px. The first six read well at that size in monochrome. The rest lean on their glaze and their name, so always show the name.

### Scale

| Use | Square | Drawing |
| --- | --- | --- |
| Key | 14 to 27 px | Sectors only, no seams |
| Small face | 28 to 55 px | One octagon with all 16 atoms |
| Allocation field | 62 to 90 px per square | 2 × 2 octagons per square, a 10 × 4 board, module 31 to 45 px |
| Welcome field | up to 380 px wide | 6 × 6 octagons, module about 63 px, ink and bone only |

At a 31 px module the rhombus side is 6.4 px and the diamond side 12.8 px. The module must stay at or above 24.1 px to keep a 5 px edge. Resizing changes the module and never the drawing.

The welcome board has no accounts, so it gets no colour, no joints and no key. One ink field on bone.

### Exact amounts and joints

Keep the existing mapping. One square is ten percentage points. Cumulative shares run through the squares in the rank order `0 6 4 2 9 / 8 3 7 1 5`, and each account's slice is a clip of the one drawing underneath. Share edges stay in `f64` and neighbours reuse the same edge.

Finish each boundary between two owners with a 3 px fillet centred on the exact line, bone, ink, bone. A bare ink line fails beside dark glazes, 1.67:1 against slate. Bone against any glaze is at least 3.8:1 and ink against bone is 17:1. The fillet is paint only. Hit testing and area use the exact boundary.

At the compact size the field is 310 × 124 px, so one logical pixel squared stands for $51.25 of the $1,970,223 example. One square is $197,022.

### Colour

A starting palette on a bone ground `#f7f3ea`, with ink `#101010` and seam `#d9d2c3`. Contrast is against bone.

| Slot | Glaze | Hex | Contrast | Lightest step |
| --- | --- | --- | ---: | ---: |
| 0 | Cobalt | `#1f3fae` | 7.97 | 6.25 |
| 1 | Madder | `#c23b22` | 4.81 | 4.09 |
| 2 | Copper green | `#0b7a55` | 4.83 | 4.01 |
| 3 | Aubergine | `#6b2a6e` | 8.69 | 6.70 |
| 4 | Honey | `#b06c00` | 3.80 | 3.22 |
| 5 | Slate | `#1d3d52` | 10.30 | 7.67 |
| 6 | Rose | `#b8326a` | 5.12 | 4.34 |
| 7 | Turquoise | `#007a94` | 4.50 | 3.78 |
| 8 | Umber | `#7a4a32` | 6.65 | 5.20 |
| 9 | Lavender | `#5d62b5` | 4.89 | 3.96 |

Cobalt, copper green, honey, white and black echo the five Alhambra colours. Turquoise and aubergine echo the Seljuk set. The other four are mine.

- About one glazed piece in three takes a tonal step, half lighter and half deeper, chosen by a hash of the cell and piece. Cap the step at ±0.03 OKLab lightness. My mock used a 10% sRGB mix, which measured up to 0.072 and is too much.
- The two closest pairs are copper green with turquoise and madder with rose, both at 0.10 OKLab. Retune them or the tonal steps will crowd.
- Tone carries no data. State that in the generator proof.
- Madder and copper green have almost the same luminance. In grayscale the resting field shows where the joints are but not whose square is whose. The keyed legend carries that.

### Three finishes

| Finish | Drawing | Meaning |
| --- | --- | --- |
| Glazed | Full colour pieces | Reached by the date shown |
| Drawn | Piece outlines in the owner's glaze on bone, 1 px | Part of the plan-end balance not yet reached |
| Matte | Glaze mixed 45% toward bone, 2.0 to 3.0:1 | Context while another account is pinned |

Glazed and drawn come from laying face down, where the plan exists before the picture does. Matte comes from repairs that stay distinguishable. Opacity is never used.

## Planning interaction

The question is "Which part of this curve is mine?". This builds on proposal 1 in the [interaction study](interaction.md) and adds one thing, the date shown as laid area.

**Rest.** The field shows plan end, fully glazed. A caption under it reads "Plan end · Jan 1, 2056 · $1,970,223". A line beside it reads "Select a piece to follow an account."

**Preview.** Hover or focus on a piece or on a legend key outlines every fragment of that owner with a 1 px ink line. Nothing else changes. Leaving restores the field.

**Pin.** A click, Return or Space commits. The pinned owner stays glazed and gains a 2 px ink outline. Other owners go matte. The plot outlines both edges of the pinned band, and its breakdown row is marked. A docked readout shows the 26 px key, the full name and the account's own figures. The pointer can now cross the chart without losing the pin.

**Follow a date.** With the crosshair on a date, each owner's slice is glazed for `value at date ÷ value at plan end` of its area, from the start of its slice, and drawn for the rest. The whole field keeps one dollar scale, so the glazed area equals the balance at that date. The readout names both dates.

> Roth IRA
> Nov 1, 2040 · $152,348 · 23.8% of $639,367
> Jan 1, 2056 · $485,360 · 24.6% of $1,970,223
> 31.4% of its plan-end balance reached

Those figures come from the hover capture. On that date the 401(k) is 33.2% reached, the brokerage 31.1% and the whole plan 32.5%. Follow a date with no pin too, so the old two-date clash goes away for ordinary hover.

**Keyboard.** One stop per account, a toggle button named "Pin Roth IRA" that reports its pressed state. One stop on the plot. Left and Right step one projected month, Page Up and Page Down twelve, Home and End the limits. A date reached by keyboard holds until cleared. A date reached by pointer ends when the pointer leaves the plot.

**Leaving.** Escape returns a held date to plan end. A second Escape clears the pin. "Plan end" and "Clear pin" buttons do the same. Changing mode, excluding or removing the account, or regrouping clears the pin and says why.

**Edge cases.**

- Above plan end. If the balance at the date exceeds the plan-end balance, glaze the whole slice and say "$X above its plan-end balance". Never grow the area.
- Zero at plan end. The account has no slice. Pin it from its key and show figures only, with "No balance at plan end".
- Thin holding. The outline may be wider than the slice. It marks position and never changes the fill. The key row is the target, at least 32 px high. Show "<0.1%" when rounding would print zero.
- Group. The group has its own key and pins the sum. "Show members" lists each member with its own figures.
- Growth. Opening balance, deposits and interest are parts of one whole, so the same field works with component keys. Growth stays unavailable when cumulative interest is negative.
- Return range. Bands are alternatives. Show no shared field and clear the pin on entry.
- Total at or below zero. Keep today's behaviour and show no field.

Pin and held date live with `highlighted` in the forecast owner, keyed by typed account, component or group identity. Nothing here writes the plan or runs a projection on pointer movement.

## Counterexamples

Each of these should appear as a rejected case in a test or in the review evidence.

1. A motif clipped at a share boundary with no fillet. This is today's field.
2. A face table, or one motif recoloured and rotated.
3. A random shard or Voronoi texture. Cut work has named shapes.
4. A grid of grout lines around every square. Cut mosaic has no grid.
5. A bitmap or single-tile print of a pattern. That is the cuerda seca and arista shortcut.
6. Eight equal darts, which complete the two-square star.
7. A full ring of rhombi around a diamond, or a monochrome side node.
8. A face that is a rotation, reflection or inversion of another on the same board.
9. A face equal to an account key.
10. Script, mihrab or arch outlines, merlon bands, a heraldic shield or a copy of a named panel.
11. Bevels, gloss, shadows or hand-wobbled edges. The real face is flat and the cut is true.
12. A pastel tint per account, or dimming by opacity.
13. A share rounded to whole pieces, or a sliver widened to be seen.
14. A key stamped in every diamond at the 31 px module.
15. "Zellij" or "Moroccan" as a label in the interface.

## Tests

Geometry

- The 16 atoms tile the octagon. Areas match the constants above within `1e-12` and sum to 0.8284271. Octagon plus diamond is 1.
- Every edge direction is a multiple of 45°. Every vertex lies inside the cell.
- At the smallest supported module no edge is under 5 px.

Generator

- The same inputs give the same board. A second seed gives a different one.
- Enumeration finds 18,180 admissible faces and 1,008 classes. Treat a change in either number as a deliberate version bump.
- Every face on the 10 × 4, 6 × 6 and 6 × 4 boards passes the five face rules, the node rule, the ring rule and the rim rule.
- Classes are unique per board. Distances meet the tier the board reports, checked at the threshold and just under it.
- Each counterexample from 6 to 9 is rejected by name.
- Work is bounded. The test records the tier and attempt for both seeds and fails if a board drops below its starting tier.
- The proof sheet is 6 × 4 faces in ink on white with tonal steps off, for seeds `v1` and `v2`.

Amounts

- Slice areas recover the shares within `1e-7`. Cover equal tenths, a share just below, at and above a rank cut, a zero layer, a near-total owner, six owners in one square and a tiny positive share.
- The fillet does not move the hit boundary.
- Glazed fraction equals balance at date over balance at plan end. Test zero, a middle date, the plan-end date where it is exactly 1, and a balance above plan end where it clamps and the text appears.

Identity and colour

- The twelve key words keep the pairwise distances stated above.
- Every glaze and its lightest step reach 3:1 on the ground. Every pair of glazes stays at least 0.10 apart in OKLab, and a stepped piece is at least twice as close to its own base as to any other.

Interaction

- A pin survives pointer movement across the plot and a change of date.
- Escape order, the two buttons and every clearing event restore the resting field.
- The accessibility tree has one named control per account with pressed state and dated figures.
- No plan write occurs. Removing the pinned account clears the pin and moves focus to a surviving control.
- Captures at 1000 × 650 and 1240 × 840 for rest, preview, pin, pin with date, thin holding, group, grayscale and keyboard focus.

## What I measured outside the repo

A Python reference of the generator and a mock renderer ran in a temporary directory. Nothing from them is in the repo. The stream there was BLAKE2b, so restart counts will differ under FNV-1a and need measuring again in Rust.

| Board | Seeds | Tier reached | Most restarts in that tier |
| --- | ---: | --- | ---: |
| 10 × 4 | 24 | second on all | 2 |
| 6 × 6 | 24 | second on all | 2 |
| 6 × 4 | 24 | first on 4, second on 20 | 6 |
| 8 × 8 | 6 | second on all | 3 |
| 3 × 3 | 24 | first on all | 3 |
| 10 × 2, 2 × 2, 2 × 1, 1 × 1 | 24 each | first on all | 4 |

Every board in this table started at the first tier, so a board that reached the second had already spent eight attempts. The first tier asks for 20% between near faces, which no 40-cell board met. That is why larger boards should start at the second.

I looked at the mock at actual size and at four times. The field reads as cut work, squares differ, the deep diamonds hold it together and the drawn finish is clear beside the glazed one. The mock is not evidence of the native render.

## Open questions and risks

- The 45° family is the common base of eight-fold work, so a viewer may still read the field as Islamic geometric art. The rules prevent a copy. They do not prevent a resemblance. The owner should decide whether that is acceptable.
- 40 octagons in 310 × 124 px is dense. If the compact header looks busy in Metal, fall back to one octagon per square there and keep 2 × 2 at the wide size.
- Keys seven to twelve are weak alone at 14 px. Consider a 16 px legend key.
- A balance that peaks before plan end makes the glazed area an understatement at the peak. The text covers it. A second visual may be needed for drawdown plans.
- VoiceOver output is untested here.

## Sources

### Loaded and read

- [Louis Werner, "Zillij in Fez", Saudi Aramco World 52(3), 2001](https://archive.aramcoworld.com/issue/200103/zillij.in.fez.htm). The practitioner account. Roles, clay, cutting, bevel, counts, face-down layout, backing, named families, the Attarine inscription.
- [Antonio Orihuela, "La conservación de alicatados en la Alhambra durante la etapa de Rafael Contreras", 2008](https://www.alhambra-patronato.es/ria/bitstream/handle/10514/156/La%20conservacion%20de%20los%20alicatados%20en%20la%20Alhambra.pdf?sequence=3). Five colours, the merlon band, stucco copies, joints through pieces, the principle of distinguishable repair.
- [V&A C.130-1938](https://collections.vam.ac.uk/item/O161480/tile-unknown) and [V&A O86876](https://collections.vam.ac.uk/item/O86876/tile-unknown). Museum records and images of two Nasrid cut-tile fragments.
- Met collection records [449537](https://www.metmuseum.org/art/collection/search/449537), [452791](https://www.metmuseum.org/art/collection/search/452791) and [479484](https://www.metmuseum.org/art/collection/search/479484), read through the museum's public collection API. Medium lines for Iranian cut-tile mosaic and for an impressed Nasrid tile.
- [El Halim et al., Journal of Archaeological Science: Reports 32, 2020](https://orbi.uliege.be/bitstream/2268/249896/1/JASREP%20EL%20Halim%20et%20al.pdf). Saadian glazes, colours, the wall order and three generations of work.
- [El Halim et al., Ceramics 8(1), 13, 2025](https://www.mdpi.com/2571-6131/8/1/13). Fez clay in Marrakesh and firing temperatures.
- [Dehon et al., "Restoration of decorative glazed ceramic from Morocco", CeROArt 13, 2024](https://orbi.uliege.be/bitstream/2268/324180/1/CD%20zeliges%20ceroart%202024.pdf). Replacement tiles and mortars. Read in the open repository copy.
- [Öztürk, Şimşek Franci and Kuşoğlu, Heritage Science, 2022](https://heritagesciencejournal.springeropen.com/articles/10.1186/s40494-022-00806-2). Seljuk cut mosaic, firing, colour and tone.
- [Jean-Marc Castera, "Play with Infinity", Bridges 2003](https://archive.bridgesmathart.org/2003/bridges2003-189.html). Recursion in a Comares panel and the square and rhombus skeleton.
- [UNESCO, element 02280](https://ich.unesco.org/en/RL/the-art-of-architectural-ornamentation-in-zellidje-glazed-ceramics-associated-knowledge-and-skills-02280). The 2026 inscription.
- [AP report](https://www.foxsports.com/articles/soccer/adidas-confirms-moroccan-art-inspired-algerian-soccer-jersey) and [Al Jazeera, 1 October 2022](https://www.aljazeera.com/sports/2022/10/1/morocco-demands-adidas-withdraw-algeria-football-jersey). The jersey dispute.
- [Lahcen Haddad, Morocco World News, 12 December 2026](https://www.moroccoworldnews.com/2026/12/350785/moroccan-zellige-from-the-almohad-minaret-to-the-contemporary-city/). Secondary and from an interested party. Chellah analysis, the Fez and Tétouan sequences, the nomination project.
- [Ruchita Choksey, undergraduate ethnography, WPI, 2020](https://www.wpi.edu/sites/default/files/2021/03/15/Ruchita%20Choksey%2C%20An%20Ethnographic%20Study%20of%20Zellige%20Craftsmen_0.pdf). Workers move from drawing to cutting to laying. Student work through translators.
- Wikipedia, "Zellij". Tertiary. Used for leads on Tétouan, Kutubiyya, Lindaraja and the Saadian reversal, each marked above.

### Not loaded

These support no statement in this note. Fetch them before relying on them.

- Met essays and catalogue pages on the 1354 mihrab and Nasrid tiles. The site returned HTTP 429.
- Getty conservation PDFs and a Díez Jorge paper on Alhambra tilework. Bot wall.
- Thalal and Hasba on zellij symmetry, and the IUCr newsletter. HTTP 403.
- Shafer, Journal of North African Studies 24(5), 2018, doi 10.1080/13629387.2018.1483877. Metadata only.
- A Complutense thesis on Tétouan zellij. The download failed.
- Cuadernos de la Alhambra 19-20. The file forbids text extraction, so I discarded it.
- Ben Amara, Schvoerer, Haddad and Akerraz, Revue d'Archéométrie 27, 2003. Known only through Haddad's report.
