# Painted panels: research for the Mosaic study

Phase 1 research, 2026-12-14. Nothing here is implemented. Sections 1 and 2 are facts. Sections 3 onward are proposals.

Sizes are logical pixels. The captures in `target/studios/mosaic` are 2× renders of 1240 × 840 and 1000 × 650 at revision `0c5d347`.

## 1. What the captures show

- **Six colours at full strength.** Cobalt, vermilion and green each have a pale partner (`#a7baff`, `#ffb3ce`, `#c6fa4b`). Saturated pixels cover 13.4% of the portfolio and account windows across five hue families. They cover 0% of the two Fidelity screens.
- **Shares are drawn four times on Portfolio.** The motif block, the legend, the stacked chart and the Final share bars all show the same three percentages.
- **Share boundaries fall inside tiles.** `tile_slices` cuts each motif at the share fraction. In `account.png` this leaves a pink sliver about 6 px wide and a cut rotor in the top-left tile. The data boundary and the tile joint are two different grids.
- **Colour changes meaning between screens.** Blue is Workplace 401(k) on Portfolio and Interest on the account page. Green is Brokerage, then Starting balance.
- **Motifs vanish at 14 px.** The sidebar and legend swatches read by colour alone.
- **The welcome block carries no data.** It uses all six colours before the user has entered anything.
- **Forms and connection screens are already calm.** They use ink, grey rules and white. The dimmed motif block shows through behind both dialogs.
- **Dates use two formats.** The sidebar shows `2056-01-01` and the hero shows `Jan 1, 2056`.

## 2. Source facts

Each fact below was read on the linked page unless marked otherwise.

### Museum objects

