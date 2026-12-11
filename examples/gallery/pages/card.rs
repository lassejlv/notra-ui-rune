//! Gallery page: Card.

use notra_ui::{Button, ButtonSize, ButtonVariant, Card, CardModule, CardModuleVariant, Theme, card_empty, card_row, icons, medium};
use rune::{El, col, row, text};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

#[derive(Default)]
pub struct Demo {
    pub danish: bool,
    pub manage_presses: u32,
}

pub const SCENES: &[Scene] = &[];

/// A quiet count pill, as the dashboard shows beside a heading.
fn pill(t: &Theme, label: &str) -> El {
    row().h(20.0).px(9.0).center().radius(10.0).fill(t.c.muted).child(
        text(label.to_owned()).font(medium(t.ty.xs)).color(t.c.foreground),
    )
}

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let c = &t.c;
    let language = Card::new("Language")
        .child(
            row()
                .w_full()
                .gap(16.0)
                .center_y()
                .justify_between()
                .child(
                    col()
                        .gap(4.0)
                        .min_w(0.0)
                        .child(text("Dashboard language").font(medium(t.ty.sm)).color(c.foreground))
                        .child(
                            text("Used for menus, emails and generated content.").font(t.ty.xs).color(c.muted_foreground),
                        ),
                )
                .child(
                    Button::new(if s.card.danish { "Dansk" } else { "English" })
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_press(|s: &mut State| s.card.danish = !s.card.danish)
                        .build(t)
                        .key("language"),
                ),
        )
        .build(t);

    let github = Card::new("GitHub")
        .icon(&icons::GIT_BRANCH)
        .action(pill(t, "2 repositories"))
        .child(
            text("Notra reads merged pull requests and drafts changelog entries from them.")
                .font(t.ty.sm)
                .color(c.muted_foreground)
                .wrap(),
        )
        .footer(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(text("Synced 2 hours ago").font(t.ty.xs).color(c.muted_foreground))
                .child(
                    Button::new("Manage")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_press(|s: &mut State| s.card.manage_presses += 1)
                        .build(t)
                        .key("manage"),
                ),
        )
        .build(t);

    let rates = [("ChatGPT", "64%"), ("Claude", "58%"), ("Gemini", "41%"), ("Perplexity", "37%")];
    let mut list = col().w_full();
    for (i, (name, rate)) in rates.iter().enumerate() {
        list = list.child(card_row(t, *name, *rate, i + 1 == rates.len()));
    }
    let mention = CardModule::new("Mention rate")
        .hint("How often an answer names your brand.")
        .readout("Last 7 days")
        .min_height(160.0)
        .child(list)
        .build(t);
    let conversations =
        CardModule::new("Conversations").min_height(160.0).child(card_empty(t, "Collecting answers", true)).build(t);

    let panel = CardModule::new("Share of voice")
        .variant(CardModuleVariant::Panel)
        .description("Your mentions against the three competitors you track.")
        .readout("This month")
        .child(card_row(t, "Notra", "38%", false))
        .child(card_row(t, "Competitors", "62%", true))
        .build(t);
    let flat = CardModule::new("Citations")
        .variant(CardModuleVariant::Flat)
        .readout("412 total")
        .child(card_row(t, "Docs", "291", false))
        .child(card_row(t, "Blog", "121", true))
        .build(t);

    page(t, "Card", "A title card for settings and integrations, and a module card for charts and lists, in the dualtone frame.")
        .child(section(t, "Title card").child(specimen(t, col().w(576.0).gap(16.0).child(language).child(github))))
        .child(
            section(t, "Module card").child(specimen(
                t,
                row().w_full().gap(12.0).child(col().grow(1.0).min_w(0.0).child(mention)).child(col().grow(1.0).min_w(0.0).child(conversations)),
            )),
        )
        .child(
            section(t, "Panel and flat").child(specimen(
                t,
                row().w_full().gap(12.0).items_start().child(col().grow(1.0).min_w(0.0).child(panel)).child(col().grow(1.0).min_w(0.0).child(flat)),
            )),
        )
}
