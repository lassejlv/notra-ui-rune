//! Gallery page: Switch.

use notra_ui::{Switch, SwitchSize, Theme};
use rune::{El, col, row};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub autopilot: bool,
    pub review: bool,
    pub small: bool,
    pub default: bool,
    pub invalid: bool,
    pub invalid_on: bool,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { autopilot: true, review: false, small: true, default: true, invalid: false, invalid_on: true }
    }
}

pub const SCENES: &[Scene] = &[("switch_flipped", |s| {
    s.page = "switch";
    s.switch.autopilot = false;
    s.switch.review = true;
    s.switch.small = false;
    s.switch.default = false;
})];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.switch;
    let settings = col()
        .w(464.0)
        .gap(20.0)
        .child(
            Switch::new(d.autopilot)
                .label("Autopilot")
                .description("Draft a changelog entry for every merged release.")
                .trailing()
                .on_toggle(|s: &mut State| s.switch.autopilot = !s.switch.autopilot)
                .build(t)
                .key("autopilot"),
        )
        .child(
            Switch::new(d.review)
                .label("Require review")
                .description("Hold drafts until someone on your team approves them.")
                .trailing()
                .on_toggle(|s: &mut State| s.switch.review = !s.switch.review)
                .build(t)
                .key("review"),
        );

    let sizes = row()
        .gap(32.0)
        .center()
        .child(
            Switch::new(d.small)
                .size(SwitchSize::Sm)
                .label("Small")
                .on_toggle(|s: &mut State| s.switch.small = !s.switch.small)
                .build(t)
                .key("small"),
        )
        .child(
            Switch::new(d.default)
                .label("Default")
                .on_toggle(|s: &mut State| s.switch.default = !s.switch.default)
                .build(t)
                .key("default"),
        );

    let states = col()
        .gap(16.0)
        .child(
            row()
                .gap(40.0)
                .child(col().w(124.0).child(Switch::new(false).label("Disabled").disabled(true).build(t)))
                .child(Switch::new(true).label("Disabled, on").disabled(true).build(t)),
        )
        .child(
            row()
                .gap(40.0)
                .child(
                    col().w(124.0).child(
                        Switch::new(d.invalid)
                            .label("Invalid")
                            .invalid(true)
                            .on_toggle(|s: &mut State| s.switch.invalid = !s.switch.invalid)
                            .build(t)
                            .key("invalid"),
                    ),
                )
                .child(
                    Switch::new(d.invalid_on)
                        .label("Invalid, on")
                        .invalid(true)
                        .on_toggle(|s: &mut State| s.switch.invalid_on = !s.switch.invalid_on)
                        .build(t)
                        .key("invalid-on"),
                ),
        );

    page(t, "Switch", "A recessed track that fills with the Depth surface of the primary button when on.")
        .child(section(t, "Settings").child(specimen(t, settings)))
        .child(section(t, "Sizes").child(specimen(t, sizes)))
        .child(section(t, "States").child(specimen(t, states)))
}
