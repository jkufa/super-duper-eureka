use gpui_kit::{
    Bounds, CursorStyle, Div, Entity, FocusHandle, FontWeight, PathBuilder, Window,
    base::{Slider, SliderIndicator, SliderTrack, TestSupportExt, slider::SliderState},
    canvas, div, fill, point,
    prelude::*,
    px, relative, rgb, size,
};
use retirement_core::date::CalendarDate;

use super::{Forecast, INK, MUTED, Projection, amount_text, column, date_text, label, row};
use crate::design::{FOCUS, LINE, PALE, SERIES};

const BLUE: u32 = SERIES[0];

#[derive(Clone, Copy)]
struct Scale {
    start: CalendarDate,
    end: CalendarDate,
}

impl Scale {
    fn steps(self) -> i16 {
        (self.end.year() - self.start.year()).max(1)
    }

    fn minimum(self) -> i16 {
        if self.start.year() == self.end.year() {
            0
        } else {
            self.start.year()
        }
    }

    fn mark(self, step: i16) -> String {
        if self.start.year() == self.end.year() {
            return date_text(if step == 0 { self.start } else { self.end });
        }
        format!("{:04}", self.start.year() + step)
    }

    fn ticks(self, selected: i16) -> Div {
        let steps = self.steps();
        let stride = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000]
            .into_iter()
            .find(|&n| steps <= 8 * n)
            .unwrap_or(2000);
        let margin = (steps + 11) / 12;
        let major = move |step: i16| {
            step == 0
                || step == steps
                || ((self.start.year() + step) % stride == 0
                    && step >= margin
                    && steps - step >= margin)
        };
        let marks = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let width = bounds.size.width;
                let top = bounds.top() + px(6.);
                let divisions = if steps <= 40 { 4 } else { 1 };
                let spacing = width / (f32::from(steps) * f32::from(divisions));
                let every = (px(4.) / spacing).ceil().max(1.) as i16;
                for tick in 0..=steps * divisions {
                    let (height, color) = if tick % divisions != 0 {
                        (8., MUTED)
                    } else if major(tick / divisions) {
                        (26., INK)
                    } else if tick % every == 0 {
                        (17., INK)
                    } else {
                        continue;
                    };
                    let x = bounds.left() + spacing * f32::from(tick);
                    window.paint_quad(fill(
                        Bounds::new(point(x, top), size(px(1.), px(height))),
                        rgb(color),
                    ));
                }
                let x = bounds.left() + width * (f32::from(selected) / f32::from(steps));
                window.paint_quad(fill(
                    Bounds::new(point(x - px(2.), top), size(px(4.), px(27.))),
                    rgb(BLUE),
                ));
                window.paint_quad(fill(
                    Bounds::new(point(x - px(5.), top - px(4.)), size(px(10.), px(6.))),
                    rgb(BLUE),
                ));
            },
        )
        .absolute()
        .inset_0()
        .size_full();
        div().relative().h(px(55.)).w_full().child(marks).children(
            (0..=steps).filter(|&index| major(index)).map(|index| {
                div()
                    .absolute()
                    .top(px(36.))
                    .line_height(px(16.))
                    .text_size(px(12.))
                    .font_family("Menlo")
                    .text_color(rgb(if index == selected { BLUE } else { INK }))
                    .map(|text| {
                        if index == 0 {
                            text.left_0()
                        } else if index == steps {
                            text.right_0()
                        } else {
                            text.left(relative(f32::from(index) / f32::from(steps)))
                                .ml(px(-24.))
                                .w(px(48.))
                                .text_center()
                        }
                    })
                    .child(self.mark(index))
            }),
        )
    }
}

fn chevrons(height: f32, progress: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let width = bounds.size.width;
            let half = (bounds.size.height / 2.).min(width / 3.);
            let count = ((width - half) / px(11.)).round().clamp(3., 24.) as usize;
            let pitch = (width - half) / count as f32;
            let center = bounds.center().y;
            for i in 0..count {
                let t = (i + 1) as f32 / count as f32;
                let thickness = pitch * (0.08 + 0.81 * t.powi(2));
                let x = bounds.left() + pitch * (i + 1) as f32;
                let mut path = PathBuilder::fill();
                path.move_to(point(x - thickness, center - half));
                path.line_to(point(x, center - half));
                path.line_to(point(x + half, center));
                path.line_to(point(x, center + half));
                path.line_to(point(x - thickness, center + half));
                path.line_to(point(x + half - thickness, center));
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(if t <= progress { BLUE } else { LINE }));
                }
            }
        },
    )
    .flex_1()
    .h(px(height))
}

fn numeral(year: i16, font_size: f32, color: u32) -> Div {
    row()
        .flex_none()
        .font_family("Helvetica Neue")
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(color))
        .text_size(px(font_size))
        .line_height(px(font_size))
        .child(format!("{year:04}"))
}

