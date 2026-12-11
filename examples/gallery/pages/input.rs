//! Gallery page: Input.

use notra_ui::{Button, ButtonSize, ButtonVariant, Field, Input, InputSize, Theme};
use rune::{El, TextEdit, col, row};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub name: TextEdit,
    pub search: [TextEdit; 3],
    pub email: TextEdit,
    pub slug: TextEdit,
    pub locked: TextEdit,
}

impl Default for Demo {
    fn default() -> Self {
        Demo {
            name: TextEdit::new(""),
            search: [TextEdit::new(""), TextEdit::new(""), TextEdit::new("")],
            email: TextEdit::new("lena@acme"),
            slug: TextEdit::new("acme"),
            locked: TextEdit::new("Acme Inc."),
        }
    }
}

pub const SCENES: &[Scene] = &[("input_focused", |s| {
    s.page = "input";
    s.input.name = TextEdit::new("Acme");
    s.input.name.focused = true;
})];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.input;
    let overview = col().w(400.0).child(
        Field::new(
            "Workspace name",
            Input::new(&d.name)
                .placeholder("Acme Inc.")
                .label("Workspace name")
                .on_edit(|s: &mut State| &mut s.input.name)
                .build(t)
                .key("name"),
        )
        .description("Shown in the sidebar and on invoices.")
        .build(t),
    );

    let sizes = [(InputSize::Sm, ButtonSize::Sm), (InputSize::Default, ButtonSize::Default), (InputSize::Lg, ButtonSize::Lg)];
    let mut rows = col().w(400.0).gap(12.0);
    for (i, (input, button)) in sizes.into_iter().enumerate() {
        rows = rows.child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    col().grow(1.0).min_w(0.0).child(
                        Input::new(&d.search[i])
                            .size(input)
                            .placeholder("Search posts")
                            .on_edit(move |s: &mut State| &mut s.input.search[i])
                            .build(t),
                    ),
                )
                .child(Button::new("Search").variant(ButtonVariant::Outline).size(button).build(t)),
        );
    }

    let states = col()
        .w(400.0)
        .gap(20.0)
        .child(
            Field::new(
                "Email",
                Input::new(&d.email)
                    .label("Email")
                    .invalid(true)
                    .on_edit(|s: &mut State| &mut s.input.email)
                    .build(t),
            )
            .error("Enter a full address, like lena@acme.com.")
            .build(t),
        )
        .child(
            Field::new(
                "Slug",
                Input::new(&d.slug).label("Slug").read_only(true).on_edit(|s: &mut State| &mut s.input.slug).build(t),
            )
            .description("Read only: the slug is set when the workspace is created.")
            .build(t),
        )
        .child(
            Field::new("Legal name", Input::new(&d.locked).label("Legal name").disabled(true).build(t))
                .disabled(true)
                .build(t),
        );

    page(t, "Input", "A text field on a recessed surface that lines up with Button, and a Label to name it.")
        .child(section(t, "Overview").child(specimen(t, overview)))
        .child(section(t, "Sizes").child(specimen(t, rows)))
        .child(section(t, "States").child(specimen(t, states)))
}
