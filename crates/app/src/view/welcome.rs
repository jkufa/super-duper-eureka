use super::*;
use gpui_kit::{PathBuilder, canvas, point};
use retirement_core::date::CalendarDate;

fn ribbon() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let width = bounds.size.width.as_f32();
            let span = (width - 360.).min(590.);
            let at =
                |x: f32, y: f32| bounds.origin + point(px(x), px(y * bounds.size.height.as_f32()));
            let rail = |t: f32| {
                let tail = 0.845 + 0.155 * t;
                let crest = 0.07 + 0.71 * t;
                let end = 0.96 - 0.86 * t;
                [
                    at(0., tail),
                    at(154., tail),
                    at(width - span * (0.79 - 0.16 * t), tail),
                    at(width - span * (0.81 - 0.23 * t), crest),
                    at(width - span * 0.51, crest),
                    at(width - span * 0.24, crest),
                    at(width - span * 0.34, end),
                    at(width, end),
                ]
            };
            for i in 0..26 {
                let a = rail(i as f32 / 26.);
                let b = rail((i as f32 + 0.68) / 26.);
                let mut path = PathBuilder::fill();
                path.move_to(a[0]);
                path.line_to(a[1]);
                path.cubic_bezier_to(a[4], a[2], a[3]);
                path.cubic_bezier_to(a[7], a[5], a[6]);
                path.line_to(b[7]);
                path.cubic_bezier_to(b[4], b[6], b[5]);
                path.cubic_bezier_to(b[1], b[3], b[2]);
                path.line_to(b[0]);
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(if i < 16 { VERMILION } else { INK }));
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

fn bars() -> Div {
    row()
        .absolute()
        .inset_0()
        .gap(px(4.))
        .items_end()
        .children((0..48).map(|step| {
            let height = 12. + 298. * (step as f32 / 47.).powi(6);
            col()
                .gap(px(0.))
                .flex_1()
                .h(px(height))
                .bg(rgb(0xe1edff))
                .child(div().h(px(3.)).bg(rgb(Studio::Index.color(0))))
                .child(div().h(gpui_kit::relative(0.25)).bg(rgb(0xb4d0ff)))
        }))
}

impl Planner {
    pub(super) fn welcome(&self, window: &Window, cx: &Context<Self>) -> Div {
        let compact = crate::design::compact(window);
        let end = CalendarDate::parse(&self.plan.end_date).filter(|end| *end > self.date);
        let connect = action("welcome-connect", "Connect Fidelity", cx)
            .on_click(cx.listener(|this, _, _, cx| this.browse(cx)));
        let manual = Button::new("welcome-manual")
            .icon(IconName::Plus)
            .label("Add manually")
            .on_click(cx.listener(|this, _, w, cx| this.edit(Edit::Account(None), w, cx)));

        let buttons = row().mt(px(10.)).child(connect).child(manual);
        let (size, height, width, description) = match self.studio {
            Studio::Index => (36., 44., 468., 408.),
            Studio::Contour => (45., 48., 326., 310.),
            Studio::Mosaic => (48., 50., 468., 408.),
            Studio::Type => (34., 40., 520., 490.),
            Studio::Timeline if compact => (32., 38., 560., 536.),
            Studio::Timeline => (42., 48., 560., 536.),
            Studio::Cadence => (42., 43., 398., 398.),
            Studio::Assembly if compact => (40., 44., 316., 316.),
            Studio::Assembly => (50., 54., 396., 370.),
        };
        let copy = match self.studio {
            Studio::Assembly => {
                "See how contributions and investment growth could change your savings by retirement."
            }
            Studio::Type | Studio::Contour => {
                "Add your accounts to see how contributions and investment growth could change your savings by retirement."
            }
            _ => {
                "See how contributions and investment growth could change your savings by retirement. Add accounts manually or import your balances from Fidelity."
            }
        };
        let intro = col()
            .min_w_0()
            .max_w(px(width))
            .gap(px(if compact { 10. } else { 14. }))
            .child(
                title()
                    .text_size(px(size))
                    .line_height(px(height))
                    .child("Start with your balances"),
            )
            .child(
                muted()
                    .when(self.studio == Studio::Contour, |text| {
                        text.text_color(rgb(PAPER))
                    })
                    .max_w(px(description))
                    .text_size(px(15.))
                    .line_height(px(23.))
                    .child(copy),
            )
            .child(buttons);
        let hero = match self.studio {
            Studio::Index => col()
                .relative()
                .h(px(358.))
                .child(bars())
                .child(intro.pt(px(58.))),
            Studio::Cadence => col()
                .relative()
                .h(px(358.))
                .child(ribbon())
                .child(intro.pt(px(32.))),
            Studio::Contour => col()
                .relative()
                .h(px(384.))
                .mt(px(20.))
                .overflow_hidden()
                .bg(rgb(crate::design::ULTRAMARINE))
                .child(crate::forecast::Contours::welcome().landscape())
                .child(intro.mt(px(32.)).ml(px(32.)).text_color(rgb(PAPER))),
            Studio::Mosaic => row()
                .justify_between()
                .gap(px(32.))
                .py(px(36.))
                .child(intro.flex_1())
                .child(
                    mosaic::poster()
                        .w(gpui_kit::relative(0.42))
                        .max_w(px(380.))
                        .aspect_ratio(1.),
                ),
            Studio::Type => col()
                .py(px(36.))
                .gap(px(26.))
                .when_some(end, |view, end| {
                    view.child(crate::design::figures::years(self.date.year(), end.year()))
                })
                .child(intro),
            Studio::Timeline => col()
                .gap(px(if compact { 22. } else { 40. }))
                .py(px(if compact { 20. } else { 36. }))
                .when_some(end, |view, end| {
                    view.child(crate::forecast::horizon(self.date, end, compact))
                })
                .child(intro),
            Studio::Assembly => row()
                .h(px(if compact { 382. } else { 456. }))
                .child(intro.w(px(width)))
                .when_some(self.example_art.as_ref(), |view, art| {
                    view.child(art.view(if compact { 284. } else { 376. }))
                }),
        }
        .border_b_1()
        .border_color(rgb(LINE));
        let sample = col()
            .flex_1()
            .child(label().text_size(px(16.)).child("Explore an example"))
            .child(muted().child(
                "Try a 401(k), a Roth IRA and a brokerage account without saving any changes.",
            ));
        let open = Button::new("example")
            .label("Open example")
            .on_click(cx.listener(|this, _, _, cx| this.demo(cx)));
        col()
            .gap(px(0.))
            .child(page_header().child(title().child("Portfolio")))
            .child(hero)
            .child(
                row()
                    .py(px(if compact { 18. } else { 30. }))
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .child(sample)
                    .child(open),
            )
            .child(
                row()
                    .pt(px(22.))
                    .text_color(rgb(MUTED))
                    .child(Icon::new(IconName::HardDrive).size(px(16.)))
                    .child(muted().child(
                        "Your plan stays on this Mac. Linking Fidelity is optional and read-only.",
                    )),
            )
    }
}
