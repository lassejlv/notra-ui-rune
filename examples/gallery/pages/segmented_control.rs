//! Gallery page: Segmented Control.

use notra_ui::{SegmentedControl, SegmentedControlSize, Theme};
use rune::{El, row};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub audience: String,
    pub billing: String,
    pub view: String,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { audience: "brands".into(), billing: "monthly".into(), view: "board".into() }
    }
}

pub const SCENES: &[Scene] = &[("segmented_control_other", |s| {
    s.page = "segmented_control";
    s.segmented_control.audience = "agencies".into();
    s.segmented_control.billing = "yearly".into();
    s.segmented_control.view = "timeline".into();
})];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.segmented_control;
    let controls = row()
        .gap(16.0)
        .center()
        .flex_wrap()
        .child(
            SegmentedControl::new("audience")
                .label("Audience")
                .option("brands", "For brands")
                .option("agencies", "For agencies")
                .selected(&d.audience)
                .on_select(|s: &mut State, id| s.segmented_control.audience = id.to_owned())
                .build(t),
        )
        .child(
            SegmentedControl::new("billing")
                .label("Billing period")
                .option("monthly", "Monthly")
                .option("yearly", "Yearly")
                .selected(&d.billing)
                .on_select(|s: &mut State, id| s.segmented_control.billing = id.to_owned())
                .build(t),
        );

    let small = row()
        .gap(16.0)
        .center()
        .child(
            SegmentedControl::new("view")
                .label("View")
                .size(SegmentedControlSize::Sm)
                .option("list", "List")
                .option("board", "Board")
                .option("timeline", "Timeline")
                .selected(&d.view)
                .on_select(|s: &mut State, id| s.segmented_control.view = id.to_owned())
                .build(t),
        )
        .child(
            SegmentedControl::new("locked")
                .label("Locked")
                .size(SegmentedControlSize::Sm)
                .option("on", "On")
                .option("off", "Off")
                .selected("on")
                .disabled(true)
                .build(t),
        );

    page(t, "Segmented Control", "A pill-shaped switch between a few options, with a thumb that slides to the active one.")
        .child(section(t, "Options").child(specimen(t, controls)))
        .child(section(t, "Small and disabled").child(specimen(t, small)))
}
