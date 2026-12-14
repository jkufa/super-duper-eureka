use std::rc::Rc;

use gpui_kit::{
    Background, Bounds, PathBuilder, Pixels, Point, Rgba, Role, Window, canvas, div,
    linear_color_stop, linear_gradient, point, prelude::*, px, rgb, rgba,
};
use retirement_core::date::CalendarDate;

use super::{column, data::Projection, date_text, label};
use crate::model::Plan;

const MAX_PANELS: usize = 32;
const MAX_ROWS: usize = 6;

pub(crate) struct Assembly {
    rows: Rc<[Row]>,
    caption: String,
}

struct Row {
    color: u32,
    /// Closing balances as fractions of the largest displayed balance, earliest first.
    heights: Vec<f32>,
}

impl Assembly {
    pub(crate) fn example(today: CalendarDate) -> Option<Self> {
        let scenario = Plan::example(today).scenario(today).ok()?;
        let data = Projection::new(scenario.into(), None).ok()?;
        let mut example = Self::new(&data)?;
        example.caption.insert_str(0, "Example   /   ");
        Some(example)
    }

    pub(super) fn new(data: &Projection) -> Option<Self> {
        let first = data.years.first()?.year;
        let last = data.years.last()?.year;
        let count = data.years.len().min(MAX_PANELS);
        let boundaries = (0..count)
            .map(|i| {
                let index = i * (data.years.len() - 1) / (count - 1).max(1);
                data.years[index].months.end
            })
            .collect::<Vec<_>>();
        let separate = data.accounts.len() <= MAX_ROWS;
        let mut series: Vec<_> = if separate {
            data.accounts
                .iter()
                .map(|holding| {
                    let values = boundaries
                        .iter()
                        .map(|&index| holding.balances[index])
                        .collect::<Vec<_>>();
                    (holding.color(crate::design::Studio::Assembly), values)
                })
                .collect()
        } else {
            vec![(
                crate::design::Studio::Assembly.color(0),
                boundaries
                    .iter()
                    .map(|&index| data.baseline.balance(index))
                    .collect(),
            )]
        };
        series.retain(|(_, amounts)| amounts.iter().any(|&value| value > 0.));
        series.sort_by(|(_, a), (_, b)| b[count - 1].total_cmp(&a[count - 1]));
        let peak = series
            .iter()
            .flat_map(|(_, amounts)| amounts)
            .copied()
            .fold(0., f64::max);
        if peak == 0. {
            return None;
        }
        let rows = series
            .into_iter()
            .map(|(color, amounts)| Row {
                color,
                heights: amounts.into_iter().map(|v| (v / peak) as f32).collect(),
            })
            .collect();
        let end = data.scenario.end_date();
        let subject = if !separate {
            "portfolio total"
        } else if data.accounts.len() == 1 {
            "balance"
        } else {
            "balances by account"
        };
        let caption = if count == 1 {
            format!("Projected {subject} · {}", date_text(end))
        } else if count < data.years.len() || end.month() != 1 || end.day() != 1 {
            let group = if separate {
                "By account"
            } else {
                "Portfolio total"
            };
            format!("{group} · {count} snapshots to {}", date_text(end))
        } else {
            format!("Year-end {subject} · {first}–{last}")
        };
        Some(Self { rows, caption })
    }

    pub(crate) fn view(&self, height: f32) -> impl IntoElement + use<> {
        let caption = self.caption.clone();
        let rows = Rc::clone(&self.rows);
        column()
            .flex_1()
            .min_w_0()
            .items_center()
            .child(
                div()
                    .id("balance-assembly")
                    .role(Role::Image)
                    .aria_label(format!(
                        "{caption}. Panel height represents projected balance."
                    ))
                    .w_full()
                    .h(px(height))
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                for panel in panels(&rows, bounds) {
                                    panel.paint(window);
                                }
                            },
                        )
                        .size_full(),
                    ),
            )
            .child(label().child(caption))
    }
}

