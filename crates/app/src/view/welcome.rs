use super::*;

fn index_hero(intro: Div) -> Div {
    let illustration = row()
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
                .child(div().h(px(3.)).bg(rgb(Design::Index.color(0))))
                .child(div().h(gpui_kit::relative(0.25)).bg(rgb(0xb4d0ff)))
        }));

    col()
        .relative()
        .h(px(358.))
        .child(illustration)
        .child(intro.pt(px(58.)))
}

impl Planner {
    pub(super) fn welcome(&self, window: &Window, cx: &Context<Self>) -> Div {
        let compact = self.design == Design::Mosaic && crate::design::compact(window);
        let (font, line, gap) = match self.design {
            Design::Index => (36., 44., 12.),
            Design::Mosaic => (48., 50., 10.),
        };
        let connect = action(
            "welcome-connect",
            if self.suggestions().next().is_some() {
                "Review accounts"
            } else {
                "Connect Fidelity"
            },
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| this.browse(cx)));
        let manual = Button::new("welcome-manual")
            .icon(IconName::Plus)
            .label("Add manually")
            .on_click(cx.listener(|this, _, w, cx| this.edit(Edit::Account(None), w, cx)));

        let buttons = row().mt(px(gap)).child(connect).child(manual);
        let copy = "See how contributions and investment growth could change your savings by retirement. Add accounts manually or import your balances from Fidelity.";
        let intro = col()
            .min_w_0()
            .max_w(px(468.))
            .gap(px(if compact { 10. } else { 14. }))
            .child(
                title()
                    .text_size(px(font))
                    .line_height(px(line))
                    .child("Start with your balances"),
            )
            .child(
                muted()
                    .max_w(px(408.))
                    .text_size(px(15.))
                    .line_height(px(23.))
                    .child(copy),
            )
            .child(buttons);
        let hero = match self.design {
            Design::Index => index_hero(intro),
            Design::Mosaic => row()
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
