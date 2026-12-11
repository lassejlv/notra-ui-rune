//! Gallery page: Shimmer.

use notra_ui::{Button, ButtonSize, ButtonVariant, Shimmer, Theme, medium};
use rune::{El, col};

use crate::frame::{page, section, stage};
use crate::{Scene, State};

#[derive(Default)]
pub struct Demo {
    pub paused: bool,
}

pub const SCENES: &[Scene] = &[("shimmer_paused", |s| {
    s.page = "shimmer";
    s.shimmer.paused = true;
})];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let paused = s.shimmer.paused;
    let lines = col()
        .gap(12.0)
        .child(Shimmer::new("Thinking...").paused(paused).build(t).key("thinking"))
        .child(Shimmer::new("Searching the web").paused(paused).build(t).key("searching"));
    let more = col()
        .gap(12.0)
        .items_start()
        .child(Shimmer::new("Go").paused(paused).build(t).key("short"))
        .child(
            Shimmer::new("Reading 14 sources and drafting this week's changelog")
                .paused(paused)
                .duration(2.4)
                .build(t)
                .key("long"),
        )
        .child(
            Shimmer::new("Generating")
                .font(medium(t.ty.lg))
                .color(t.c.subtle_foreground)
                .spread(3.0)
                .paused(paused)
                .build(t)
                .key("large"),
        );
    let toggle = Button::new(if paused { "Resume" } else { "Pause" })
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Sm)
        .on_press(|s: &mut State| s.shimmer.paused = !s.shimmer.paused)
        .build(t)
        .key("toggle");

    page(t, "Shimmer", "A light sweep across text for thinking and loading states.")
        .child(section(t, "Overview").child(stage(t).center().child(lines)))
        .child(section(t, "Short, long and large").child(stage(t).center().child(more)))
        .child(section(t, "Paused").child(stage(t).center().child(toggle)))
}