| Source | Fact |
| --- | --- |
| [Grand panorama of Lisbon, MNAz](https://artsandculture.google.com/asset/grand-panorama-of-lisbon-ribeira-royal-palace-gabriel-del-barco-attrib/zAEzUKmNN9GdGg) | Blue on white faience, dated 1700, attributed to Gabriel del Barco. 114 cm × 2247 cm. It ran as a dado above the skirting of the Counts of Tentúgal's palace, "interrupted only by doors and windows". The record suggests buildings are out of proportion because of their relative importance. |
| [Altarpiece of Nossa Senhora da Vida, MNAz](https://artsandculture.google.com/asset/altarpiece-of-nossa-senhora-da-vida/fwHfV9ZCiZlomg) | About 1580, attributed to Marçal de Matos, painted across 1,498 tiles with "a wide range of tones". The empty space at its centre was a window in the church of Santo André. The museum presents the link between panel and architecture as central to Portuguese production. |
| [Female welcome figure, MNAz](https://artsandculture.google.com/asset/female-welcome-figure/0wG97omgoDwwyw) | 1725–1750, 177 cm × 145.5 cm. The life-size figure is cut out along its silhouette. The parts were cut after firing, as they were being applied. |
| [Panel C.49:1 to 4-1973, V&A](https://collections.vam.ac.uk/item/O341774/) | Lisbon, about 1720–30. 120 tiles in four sections, 139.7 cm × 170.2 cm, tin-glazed earthenware painted in blue. A 10 × 12 grid gives tiles of about 14 cm (my arithmetic). |
| [Tile panel C.48-1973, V&A](https://collections.vam.ac.uk/item/O94332/) | Tilework "formed a continuous dado around grand rooms, along corridors and up staircases". Figurative scenes sit inside a painted architectural framework. |
| [Pombaline pattern tiles, MNAz](https://artsandculture.google.com/asset/ashlars-of-pombalino-pattern-tiles/dQHArtelyy3j3Q) | 1750–1780. Pattern tiles returned for the rebuilding of Lisbon as "an efficient and low-cost solution". Patterns generally alternate a radial-motif tile with a grid-shaped one. |
| [Pattern tiles, Fábrica Roseira, MNAz](https://artsandculture.google.com/asset/pattern-azulejos-fabrica-roseira-fabrica-roseira/kQGgwvTalzg02Q?hl=en) | 1833–1880, stamped faience. From the mid-19th century these covered ordinary façades. |
| [Fernando Pessoa, Júlio Pomar, MNAz](https://artsandculture.google.com/asset/fernando-pessoa-júlio-pomar-fábrica-cerâmica-viúva-lamego-production-ratton-cerâmicas/agExvt_jIKLe4w) | 1988, for Alto dos Moinhos station. Blue on white was "used exclusively between 1690 and 1750". Pomar drew with a marker pen on paper and the drawings were transferred to the tiles at exact scale. |

### Process

| Source | Fact |
| --- | --- |
| [Tin-glazed pottery, Wikipedia](https://en.wikipedia.org/wiki/Tin-glazed_pottery) (secondary) | Decoration is usually brushed onto the unfired glaze with metal oxides: cobalt, copper, iron, manganese and antimony. |
| [Maiolica, Wikipedia](https://en.wikipedia.org/wiki/Maiolica) (secondary) | The unfired glaze "absorbs pigment like fresco, making errors impossible to fix". |
| [Earthenware Tiles of Portugal, Carol Ventura](https://carolventura.com/tiles.htm) (secondary, one author) | The design is traced on paper, pricked with a pin and pounced with powdered charcoal. Colours are painted over the dots and the tile is fired at about 980 °C. |
| [Sant'Anna, artisanal production](https://www.santanna.com.pt/producao_artesanal) | The factory states that it has made everything by hand since 1741, from preparing the clay to glazing and painting. |
| [Viúva Lamego, fill tile](https://www.viuvalamego.com/pt/colecoes-e-azulejos/azulejo-de-preenchimento/86/) | A plain "fill tile" complements the pattern tile. It is also used at edges where the pattern tile fits poorly. |
| [Az Infinitum](https://www.timemachine.eu/ltm-projects/az-infinitum-azulejo-indexation-and-referencing-system/) | Figurative panels are unique and made for one location. Pattern tiles are serial and can be combined in different ways. The database catalogues patterns and frames separately. |

### Modern work

| Source | Fact |
| --- | --- |
| [Jardim Zoológico station, Metropolitano de Lisboa](https://www.metrolisboa.pt/viver/jardim-zoologico/) | Maria Keil, 1959. One tile design: a bar as a frame and a circular sector inside it. The pattern comes from alternating colour and sector along each course. The rhythm is interrupted now and then by a vertical group of four equal tiles. |
| [Campo Pequeno station](https://www.metrolisboa.pt/viver/campo-pequeno/) and [station art index](https://www.metrolisboa.pt/viver/arte-nas-estacoes/) | Keil laid a mesh of oblique lines on pale blue. "Here and there" an element is coloured ochre or black and white and stands out from the ground. At Restauradores a blue and lilac pattern is dotted with strong contrasts. |
| [Viúva Lamego, O Azulejo](https://www.viuvalamego.com/pt/sobre/o-azulejo/) | Keil, quoted by the factory: the tile "is essentially a presence, a shine". Most people do not see walls, they feel them. |
| [Campo Grande station](https://www.metrolisboa.pt/viver/campo-grande-linha-amarela/) | Eduardo Nery, 1993. He moved 18th-century welcome figures into the station and used his Op Art experience for optical effects. |
| [Tiles of the Ocean, SEGD](https://segd.org/?p=2977) | Chermayeff & Geismar for the Lisbon Oceanarium. 54,000 handmade blue and white tiles. Scanned images were pixelated into 64 geometric tile designs, each a set percentage of dark to light. Close up the viewer sees single creatures. From a distance the large picture appears. |
| [Grão by Pedrita, Dezeen](https://www.dezeen.com/2007/09/06/grao-by-pedrita/) | End-of-line factory tiles each act as one pixel. The image reads only from a distance. Close up it looks like a random arrangement. Bright red tiles were scarce, which limited the range. |
| [Mural at Jardim Botto Machado, Time Out](https://www.timeout.pt/lisboa/pt/coisas-para-fazer/nunca-se-viu-um-mural-assim) | André Saraiva with Viúva Lamego, 2016. 188 m, 52,738 hand-painted tiles, in broad strokes. He first saw it upright on the opening day. |
| [Louvor da Vivacidade, Add Fuel](https://www.addfuel.com/work/installations/add-fuel-louvor-da-vivacidade/) | 2017, about 200 m². Built from patterns selected from the 1959 panels beside it. |
| [Mattonelle Margherita, Mutina](https://www.mutina.it/en/collection/mattonelle-margherita) | Nathalie Du Pasquier. 41 patterns: 33 graphics and 8 plain elements across two sizes. Plain tiles are part of the set. |
| [Maria Ana Vasco Costa, Homo Faber](https://www.homofaber.com/en/artisans/maria-ana-vasco-costa-ceramics-portugal) | Monochrome three-dimensional tiles. She accepts imperfections "if the piece works well as a whole". |

### Repair

| Source | Fact |
| --- | --- |
| [Coutinho, Bailão and Vieira, Conservar Património 27 (2018)](https://doi.org/10.14568/cp2017004) (abstract read) | MNAz planned to put a late 17th-century panel on permanent display "even though incomplete". Chromatic reintegration of the missing figurative areas was the hardest part of the treatment. |

### Not verified

- The LNEC repository timed out. I could not read its papers on glaze technology or on restoration after Cesare Brandi.
- I found no source for position marks on tile backs.
- The Metropolitan Museum's search returned no azulejo panel.
- Claims that Nery fragmented the Campo Grande figures are not on the Metro page.

## 3. What I take from the sources

These are my readings.

- **Three things vary separately.** The glaze is one white ground shared by every tile. The hand is a line and a wash that cross the whole surface. The tile is an identical unit that can be counted and replaced.
- **There are two ways an image meets the joints.** In the painted panel the picture is continuous and the joints cut it without changing it. In the Oceanarium wall and Grão the tile is the atom and the picture appears at a distance. Our study mixes them: motif tiles sliced at arbitrary fractions. Exact figures need the first way.
- **White is planned.** The window in the altarpiece, the fill tile at an edge and the wall above a dado are parts of the design.
- **Chroma is rationed.** One blue held for sixty years. Keil spends her accent "here and there".
- **Draft and final are different states.** The pounced dots are the design. The paint is final once it meets the glaze.
- **A gap is shown.** The museum exhibits an incomplete panel and treats the fill as the hard decision.

## 4. Proposed direction: one blue, read twice

The forecast becomes the panel. One cobalt, in fixed washes on white, shows money. Ink shows words and controls. From across the room the user reads one rising shape. Up close each time unit is a tile that can be selected.

### Colour

| Token | Value | Use |
| --- | --- | --- |
| `COBALT` (existing) | `#2631ee` | Full wash and all lines. 7.62:1 on white. |
| Wash 2 | `#787ff4` (62%) | Second layer. 3.42:1 on white. |
| Wash 3 | `#b5b9f9` (34%) | Third layer. 1.86:1 on white, so it always carries a cobalt contour (4.09:1). |
| Wash 4 | `#e5e6fd` (12%) | Return range band and de-emphasised layers. Never an account. Ink on it is 15.5:1. |
| `WARN`, `LOSS` (existing) | `#904a08`, `#b42328` | The only other hues. Both pass 6.5:1 on white. |

Drop vermilion, green and the three pale tints. Cobalt never colours text, buttons, focus or selection.

### Marks

All marks are flat rectangles, lines or paths. There are no gradients, textures, shadows or rounded corners.

| Mark | Construction | Meaning | Basis |
| --- | --- | --- | --- |
| Wash | Flat fill in one of the four steps. Darkest layer at the bottom. | Money in the projection. | Blue on white. The Oceanarium's stepped tones. |
| Contour | 1.5 px cobalt line with mitred joins on the top edge of the total and of any wash 3 layer. Layers are separated by a 2 px white gap. | The drawn line. Separates low-contrast washes. | Pomar's marker line transferred at scale. |
| Joint | 1 px white line over paint. Vertical joints fall on the time unit. Horizontal joints fall on value ticks. On unpainted ground only labelled ticks are drawn, in `LINE`. | The unit of time or money. | The panel grid. |
| Pounce | 2 px cobalt squares at 6 px pitch along a path or outline. No fill. | Planned and not yet in the result: drafts, paused rules, range bounds, the example plan. | The pounced design before painting. |
| Hatch | 1 px vertical lines in wash 2 at 4 px pitch on white. | A value that is in the result but came from an older or manual figure. | Reintegration of a missing area. |
| Blank | White tile with a 1 px `LINE` outline and a muted label. | Missing: a failed refresh or no data. | The incomplete panel on display. |
| Accent | 8 px solid `WARN` or `LOSS` square before the message. One per region. | Attention. | Keil's rare accent. |

Square pounce dots are my adaptation to the app's square-corner rule.

At 12–14 px a swatch is a plain square of the wash with a 1 px cobalt outline. State still reads: three dots a side for pounce, three lines for hatch. Retire the five motifs in `design/mosaic.rs`.

### Grid and layout

- The content area is 928 px wide at 1240 and 688 px at 1000. Use 32 columns: 29 px and 21.5 px.
- Choose the time unit from month, quarter, half-year, year, two years and five years so a column is 16–40 px wide. Thirty years gives 25 px columns.
- Halve the value ticks until a row is at most twice the column width. Label every second one.
- The panel has no outer frame. Its top edge is the projection and everything above it stays white.
- At 1240 the right six columns hold direct labels: name, share and amount beside each layer's end. This replaces the motif block. In compact mode the labels move to the legend row and the panel takes all 32 columns.
- One caption band one row high under the panel holds years and event ticks.
- Target at most 15% painted area per window, in one hue family.

### Typography

- Keep the current family. Text is `INK` or `MUTED`.
- **Large.** The hero figure stays near 64 px semibold at 1240 and 52 px in compact, with tabular lining numerals. It sits on white with one column clear on every side and nothing to its right for twelve columns. The welcome headline is 56 px, or 44 px in compact.
- **Small.** Section heads 20 px semibold. Labels 13 px muted. Table figures 14 px tabular, right aligned. Axis and tile labels 11 px minimum.
- No text is set over a wash. Labels sit on white beside the paint, joined by a 1 px rule.
- Use `Jan 1, 2056` everywhere outside inputs. Keep `2056-01-01` inside date fields.
- Sentence case throughout. No decorative capitals, script or display serif.

### Interaction

- **Inspect.** Pointing at or focusing the panel selects a time unit. The crosshair becomes a full-height ink joint at the exact date and the tooltip attaches to it. Left and Right move one unit. Home and End jump to the ends.
- **Isolate.** Pointing at a legend entry, sidebar account or layer keeps that layer and drops the others to wash 4 with their contours. This replaces the 14% opacity dim.
- **Commit.** Saving turns pounce into wash from left to right in about 200 ms. Pausing turns wash back into pounce. With reduced motion both are instant.
- **Accessibility.** The panel is one focus stop with a text summary, as `forecast-allocation` is now. Every state has its own mark and label, so nothing depends on colour.

### Screens

- **Onboarding.** Replace the decorative block with an empty panel in the right fourteen columns: faint joints, a pounced baseline and the end-date joint labelled with the plan's year. Three blank tiles name what will be painted: starting balance, contributions and growth. Pointing at Open example previews its outline in pounce. The left sixteen columns hold the headline and actions on white.
- **Portfolio.** Remove the motif block. The hero keeps white to its right. The chart is the panel, with accounts as washes ordered by projected size. Up to three accounts get their own wash. The rest are drawn as one white layer with a contour, labelled "N other accounts". The table and sidebar still list every account. Return range draws the bounds as pounced lines over wash 4.
- **Account.** The same panel with starting balance at full wash, contributions at wash 2 and interest at wash 3. Each contribution row gets a cadence strip: twelve 8 px tiles for the next twelve months, toned by the number of deposits in each. A paused rule shows the strip in pounce. An excluded account shows its swatch in pounce in the sidebar.
- **Forms.** Dialogs stay white with ink controls and the existing focus ring. The background behind the scrim shows no motif block. Optional second step: a preview strip one and a half rows high at the top of the dialog, showing the draft's contour in pounce over the saved contour and the change in ink.
- **Alerts.** The example plan notice becomes a white tile with a pounced outline. Attention uses a 1 px `WARN` border, the accent square and a `WARN` title on white. Failure uses `LOSS` the same way. The affected figure also changes where it sits: a hatched swatch for a balance older than its refresh, a blank tile where a refresh failed.
- **Details.** Table rows are 32 px, or 28 px in compact, separated by 1 px rules. Every fifth year gets a darker rule and the end row a full cobalt rule. Lower and Higher columns are muted. The Final share bar keeps its exact length and gains white joints every 10%. The tooltip is a white tile with a 1 px ink border.

### Where to leave white

- Above the projection inside the panel.
- Twelve or more columns to the right of the hero figure.
- All of the Fidelity and key screens.
- Dialogs, except the optional preview strip.
- The sidebar, apart from swatches.
- One row between the panel and the figures below it.

### What to avoid

- Florals, scrollwork, cartouches, painted frames and star or quatrefoil motifs.
- Crackle, brush textures, bevels and tile shadows.
- Rounding a figure to fit a tile. Joints mark units and the curve stays exact.
- Cobalt as a general accent. A second data hue.

## 5. Constraints and risks

- This follows `crates/app/AGENTS.md`: square surfaces, the shared palette through `Theme::update`, the focus ring and crosshair, stable IDs, and no projection work in render. The cadence strip and the preview strip need figures from core.
- Tone alone separates layers. Three washes are the limit, so plans with many accounts depend on the grouped layer and the table. This needs a test with eight to ten accounts.
- Tone still means two things: accounts on Portfolio and growth parts on the account page. Direct labels carry the difference. Check that in a walkthrough.
- The preview strip runs a projection on draft changes. Measure it in a release build before committing to it.
- The threshold at which a balance counts as old enough to hatch is a product decision.
