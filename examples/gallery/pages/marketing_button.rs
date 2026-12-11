//! Gallery page: Marketing Button.

use notra_ui::{MarketingButton, MarketingButtonSize, MarketingButtonVariant, Theme, icons};
use rune::{El, row};

use crate::frame::{page, section, stage};
use crate::{Scene, State};

#[derive(Default)]
pub struct Demo {
    pub presses: u32,
    pub loading: bool,
}

pub const SCENES: &[Scene] = &[("marketing_button_loading", |s| {
    s.page = "marketing_button";
    s.marketing_button.loading = true;
})];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let press = |s: &mut State| s.marketing_button.presses += 1;
    let pair = row()
        .gap(24.0)
        .center()
        .child(MarketingButton::new("Start for free").trailing_icon(&icons::ARROW_RIGHT).on_press(press).build(t))
        .child(MarketingButton::new("Book a call").variant(MarketingButtonVariant::Light).on_press(press).build(t));

    let primary = row()
        .gap(28.0)
        .center()
        .child(MarketingButton::new("Small").size(MarketingButtonSize::Sm).on_press(press).build(t))
        .child(MarketingButton::new("Start for free").on_press(press).build(t))
        .child(MarketingButton::new("Large").size(MarketingButtonSize::Lg).on_press(press).build(t))
        .child(MarketingButton::new("No halo").variant(MarketingButtonVariant::Flat).on_press(press).build(t));

    let secondary = row()
        .gap(24.0)
        .center()
        .child(
            MarketingButton::new("Small")
                .variant(MarketingButtonVariant::Light)
                .size(MarketingButtonSize::Sm)
                .on_press(press)
                .build(t),
        )
        .child(MarketingButton::new("Book a call").variant(MarketingButtonVariant::Light).on_press(press).build(t))
        .child(
            MarketingButton::new("Disabled").variant(MarketingButtonVariant::Light).disabled(true).on_press(press).build(t),
        );

    let loading = row()
        .gap(24.0)
        .center()
        .child(
            MarketingButton::new("Create workspace")
                .loading(s.marketing_button.loading)
                .on_press(|s: &mut State| s.marketing_button.loading = true)
                .build(t)
                .key("create"),
        )
        .child(
            MarketingButton::new(if s.marketing_button.loading { "Reset" } else { "Book a call" })
                .variant(MarketingButtonVariant::Light)
                .on_press(|s: &mut State| s.marketing_button.loading = false)
                .build(t)
                .key("reset"),
        );

    let link = MarketingButton::new("Read the docs")
        .variant(MarketingButtonVariant::Light)
        .trailing_icon(&icons::ARROW_UP_RIGHT)
        .href("https://ui.usenotra.com")
        .build(t)
        .key("docs");

    page(t, "Marketing Button", "The gradient marketing buttons from the Notra landing page.")
        .child(section(t, "Overview").child(stage(t).center().py(32.0).child(pair)))
        .child(section(t, "Primary").child(stage(t).center().py(32.0).child(primary)))
        .child(section(t, "Secondary").child(stage(t).center().child(secondary)))
        .child(section(t, "Loading").child(stage(t).center().py(32.0).child(loading)))
        .child(section(t, "As a link").child(stage(t).center().child(link)))
}
