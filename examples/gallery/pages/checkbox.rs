//! Gallery page: Checkbox.

use notra_ui::{Checkbox, CheckboxShape, Theme};
use rune::{El, col, row, rule};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

const CHANNELS: [&str; 4] = ["Changelog", "Blog", "LinkedIn", "X"];

pub struct Demo {
    pub digest: bool,
    pub mentions: bool,
    pub square: bool,
    pub round: bool,
    pub invalid: bool,
    pub channels: [bool; 4],
}

impl Default for Demo {
    fn default() -> Self {
        Demo {
            digest: true,
            mentions: false,
            square: true,
            round: true,
            invalid: false,
            channels: [true, true, false, false],
        }
    }
}

pub const SCENES: &[Scene] = &[
    ("checkbox_all", |s| {
        s.page = "checkbox";
        s.checkbox.channels = [true; 4];
        s.checkbox.mentions = true;
    }),
    ("checkbox_none", |s| {
        s.page = "checkbox";
        s.checkbox.channels = [false; 4];
        s.checkbox.digest = false;
    }),
];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.checkbox;
    let fields = col()
        .w(464.0)
        .gap(20.0)
        .child(
            Checkbox::new(d.digest)
                .label("Weekly digest")
                .description("A summary of every changelog published in the last 7 days.")
                .on_toggle(|s: &mut State| s.checkbox.digest = !s.checkbox.digest)
                .build(t)
                .key("digest"),
        )
        .child(
            Checkbox::new(d.mentions)
                .label("Mentions")
                .description("An email when someone mentions you in a draft.")
                .on_toggle(|s: &mut State| s.checkbox.mentions = !s.checkbox.mentions)
                .build(t)
                .key("mentions"),
        );

    let cell = |e: El| col().w(176.0).child(e);
    let shapes = col()
        .gap(16.0)
        .child(
            row()
                .child(cell(
                    Checkbox::new(d.square)
                        .label("Square")
                        .on_toggle(|s: &mut State| s.checkbox.square = !s.checkbox.square)
                        .build(t)
                        .key("square"),
                ))
                .child(
                    Checkbox::new(d.round)
                        .shape(CheckboxShape::Round)
                        .label("Round")
                        .on_toggle(|s: &mut State| s.checkbox.round = !s.checkbox.round)
                        .build(t)
                        .key("round"),
                ),
        )
        .child(
            row()
                .child(cell(Checkbox::new(false).label("Disabled").disabled(true).build(t)))
                .child(Checkbox::new(true).label("Disabled, checked").disabled(true).build(t)),
        )
        .child(
            row()
                .child(cell(
                    Checkbox::new(d.invalid)
                        .label("Invalid")
                        .invalid(true)
                        .on_toggle(|s: &mut State| s.checkbox.invalid = !s.checkbox.invalid)
                        .build(t)
                        .key("invalid"),
                ))
                .child(Checkbox::new(true).label("Invalid, checked").invalid(true).build(t)),
        );

    // The parent is checked when every channel is, and shows a dash when only some are.
    let on = d.channels.iter().filter(|c| **c).count();
    let mut select_all = col().w(272.0).gap(12.0).child(
        Checkbox::new(on == CHANNELS.len())
            .indeterminate(on > 0 && on < CHANNELS.len())
            .label("Publish to all channels")
            .on_toggle(|s: &mut State| {
                let all = s.checkbox.channels.iter().all(|c| *c);
                s.checkbox.channels = [!all; 4];
            })
            .build(t)
            .key("all"),
    );
    select_all = select_all.child(rule(1.0, t.c.border));
    for (i, name) in CHANNELS.into_iter().enumerate() {
        select_all = select_all.child(
            row().pl(24.0).child(
                Checkbox::new(d.channels[i])
                    .label(name)
                    .on_toggle(move |s: &mut State| s.checkbox.channels[i] = !s.checkbox.channels[i])
                    .build(t)
                    .key(format!("channel-{}", name.to_lowercase())),
            ),
        );
    }

    page(t, "Checkbox", "The Depth surface of the primary button, squircle corners and a check mark that draws in.")
        .child(section(t, "Fields").child(specimen(t, fields)))
        .child(section(t, "Shapes and states").child(specimen(t, shapes)))
        .child(section(t, "Select all").child(specimen(t, select_all)))
}
