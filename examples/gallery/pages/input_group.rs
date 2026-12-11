//! Gallery page: Input Group.

use notra_ui::{ButtonVariant, Field, InputGroup, Theme, icons};
use rune::{El, TextEdit, Tx, col, row, spacer};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub search: TextEdit,
    pub site: TextEdit,
    pub key: TextEdit,
    pub password: TextEdit,
    pub show_password: bool,
    pub message: TextEdit,
    pub sent: u32,
}

impl Default for Demo {
    fn default() -> Self {
        Demo {
            search: TextEdit::new(""),
            site: TextEdit::new(""),
            key: TextEdit::new("ntr_live_4f9a2c81e7d3"),
            password: TextEdit::new("correct horse battery"),
            show_password: false,
            message: TextEdit::new(""),
            sent: 0,
        }
    }
}

pub const SCENES: &[Scene] = &[];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.input_group;
    let search = InputGroup::new(&d.search)
        .label("Search posts")
        .placeholder("Search posts")
        .leading_icon(&icons::SEARCH)
        .trailing_kbd("⌘K")
        .on_edit(|s: &mut State| &mut s.input_group.search)
        .build(t)
        .key("search");
    let site = Field::new(
        "Site address",
        InputGroup::new(&d.site)
            .label("Site address")
            .placeholder("acme")
            .leading_text("https://")
            .trailing_text(".usenotra.com")
            .on_edit(|s: &mut State| &mut s.input_group.site)
            .build(t),
    )
    .build(t);
    let key = Field::new(
        "API key",
        InputGroup::new(&d.key)
            .label("API key")
            .read_only(true)
            .on_edit(|s: &mut State| &mut s.input_group.key)
            .trailing(
                InputGroup::button("Copy")
                    .variant(ButtonVariant::Outline)
                    .icon(&icons::COPY)
                    .on_press_tx(|s: &mut State, tx: &mut Tx| tx.copy(s.input_group.key.text.clone()))
                    .build(t),
            )
            .build(t),
    )
    .build(t);
    let password = Field::new(
        "Password",
        InputGroup::new(&d.password)
            .label("Password")
            .secure(!d.show_password)
            .on_edit(|s: &mut State| &mut s.input_group.password)
            .trailing(
                InputGroup::icon_button(
                    if d.show_password { &icons::EYE_OFF } else { &icons::EYE },
                    if d.show_password { "Hide password" } else { "Show password" },
                )
                    .on_press(|s: &mut State| s.input_group.show_password = !s.input_group.show_password)
                    .build(t),
            )
            .build(t),
    )
    .build(t);
    let overview = col().w(400.0).gap(20.0).child(search).child(site).child(key).child(password);

    let send = |s: &mut State, _: &mut Tx| {
        if !s.input_group.message.text.trim().is_empty() {
            s.input_group.sent += 1;
            s.input_group.message.clear();
        }
    };
    let composer = col().w(400.0).child(
        InputGroup::area(&d.message)
            .label("Message")
            .placeholder("Ask anything")
            .on_edit(|s: &mut State| &mut s.input_group.message)
            .on_submit(send)
            .footer(
                row()
                    .w_full()
                    .center_y()
                    .child(InputGroup::icon_button(&icons::PAPERCLIP, "Attach a file").build(t))
                    .child(spacer())
                    .child(
                        InputGroup::icon_button(&icons::ARROW_UP, "Send")
                            .variant(ButtonVariant::Default)
                            .on_press_tx(send)
                            .build(t)
                            .key("send"),
                    ),
            )
            .build(t),
    );

    page(t, "Input Group", "An Input with icons, text, buttons or keycaps inside the field, and one focus ring around all of it.")
        .child(section(t, "Overview").child(specimen(t, overview)))
        .child(section(t, "With a textarea").child(specimen(t, composer)))
}
