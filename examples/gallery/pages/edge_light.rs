//! Gallery page: Edge Light.

use notra_ui::{Button, ButtonSize, ButtonVariant, EdgeLight, Shimmer, Theme};
use rune::{El, col, text};

use crate::frame::{page, section, stage};
use crate::{Scene, State};

pub struct Demo {
    pub working: bool,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { working: true }
    }
}

pub const SCENES: &[Scene] = &[("edge_light_idle", |s| {
    s.page = "edge_light";
    s.edge_light.working = false;
})];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let working = s.edge_light.working;
    let line = if working {
        Shimmer::new("Writing this week's changelog...").build(t)
    } else {
        text("Ask Notra to write this week's changelog").font(t.ty.sm).color(t.c.muted_foreground)
    };
    let card = t
        .lifted(col().key("card").w_full().max_w(528.0).h(96.0).px(13.0).py(11.0).radius(10.0).fill(t.c.card))
        .border(1.0, t.c.panel_border)
        .child(EdgeLight::new(working).radius(10.0).fill(t.c.card).build(t))
        .child(line);
    let toggle = Button::new(if working { "Stop" } else { "Start" })
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Sm)
        .on_press(|s: &mut State| s.edge_light.working = !s.edge_light.working)
        .build(t)
        .key("toggle");

    page(t, "Edge Light", "A soft light sweeping around a surface's border while work is in progress.").child(
        section(t, "Overview")
            .child(stage(t).center().child(col().w_full().max_w(528.0).gap(12.0).items_start().child(card).child(toggle))),
    )
}