fn gradient(angle: f32, start: Rgba, end: Rgba) -> Background {
    linear_gradient(
        angle,
        linear_color_stop(start, 0.),
        linear_color_stop(end, 1.),
    )
}

type Vertex = Point<Pixels>;

fn face(window: &mut Window, vertices: &[Vertex], fill: Background) {
    let mut path = PathBuilder::fill();
    path.add_polygon(vertices, true);
    if let Ok(path) = path.build() {
        window.paint_path(path, fill);
    }
}

struct Panel {
    base: Vertex,
    depth: Vertex,
    thickness: Vertex,
    up: Vertex,
    light: Vertex,
    bevel: Vertex,
    tint: Rgba,
}

fn panels(rows: &[Row], bounds: Bounds<Pixels>) -> impl Iterator<Item = Panel> {
    let width = f32::from(bounds.size.width).min(f32::from(bounds.size.height) * 1.9);
    let height = f32::from(bounds.size.height).min(width * 0.86);
    let depth = point(px(-width * 0.37), px(height * 0.23));
    let span = point(px(width * 0.52), px(height * 0.215));
    let origin = bounds.center() + point(px(-width * 0.095), px(height * 0.42) - depth.y - span.y);
    let step = depth / rows.len() as f32;
    let pane = step * if rows.len() == 1 { 1. } else { 0.83 };
    let pitch = span / rows[0].heights.len() as f32;
    let thickness = pitch * -0.62;
    let clearance = px(height * 0.88) - depth.y - span.y + thickness.y;
    let rise = rows
        .iter()
        .flat_map(|row| row.heights.iter().enumerate())
        .filter(|(_, fraction)| **fraction > 0.)
        .map(|(i, fraction)| (clearance + pitch.y * (i + 1) as f32) / *fraction)
        .fold(px(height), Pixels::min);
    let rays = point(px(width * 0.064), px(height * 0.069));
    rows.iter().enumerate().flat_map(move |(lane, row)| {
        let start = origin + step * lane as f32;
        row.heights
            .iter()
            .enumerate()
            .filter(|(_, fraction)| **fraction > 0.)
            .map(move |(i, &fraction)| {
                let height = rise * fraction;
                Panel {
                    base: start + pitch * (i + 1) as f32,
                    depth: pane,
                    thickness,
                    up: point(px(0.), -height),
                    light: rays * fraction,
                    bevel: point(px(0.), px(width * 0.003).min(height)),
                    tint: rgb(row.color),
                }
            })
    })
}

impl Panel {
    fn paint(self, window: &mut Window) {
        let Self {
            base,
            depth,
            thickness,
            up,
            light,
            bevel,
            tint,
        } = self;
        let dark = tint.blend(rgba(0x00022ecc));
        let bright = tint.blend(rgba(0x82efff9a));
        let a = base;
        let b = base + depth;
        let c = b + thickness;
        let top = a + up;
        let near = b + up;
        let far = c + up;
        let back = top + thickness;
        face(
            window,
            &[a, b, b + light, a + light],
            gradient(145., dark.alpha(0.12), bright.alpha(0.)),
        );
        face(
            window,
            &[b, c, c + light, b + light],
            gradient(145., tint.alpha(0.35), tint.alpha(0.)),
        );
        face(
            window,
            &[a, b, c, a + thickness],
            gradient(90., dark.alpha(0.24), tint.alpha(0.88)),
        );
        face(
            window,
            &[top, near, b, a],
            gradient(166., bright.alpha(0.18), tint.alpha(0.74)),
        );
        face(
            window,
            &[a + up * 0.71, b + up * 0.43, b + up * 0.16, a + up * 0.54],
            gradient(169., rgba(0xffffff40), bright.alpha(0.)),
        );
        face(
            window,
            &[near, far, c, b],
            gradient(174., tint.alpha(0.9), dark.alpha(0.96)),
        );
        face(
            window,
            &[top, back, far, near],
            gradient(110., tint.alpha(0.84), bright.alpha(0.76)),
        );
        face(
            window,
            &[top, near, near + bevel, top + bevel],
            gradient(90., dark.alpha(0.9), bright.alpha(0.82)),
        );
        let rim = depth * (px(0.88) / -depth.x).min(0.04);
        face(
            window,
            &[near - rim, near, b, b - rim],
            gradient(180., rgba(0xf6ffffed), bright.alpha(0.5)),
        );
        face(
            window,
            &[top, back, back + rim, top + rim],
            rgba(0xe4ffffed).into(),
        );
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Bounds, point, px, size};
    use serde_json::json;

