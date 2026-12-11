//! Gallery page: Textarea.

use notra_ui::{Field, Textarea, Theme};
use rune::{El, TextEdit, col};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub notes: TextEdit,
    pub empty: TextEdit,
    pub invalid: TextEdit,
    pub disabled: TextEdit,
}

impl Default for Demo {
    fn default() -> Self {
        Demo {
            notes: TextEdit::new(
                "Scheduled posts publish in your time zone.\nThe editor keeps your place across tabs.\nImage uploads are twice as fast.",
            ),
            empty: TextEdit::new(""),
            invalid: TextEdit::new("Fixes"),
            disabled: TextEdit::new("Drafted by the release agent."),
        }
    }
}

pub const SCENES: &[Scene] = &[];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.textarea;
    let overview = col().w(400.0).child(
        Field::new(
            "Release notes",
            Textarea::new(&d.notes).label("Release notes").on_edit(|s: &mut State| &mut s.textarea.notes).build(t).key("notes"),
        )
        .build(t),
    );
    let states = col()
        .w(400.0)
        .gap(20.0)
        .child(
            Field::new(
                "Summary",
                Textarea::new(&d.empty)
                    .label("Summary")
                    .placeholder("What changed in this release?")
                    .on_edit(|s: &mut State| &mut s.textarea.empty)
                    .build(t),
            )
            .build(t),
        )
        .child(
            Field::new(
                "Changelog entry",
                Textarea::new(&d.invalid)
                    .label("Changelog entry")
                    .invalid(true)
                    .on_edit(|s: &mut State| &mut s.textarea.invalid)
                    .build(t),
            )
            .error("Write at least one full sentence.")
            .build(t),
        )
        .child(
            Field::new("Agent draft", Textarea::new(&d.disabled).label("Agent draft").disabled(true).build(t))
                .disabled(true)
                .build(t),
        );
    page(t, "Textarea", "A multi-line field on the Input surface that grows with its content.")
        .child(section(t, "Overview").child(specimen(t, overview)))
        .child(section(t, "States").child(specimen(t, states)))
}
