use gpui_kit::{Bounds, Path, PathBuilder, Pixels, canvas, point, prelude::*, px, rgb, rgba};

use super::Projection;
use crate::design::PAPER;

const STEPS: usize = 52;
const COLUMNS: usize = 240;

#[derive(Clone, PartialEq)]
pub(crate) struct Contours {
    /// Heights of the lower, baseline and higher paths relative to their common peak.
    rows: [[f32; 3]; STEPS + 1],
}

impl Contours {
    pub(super) fn new(data: &Projection) -> Self {
        let bands = [&data.lower, &data.baseline, &data.higher];
        let months = data.baseline.months.len();
        let peak = bands
            .iter()
            .flat_map(|band| (0..=months).map(|i| band.balance(i)))
            .fold(0., f64::max);
        let rows = std::array::from_fn(|step| {
            let month = step * months;
            let index = month / STEPS;
            let weight = (month % STEPS) as f64 / STEPS as f64;
            bands.map(|band| {
                if peak == 0. {
                    return 0.;
                }
                let start = band.balance(index) / peak;
                let end = band.balance((index + 1).min(months)) / peak;
                (start + (end - start) * weight) as f32
            })
        });
        Self { rows }
    }

    pub(crate) fn welcome() -> Self {
        Self {
            rows: std::array::from_fn(|step| {
                let depth = step as f32 / STEPS as f32;
                [depth * 0.4, depth.powi(2) * 0.68, depth.powi(2)]
            }),
        }
    }

    pub(crate) fn landscape(self) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                if !window.content_mask().bounds.intersects(&bounds) {
                    return;
                }
                window.with_global_id("contours".into(), |id, window| {
                    window.with_element_state(id, |cache: Option<Drawing>, window| {
                        let drawing = cache
                            .filter(|draw| draw.bounds == bounds && draw.contours == self)
                            .unwrap_or_else(|| self.draw(bounds));
                        if let Some(ref path) = drawing.lines {
                            window.paint_path(path.clone(), rgb(PAPER));
                        }
                        if let Some(ref path) = drawing.mesh {
                            window.paint_path(path.clone(), rgba(0xffffff92));
                        }
                        ((), drawing)
                    });
                });
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }

    fn draw(self, bounds: Bounds<Pixels>) -> Drawing {
        let mut lines = PathBuilder::stroke(px(0.75));
        let mut mesh = PathBuilder::stroke(px(0.6));
        let mut skyline = [bounds.bottom(); COLUMNS + 1];
        let mut previous = [None; COLUMNS + 2];
        let surface: Vec<_> = self
            .rows
            .iter()
            .copied()
            .enumerate()
            .map(|(step, bands)| ridge_profile(step as f32 / STEPS as f32, bands))
            .collect();
        let peak = surface.iter().flatten().copied().fold(0.92, f32::max);
        let scale = bounds.size.height * (0.92 / peak);
        for (step, heights) in surface.iter().enumerate() {
            let mut visible = false;
            for (column, horizon) in skyline.iter_mut().enumerate() {
                let y = bounds.bottom() - scale * heights[column];
                if y < *horizon {
                    let x = column as f32 / COLUMNS as f32;
                    let vertex = point(bounds.left() + bounds.size.width * x, y);
                    if visible {
                        lines.line_to(vertex);
                    } else {
                        lines.move_to(vertex);
                    }
                    if (column + step).is_multiple_of(4)
                        && let Some(last) = previous[column + 1]
                    {
                        mesh.move_to(last);
                        mesh.line_to(vertex);
                    }
                    previous[column] = Some(vertex);
                    *horizon = y;
                    visible = true;
                } else {
                    previous[column] = None;
                    visible = false;
                }
            }
        }
        Drawing {
            contours: self,
            bounds,
            lines: lines.build().ok(),
            mesh: mesh.build().ok(),
        }
    }
}

fn ridge_profile(depth: f32, bands: [f32; 3]) -> [f32; COLUMNS + 1] {
    let [low, base, high] = bands.map(f32::sqrt);
    std::array::from_fn(|column| {
        let x = column as f32 / COLUMNS as f32;
        let ridge = |center: f32, width: f32| (-((x - center) / width).powi(2)).exp();
        let left = low * ridge(0.87 - 0.31 * depth, 0.09);
        let middle = high * ridge(1.18 - 0.50 * depth, 0.102 + 0.055 * (1. - depth));
        let right = base * ridge(0.57 + 0.48 * depth, 0.124);
        let elevation = 0.36 * left + 0.71 * middle + 0.76 * right;
        let edge = ((x - 0.16) / 0.44).clamp(0., 1.);
        let slope = edge * edge * (3. - 2. * edge);
        elevation + 0.48 * depth - 0.33 - 0.24 * (1. - slope)
    })
}

struct Drawing {
    contours: Contours,
    bounds: Bounds<Pixels>,
    lines: Option<Path>,
    mesh: Option<Path>,
}

#[cfg(test)]
mod tests {
    use super::super::tests::{file, scenario};
    use super::{Contours, Projection, STEPS};
    use serde_json::json;

    #[test]
    fn rows_interpolate_all_bands_on_one_scale() {
        let data = Projection::new(scenario(file()), None).unwrap();
        let contours = Contours::new(&data);
        let peak = data.higher.closing();
        for (index, band) in [&data.lower, &data.baseline, &data.higher]
            .into_iter()
            .enumerate()
        {
            assert_eq!(contours.rows[0][index], (band.opening / peak) as f32);
            assert_eq!(contours.rows[STEPS][index], (band.closing() / peak) as f32);
            let midpoint = (band.balance(1) + band.balance(2)) / 2.;
            assert_eq!(contours.rows[STEPS / 2][index], (midpoint / peak) as f32);
        }
    }

    #[test]
    fn declining_and_empty_accounts_have_finite_heights() {
        let mut raw = file();
        raw["accounts"][1]["annualRate"] = json!(-0.1);
        let data = Projection::new(scenario(raw.clone()), Some("cash")).unwrap();
        let contours = Contours::new(&data);
        assert_eq!(contours.rows[0], [1.; 3]);
        assert!(contours.rows[STEPS].iter().all(|height| *height < 1.));

        raw["accounts"][1]["balance"] = json!(0.);
        let empty = Projection::new(scenario(raw), Some("cash")).unwrap();
        assert_eq!(Contours::new(&empty).rows, [[0.; 3]; STEPS + 1]);
    }
}