    use super::{Assembly, MAX_PANELS, MAX_ROWS, Projection, Row, panels};
    use crate::forecast::tests::{file, scenario};

    #[test]
    fn every_row_uses_the_same_scale_and_its_own_account_color() {
        let data = Projection::new(scenario(file()), None).unwrap();
        let assembly = Assembly::new(&data).unwrap();
        assert_eq!(assembly.rows.len(), 2);
        let peak = data.accounts[1].balances[3];
        for (row, holding) in assembly.rows.iter().zip(data.accounts.iter().rev()) {
            assert_eq!(row.color, holding.color(crate::design::Studio::Assembly));
            assert_eq!(
                row.heights,
                [1, 3].map(|i| (holding.balances[i] / peak) as f32)
            );
        }
        assert!(assembly.caption.contains("Mar 1, 2027"));
    }

    #[test]
    fn zero_accounts_and_zero_values_do_not_create_panels() {
        let mut raw = file();
        raw["accounts"][1]["balance"] = json!(0);
        let data = Projection::new(scenario(raw.clone()), Some("cash")).unwrap();
        assert!(Assembly::new(&data).is_none());
        raw["accounts"] = json!([]);
        let empty = Projection::new(scenario(raw), None).unwrap();
        assert!(Assembly::new(&empty).is_none());
    }

    #[test]
    fn large_plans_label_the_total_and_sample_both_ends() {
        for (count, end) in [(MAX_ROWS, "2058-01-01"), (MAX_ROWS + 1, "2059-01-01")] {
            let mut raw = file();
            let account = &raw["accounts"][2];
            let accounts = (0..count)
                .map(|i| {
                    let mut next = account.clone();
                    next["id"] = json!(format!("work-{i}"));
                    next
                })
                .collect::<Vec<_>>();
            raw["accounts"] = json!(accounts);
            raw["endDate"] = json!(end);
            let data = Projection::new(scenario(raw), None).unwrap();
            let assembly = Assembly::new(&data).unwrap();
            if count == MAX_ROWS {
                assert_eq!(assembly.rows.len(), MAX_ROWS);
                assert_eq!(assembly.caption, "Year-end balances by account · 2026–2057");
            } else {
                assert_eq!(assembly.rows.len(), 1);
                assert_eq!(
                    assembly.caption,
                    "Portfolio total · 32 snapshots to Jan 1, 2059"
                );
                let heights = &assembly.rows[0].heights;
                assert_eq!(heights.len(), MAX_PANELS);
                assert_eq!(
                    heights[0],
                    (data.baseline.balance(1) / data.baseline.closing()) as f32
                );
                assert_eq!(heights.last(), Some(&1.));
            }
        }
    }

    #[test]
    fn rising_and_falling_panels_and_shadows_fit_the_canvas() {
        for heights in [vec![1.], vec![0., 0.1, 1.], vec![1., 0.1, 0.]] {
            let rows = [Row { color: 0, heights }];
            for (w, h) in [(356., 146.), (512., 226.), (522., 376.)] {
                let bounds = Bounds::new(point(px(8.), px(16.)), size(px(w), px(h)));
                let panels = panels(&rows, bounds);
                let mut count = 0;
                for panel in panels {
                    count += 1;
                    for base in [panel.base, panel.base + panel.depth] {
                        for corner in [base, base + panel.thickness] {
                            assert!(bounds.contains(&(corner + panel.up)));
                            assert!(bounds.contains(&(corner + panel.light)));
                        }
                    }
                }
                assert_eq!(count, rows[0].heights.iter().filter(|&&h| h > 0.).count());
            }
        }
    }
}
