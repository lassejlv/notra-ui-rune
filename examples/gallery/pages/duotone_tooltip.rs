//! Gallery page: Duotone Tooltip.

use notra_ui::{Button, ButtonVariant, DuotoneTooltip, Theme, TooltipSide, medium, tabular};
use rune::{El, col, row, spacer, text};

use crate::frame::{caption, page, section, stage};
use crate::{Scene, State};

#[derive(Default)]
pub struct Demo {
    /// Hold the tooltips open, for renders.
    pub show: bool,
}

pub const SCENES: &[Scene] = &[("duotone_tooltip_open", |s| {
    s.page = "duotone_tooltip";
    s.duotone_tooltip.show = true;
})];

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let show = s.duotone_tooltip.show;
    let button = |label: &str| Button::new(label).variant(ButtonVariant::Outline).build(t);

    let mut summary = DuotoneTooltip::new("summary", "Weekly summary")
        .aside("Last 7 days")
        .text("Visits grew 18% compared to the previous week, led by returning readers.")
        .trigger(button("Hover me"));
    if show {
        summary = summary.open(true);
    }

    let theme = *t;
    let mut sources = DuotoneTooltip::new("sources", "Top sources")
        .aside("3 of 12")
        .side(TooltipSide::Top)
        .width(240.0)
        .content(move || {
            let t = &theme;
            let mut list = col().w_full().gap(6.0);
            for (name, visits) in [("Search", "4,210"), ("Direct", "2,876"), ("Newsletter", "1,034")] {
                list = list.child(
                    row()
                        .w_full()
                        .center_y()
                        .child(text(name).font(t.ty.xs).color(t.c.foreground))
                        .child(spacer())
                        .child(text(visits).font(tabular(medium(t.ty.xs))).color(t.c.muted_foreground)),
                );
            }
            list
        })
        .trigger(button("With your own content"));
    if show {
        sources = sources.open(true);
    }

    page(t, "Duotone Tooltip", "A tooltip with a shell header and a 2-point rim around the content card.")
        .child(
            section(t, "Tooltip")
                .child(stage(t).min_h(240.0).justify_center().child(summary.build(t, layer)))
                .child(caption(t, "Hover or focus the button. The header holds a title and an optional aside.")),
        )
        .child(
            section(t, "Custom content")
                .child(stage(t).min_h(240.0).justify_center().items_end().child(sources.build(t, layer))),
        )
}
