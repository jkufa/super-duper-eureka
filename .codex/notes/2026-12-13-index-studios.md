# Index studio studies

Index was integrated at `87e01d8`. Each of the six independent native GPUI studies starts there and keeps the same example plan and square controls. Their commits predate the accessibility changes in `9861375`. Keep those changes when integrating a selection.

| Study | Local commit | What the studio research informed |
| --- | --- | --- |
| 01 Contour | `e76d877ac712f964ba68f2a100124ba37bc43378` | FIELD’s [Financial Intelligence](https://field.io/work/ibm-financial-intelligence) and [Under the Surface](https://field.io/work/ibm-under-the-surface) informed a wireframe landscape shaped by the three forecast bands. |
| 02 Mosaic | `0c5d347679eecaff71df40a5c0df5212661ed0d7` | Studio Feixen’s [Oto Nové Swiss](https://www.studiofeixen.ch/oto-nove-swiss/) informed the interaction between account tiles and series. Projected share determines area. |
| 03 Type | `1818e8714b5e4c237df59bdbddd01a09bdb48378` | DIA’s [YouTube Countdown](https://www.dia.studio/work/youtube-countdown) and [IBM AWS](https://www.dia.studio/work/ibm-aws) informed the custom numerals and the rising diagonal cut across changing totals and years. The stills use reduced motion. |
| 04 Timeline | `d4a7676257fe51dba03c9f7693bbbc1359355a24` | [Locomotive](https://www.awwwards.com/locomotive/) and [Au fil de l’eau](https://aufildeleau.longueuil.quebec/ligne-du-temps) informed a date ruler that works with dragging or arrow keys. It updates the balance and range without changing the plan. |
| 05 Cadence | `d0d3656f34e0ab2b294bd3c814032b95b5c4e477` | Studio Dumbar’s [North Sea Jazz](https://studiodumbar.com/work/north-sea-jazz) and [DEMO](https://studiodumbar.com/work/demo) informed the patterned account fills and folded ribbon. |
| 06 Assembly | `2395244bd6f239275702abadbeec08b02e35589c` | onformative’s [MakeOurMark](https://onformative.com/work/makeourmark-who-are-you/) and [Samsung Ambient](https://onformative.com/work/samsung-ambient/) informed the glass panels. Height represents year-end balance across up to 32 dates. With more than six accounts the sculpture uses the portfolio total. |

The [Index audit](index-ux-accessibility.md) applies to the common starting point. Each prototype passed its app tests, formatting and focused Clippy checks. The gallery uses synthetic native renders of eight screens and states at 1240 × 840 and 1000 × 650. Recreate captures in a selected revision with `just screens` followed by `cargo run --locked -p retirement-app --features screens -- --screens --compact`.
