//! Gallery page: Step Slider.

use notra_ui::{StepSlider, Theme, medium, tabular};
use rune::{El, col, row, text};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

const PROMPTS: [f32; 9] = [5.0, 10.0, 25.0, 50.0, 100.0, 150.0, 250.0, 500.0, 1000.0];
const SEATS: [f32; 5] = [1.0, 3.0, 5.0, 10.0, 25.0];

pub struct Demo {
    pub prompts: f32,
    pub seats: f32,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { prompts: 10.0, seats: 5.0 }
    }
}

pub const SCENES: &[Scene] = &[("step_slider_high", |s| {
    s.page = "step_slider";
    s.step_slider.prompts = 500.0;
    s.step_slider.seats = 25.0;
})];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.step_slider;
    let prompts = col()
        .w(574.0)
        .gap(20.0)
        .child(
            row()
                .w_full()
                .items_end()
                .justify_between()
                .child(text("Prompts").font(medium(t.ty.lg)).color(t.c.foreground))
                .child(
                    text(format!("{:.0}", d.prompts))
                        .key("prompts-value")
                        .font(tabular(rune::TextStyle::new(36.0, 400.0).lh(40.0)))
                        .color(t.c.foreground),
                ),
        )
        .child(
            StepSlider::new("prompts", &PROMPTS, d.prompts)
                .label("Prompts")
                .value_text(format!("{:.0} prompts", d.prompts))
                .on_change(|s: &mut State, v, _| s.step_slider.prompts = v)
                .build(t),
        );

    let seats = col().w(360.0).gap(12.0).child(
        StepSlider::new("seats", &SEATS, d.seats)
            .label("Seats")
            .format_label(|v| if v == 1.0 { "1 seat".to_owned() } else { format!("{v:.0} seats") })
            .on_change(|s: &mut State, v, _| s.step_slider.seats = v)
            .build(t),
    );

    let quiet = row()
        .gap(32.0)
        .center()
        .child(col().w(240.0).child(StepSlider::new("plain", &SEATS, 3.0).label("Without labels").hide_labels().build(t)))
        .child(col().w(240.0).child(StepSlider::new("off", &SEATS, 10.0).label("Disabled").disabled(true).build(t)));

    page(t, "Step Slider", "A slider that snaps to a fixed set of values. Every stop takes the same room on the track.")
        .child(section(t, "Prompts").child(specimen(t, prompts)))
        .child(section(t, "Custom labels").child(specimen(t, seats)))
        .child(section(t, "Without labels, and disabled").child(specimen(t, quiet)))
}
