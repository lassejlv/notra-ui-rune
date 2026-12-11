//! Gallery page: Alert.

use notra_ui::{Alert, AlertVariant, Button, ButtonSize, ButtonVariant, Theme};
use rune::{El, col};

use crate::frame::{page, section, stage};
use crate::{Scene, State};

#[derive(Default)]
pub struct Demo {
    pub reconnected: bool,
}

pub const SCENES: &[Scene] = &[];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let list = || col().w_full().max_w(528.0).gap(12.0);
    let variants = list()
        .child(Alert::new("Drafts are saved to this browser until you publish.").build(t))
        .child(
            Alert::new("Some fields are empty. Add your tax number, tax office and job title in Settings \u{2192} Company.")
                .variant(AlertVariant::Info)
                .build(t),
        )
        .child(Alert::new("Your domain is verified and serving.").variant(AlertVariant::Success).build(t))
        .child(Alert::new("9 of 10 seats are in use.").variant(AlertVariant::Warning).build(t))
        .child(
            Alert::new("The last sync failed. Check your GitHub connection.").variant(AlertVariant::Destructive).build(t),
        );

    let expiring = if s.alert.reconnected {
        Alert::titled("GitHub is connected", "Changelogs keep generating from new releases.").variant(AlertVariant::Success)
    } else {
        Alert::titled("GitHub access expires in 3 days", "Reconnect to keep changelogs generating from new releases.")
            .variant(AlertVariant::Warning)
    };
    let details = list()
        .child(
            expiring
                .action(
                    Button::new(if s.alert.reconnected { "Disconnect" } else { "Reconnect" })
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .on_press(|s: &mut State| s.alert.reconnected = !s.alert.reconnected)
                        .build(t)
                        .key("reconnect"),
                )
                .build(t)
                .key("expiring"),
        )
        .child(
            Alert::titled(
                "Figures are estimates",
                "Line numbers follow the 2026 tax forms. This overview doesn't replace advice from a tax adviser.",
            )
            .variant(AlertVariant::Info)
            .build(t),
        );

    page(t, "Alert", "An inline message on a quiet card with the tinted status icon of the toasts.")
        .child(section(t, "Variants").child(stage(t).center().child(variants)))
        .child(section(t, "Title, description and action").child(stage(t).center().child(details)))
}
