use gpui_kit::component::switch::Switch;

use super::*;
use crate::amounts::Amounts;

impl Planner {
    pub(super) fn settings(
        &self,
        focus: &gpui_kit::FocusHandle,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let explanation = "Hides dollar amounts so you can show the app to other people. Names, percentages, dates and chart shapes stay visible.";
        card()
            .id("settings-panel")
            .test_support()
            .role(gpui_kit::Role::Dialog)
            .aria_label("Settings")
            .a11y_synthetic_children(|tree| tree.parent_node().set_modal())
            .occlude()
            .w(px(436.))
            .on_key_down(cx.listener(|this, event: &gpui_kit::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    this.dismiss(cx);
                    cx.stop_propagation();
                }
            }))
            .child(label().text_size(px(18.)).child("Settings"))
            .child(
                row()
                    .justify_between()
                    .child(label().child("Obfuscate mode"))
                    .child(
                        Switch::new("obfuscate")
                            .accessibility_label(format!("Obfuscate mode. {explanation}"))
                            .color(rgb(ACCENT))
                            .checked(Amounts::of(cx) == Amounts::Hidden)
                            .on_change(cx.listener(|this, hide: &bool, _, cx| {
                                this.set_amounts(
                                    if *hide {
                                        Amounts::Hidden
                                    } else {
                                        Amounts::Shown
                                    },
                                    cx,
                                )
                            })),
                    ),
            )
            .child(muted().child(explanation))
            .children(
                self.settings_error
                    .iter()
                    .map(|error| notice("settings-error", error.to_owned())),
            )
            .child(
                row().justify_end().child(
                    Button::new("settings-done")
                        .label("Done")
                        .on_click(cx.listener(|this, _, _, cx| this.dismiss(cx))),
                ),
            )
            .focus_trap("settings-panel", focus)
    }
}