pub(crate) fn horizon(start: CalendarDate, end: CalendarDate, compact: bool) -> Div {
    let scale = Scale { start, end };
    let font_size = if compact { 116. } else { 152. };
    column()
        .child(
            row()
                .justify_between()
                .child(label().child(format!("Today   /   {}", date_text(start))))
                .child(label().child(format!("Plan end   /   {}", date_text(end)))),
        )
        .child(
            row()
                .gap(px(24.))
                .child(numeral(start.year(), font_size, INK))
                .child(chevrons(font_size * 0.7, 1.))
                .child(numeral(end.year(), font_size, BLUE)),
        )
        .child(scale.ticks(scale.steps()))
}

pub(super) struct Ruler {
    scale: Scale,
    slider: Entity<SliderState>,
    focus: FocusHandle,
}

impl Ruler {
    pub fn new(data: &Projection, cx: &mut Context<Forecast>) -> Self {
        let scale = Scale {
            start: data.scenario.today(),
            end: data.scenario.end_date(),
        };
        let min = f32::from(scale.minimum());
        let max = min + f32::from(scale.steps());
        let slider = cx.new(|_| {
            SliderState::new()
                .min(min)
                .max(max)
                .step(1.)
                .default_value(max)
        });
        Self {
            scale,
            slider,
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }

    fn selection(&self, step: i16, data: &Projection) -> (String, usize) {
        if step == 0 {
            (date_text(self.scale.start), 0)
        } else if step == self.scale.steps() {
            (date_text(self.scale.end), data.baseline.months.len())
        } else {
            let year = &data.years[step as usize];
            (format!("Jan 1, {}", year.year), year.months.start)
        }
    }

    pub fn render(&self, data: &Projection, window: &Window, cx: &Context<Forecast>) -> Div {
        let compact = crate::design::compact(window);
        let step = self.slider.read(cx).value().end() as i16 - self.scale.minimum();
        let (date, boundary) = self.selection(step, data);
        let balance = amount_text(data.baseline.balance(boundary));
        let year = self.scale.end.year().min(self.scale.start.year() + step);
        let font_size: f32 = if compact { 58. } else { 80. };
        let amount_size = font_size.min(font_size * 10. / balance.len() as f32);
        let hint = if self.scale.start.year() == self.scale.end.year() {
            "date"
        } else {
            "year"
        };
        let track = SliderTrack::new(&self.slider).w_full().child(
            SliderIndicator::new(&self.slider)
                .w_full()
                .hover(|style| style.bg(rgb(PALE)))
                .child(self.scale.ticks(step)),
        );
        let slider = Slider::new(&self.slider)
            .track_focus(&self.focus)
            .accessibility_label(format!("Forecast {hint}, {date}, {balance}"))
            .w_full()
            .cursor(CursorStyle::ResizeLeftRight)
            .when(
                self.focus.is_focused(window) && window.last_input_was_keyboard(),
                |view| view.bg(rgb(FOCUS)),
            )
            .child(track);
        column()
            .child(
                row()
                    .justify_between()
                    .child(
                        label()
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!("Projected balance on {date}")),
                    )
                    .child(label().child(if step == self.scale.steps() {
                        "Drag the ruler or use ← →".to_owned()
                    } else {
                        format!(
                            "Plan end   /   {}   /   {}",
                            date_text(self.scale.end),
                            amount_text(data.baseline.closing())
                        )
                    })),
            )
            .child(
                row()
                    .gap(px(if compact { 18. } else { 26. }))
                    .child(
                        div()
                            .id("forecast-total")
                            .role(gpui_kit::Role::Label)
                            .aria_label(format!("Projected balance on {date}, {balance}"))
                            .test_support()
                            .font_weight(FontWeight::MEDIUM)
                            .text_size(px(amount_size))
                            .line_height(px(font_size))
                            .child(balance),
                    )
                    .child(chevrons(
                        font_size * 0.72,
                        f32::from(step) / f32::from(self.scale.steps()),
                    ))
                    .child(numeral(year, font_size * 1.16, BLUE)),
            )
            .when(data.scenario.interest().variance() > 0., |line| {
                let range = range_text(data, boundary);
                line.child(
                    label()
                        .id("forecast-range")
                        .role(gpui_kit::Role::Label)
                        .aria_label(range.clone())
                        .child(range),
                )
            })
            .child(
                div()
                    .id("forecast-ruler")
                    .test_support()
                    .mt(px(if compact { 6. } else { 12. }))
                    .child(slider),
            )
    }
}

fn range_text(data: &Projection, boundary: usize) -> String {
    let variance = data.scenario.interest().variance() * 100.;
    let range = format!(
        "{} – {}",
        amount_text(data.lower.balance(boundary)),
        amount_text(data.higher.balance(boundary))
    );
    if !(0.0001..1e6).contains(&variance) {
        return format!("Projected range of {range}");
    }
    let points = if variance == 1. { "point" } else { "points" };
    let scale = format!("{variance:.4}");
    let shift = scale.trim_end_matches('0').trim_end_matches('.');
    format!("{range} if returns shift by ±{shift} percentage {points}")
}
