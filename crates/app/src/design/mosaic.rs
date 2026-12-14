use gpui_kit::{Div, PathBuilder, canvas, div, point, prelude::*, px, rgb, rgba};

use super::{INK, PAPER};
const COBALT: u32 = 0x2631ee;
const VERMILION: u32 = 0xff4218;
const GREEN: u32 = 0x00865c;
pub const SERIES: [u32; 10] = [
    COBALT, VERMILION, GREEN, 0xb23ad9, 0xffac00, 0x174664, 0xd40061, 0x0083ad, 0x795040, 0x696bc3,
];

#[derive(Clone, Copy)]
pub enum Motif {
    Rotor,
    Fold,
    Diamond,
    Steps,
    Star,
}

impl Motif {
    fn polygons(self) -> &'static [&'static [(f32, f32)]] {
        match self {
            Self::Rotor => &[
                &[(0., 0.), (1., 0.), (1., 1.)],
                &[(2., 0.), (2., 1.), (1., 1.)],
                &[(2., 2.), (1., 2.), (1., 1.)],
                &[(0., 2.), (0., 1.), (1., 1.)],
            ],
            Self::Fold => &[
                &[(0., 0.), (1., 0.), (1., 1.), (0., 2.)],
                &[(1., 1.), (2., 0.), (2., 2.), (1., 2.)],
            ],
            Self::Diamond => &[&[(0., 1.), (1., 0.), (2., 1.), (1., 2.)]],
            Self::Steps => &[
                &[(0., 1.), (1., 0.), (1., 1.)],
                &[(1., 1.), (2., 0.), (2., 1.)],
                &[(0., 2.), (1., 1.), (1., 2.)],
                &[(1., 2.), (2., 1.), (2., 2.)],
            ],
            Self::Star => &[
                &[(0., 0.), (1., 0.5), (2., 0.)],
                &[(2., 0.), (1.5, 1.), (2., 2.)],
                &[(2., 2.), (1., 1.5), (0., 2.)],
                &[(0., 2.), (0.5, 1.), (0., 0.)],
            ],
        }
    }
}

pub fn tile(color: u32, motif: Motif) -> Div {
    let tint = match color {
        COBALT => rgb(0xa7baff),
        VERMILION => rgb(0xffb3ce),
        GREEN => rgb(0xc6fa4b),
        INK => rgb(PAPER),
        _ => rgb(color).blend(rgba(0xffffffaa)),
    };
    div().flex_none().bg(tint).child(
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let at = |(x, y)| {
                    point(
                        bounds.left() + bounds.size.width * (x * 0.5),
                        bounds.top() + bounds.size.height * (y * 0.5),
                    )
                };
                let mut path = PathBuilder::fill();
                for polygon in motif.polygons() {
                    if let Some((first, rest)) = polygon.split_first() {
                        path.move_to(at(*first));
                        for corner in rest {
                            path.line_to(at(*corner));
                        }
                        path.close();
                    }
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(color));
                }
            },
        )
        .size_full(),
    )
}

pub fn swatch(color: u32, side: f32) -> Div {
    let motif = match color {
        COBALT => Motif::Rotor,
        VERMILION => Motif::Steps,
        _ => Motif::Diamond,
    };
    tile(color, motif).size(px(side))
}

pub fn poster() -> Div {
    use Motif::*;
    div().flex().flex_col().children(
        [
            [(0, Rotor), (1, Steps), (2, Diamond)],
            [(2, Fold), (0, Star), (1, Rotor)],
            [(1, Diamond), (2, Steps), (0, Fold)],
        ]
        .map(|line| {
            div()
                .flex()
                .flex_1()
                .children(line.map(|(i, motif)| tile(SERIES[i], motif).flex_1().h_full()))
        }),
    )
}
