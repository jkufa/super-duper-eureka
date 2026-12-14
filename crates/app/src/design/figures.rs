use std::time::Duration;

use gpui_kit::{
    Animation, AnimationExt, Div, Role, Transformation, base::TestSupportExt, div, ease_out_quint,
    point, prelude::*, px, relative, rgb, svg,
};

use super::{INK, SIGNAL};

pub fn balance(text: String, max_height: f32, heading: &str) -> impl IntoElement {
    let label = div()
        .id("forecast-total")
        .role(Role::Label)
        .aria_label(format!("{heading}, {text}"))
        .test_support();
    if let Some(figures) = lettering(&text, 112., max_height) {
        label.child(figures)
    } else {
        label.text_size(px(46.)).line_height(px(56.)).child(text)
    }
}

pub fn years(from: i16, to: i16) -> impl IntoElement {
    div()
        .id("plan-years")
        .role(Role::Label)
        .aria_label(format!("Projection from {from} to {to}"))
        .test_support()
        .children(lettering(&format!("{from:04}→{to:04}"), 148., 260.))
}

struct Glyph {
    /// Ink width in units per 100-unit cap height.
    width: f32,
    path: &'static str,
    color: u32,
}

fn glyph(ch: char) -> Option<Glyph> {
    let (width, path) = match ch {
        '0' => (
            70.,
            "M35 0Q70 0 70 36V64Q70 100 35 100Q0 100 0 64V36Q0 0 35 0Z
            M35 19Q26 19 26 32V68Q26 81 35 81Q44 81 44 68V32Q44 19 35 19Z",
        ),
        '1' => (44., "M0 16L21 1H44V99H17V31L0 42Z"),
        '2' => (
            68.,
            "M0 36V33Q0 0 34 0Q68 0 68 29C68 49 56 55 40 68L28 78H68V99H0V79
            L33 47C40 40 43 36 43 29Q43 19 34 19Q25 19 25 32V36Z",
        ),
        '3' => (
            69.,
            "M1 35Q1 0 35 0C57 0 68 10 68 26Q68 42 53 48Q69 53 69 71
            Q69 100 34 100Q0 100 0 66H25Q25 81 34 81Q44 81 44 69Q44 58 31 58H24V39H32
            Q43 39 43 29Q43 19 34 19Q26 19 26 35Z",
        ),
        '4' => (75., "M0 58L31 1H65V58H75V78H65V99H40V78H0Z M21 58H40V22Z"),
        '5' => (
            68.,
            "M4 1H65V22H25L24 39Q30 33 41 33C59 33 68 45 68 65Q68 100 34 100
            Q1 100 0 69H25Q26 81 34 81Q43 81 43 65Q43 51 34 51Q27 51 24 58H0Z",
        ),
        '6' => (
            70.,
            "M69 29H44Q43 19 35 19Q25 19 25 36V42Q31 34 43 34Q70 34 70 65
            Q70 100 35 100Q0 100 0 62V40Q0 0 36 0Q67 0 69 29Z
            M35 52Q25 52 25 66Q25 81 35 81Q45 81 45 66Q45 52 35 52Z",
        ),
        '7' => (65., "M0 1H65V21C48 50 41 74 40 99H12C14 73 23 49 40 23H0Z"),
        '8' => (
            70.,
            "M16 48Q2 42 2 26Q2 0 35 0Q68 0 68 26Q68 42 54 48Q70 54 70 71
            Q70 100 35 100Q0 100 0 71Q0 54 16 48Z
            M35 18Q26 18 26 29Q26 40 35 40Q44 40 44 29Q44 18 35 18Z
            M35 57Q25 57 25 69Q25 82 35 82Q45 82 45 69Q45 57 35 57Z",
        ),
        '9' => (
            70.,
            "M1 71H26Q27 81 35 81Q45 81 45 64V58Q39 66 27 66Q0 66 0 35
            Q0 0 35 0Q70 0 70 38V60Q70 100 34 100Q3 100 1 71Z
            M35 48Q45 48 45 34Q45 19 35 19Q25 19 25 34Q25 48 35 48Z",
        ),
        '$' => (
            66.,
            "M27 0H39V8Q64 11 65 36H42Q41 25 32 25Q24 25 24 32
            C24 43 66 38 66 65Q66 89 39 92V100H27V92Q1 90 0 63H24Q25 75 34 75Q42 75 42 68
            C42 56 1 62 1 34Q1 11 27 8Z",
        ),
        ',' => (22., "M0 76H22V96L10 111H0L6 98H0Z"),
        '→' => (116., "M7 39H68L44 13H74L110 50L74 87H44L68 61H7Z"),
        _ => return None,
    };
    let color = if matches!(ch, ',' | '→') {
        SIGNAL
    } else {
        INK
    };
    Some(Glyph { width, path, color })
}

fn lettering(text: &str, height: f32, max_height: f32) -> Option<Div> {
    const TRACKING: f32 = 4.;
    let glyphs = text.chars().map(glyph).collect::<Option<Vec<_>>>()?;
    let width = glyphs.iter().map(|g| g.width + TRACKING).sum::<f32>() - TRACKING;
    let ratio = width / height;
    let animation = Animation::new(Duration::from_millis(580));
    let line = div()
        .flex()
        .size_full()
        .gap(relative(TRACKING / width))
        .with_animation("projection-entrance", animation, move |line, time| {
            line.children(glyphs.iter().scan(0., |cursor, glyph| {
                let start = *cursor / width;
                let end = (*cursor + glyph.width) / width;
                *cursor += glyph.width + TRACKING;
                Some(glyph.draw(start, end, height, time))
            }))
        });
    Some(
        div()
            .w_full()
            .max_w(px(max_height * ratio))
            .aspect_ratio(ratio)
            .child(line),
    )
}

impl Glyph {
    fn draw(&self, start: f32, end: f32, height: f32, time: f32) -> impl IntoElement + use<> {
        let progress = ((time - start * 0.38) / 0.62).clamp(0., 1.);
        let offset = 14. * (1. - ease_out_quint()(progress));
        svg()
            .w(relative(end - start))
            .h_full()
            .text_color(rgb(self.color))
            .with_transformation(Transformation::translate(point(px(0.), px(offset))))
            .data(self.outline(start, end, height).as_bytes())
    }

    fn outline(&self, start: f32, end: f32, height: f32) -> String {
        let cut = |x: f32| 61. - 51. * x * x;
        let (left, right) = (cut(start), cut(end));
        let (width, path) = (self.width, self.path);
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} 112" preserveAspectRatio="none">
            <clipPath id="slice"><path d="M0 0H{width}V{right}L0 {left}Z M0 {}L{width} {}V112H0Z"/></clipPath>
            <path clip-path="url(#slice)" fill-rule="evenodd" d="{path}"/></svg>"##,
            left + 2.3,
            right + 2.3,
        )
    }
}
