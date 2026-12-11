//! Gallery page: Label.

use notra_ui::{Field, Input, Label, Theme, icons};
use rune::{El, TextEdit, col};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub email: TextEdit,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { email: TextEdit::new("") }
    }
}

pub const SCENES: &[Scene] = &[];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let labels = col()
        .gap(16.0)
        .child(Label::new("Site address").build(t))
        .child(Label::new("Billing email").icon(&icons::MAIL).build(t))
        .child(Label::new("Legal name").disabled(true).build(t));
    let field = col().w(400.0).child(
        Field::new(
            "Billing email",
            Input::new(&s.label.email)
                .label("Billing email")
                .placeholder("billing@acme.com")
                .on_edit(|s: &mut State| &mut s.label.email)
                .build(t),
        )
        .description("Receipts are sent here.")
        .build(t),
    );
    page(t, "Label", "The name above a field. Field stacks a label, a control and a line of help.")
        .child(section(t, "Labels").child(specimen(t, labels)))
        .child(section(t, "In a field").child(specimen(t, field)))
}
