//! Gallery page: Dialog.

use notra_ui::{Button, ButtonVariant, Dialog, Field, Input, Theme};
use rune::{El, TextEdit, col, row, text};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub invite: bool,
    pub email: TextEdit,
    pub terms: bool,
    pub delete: bool,
    pub confirm: bool,
    pub deleted: bool,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { invite: false, email: TextEdit::new(""), terms: false, delete: false, confirm: false, deleted: false }
    }
}

pub const SCENES: &[Scene] = &[
    ("dialog_open", |s| {
        s.page = "dialog";
        s.dialog.invite = true;
    }),
    ("dialog_long", |s| {
        s.page = "dialog";
        s.dialog.terms = true;
    }),
    ("dialog_stacked", |s| {
        s.page = "dialog";
        s.dialog.delete = true;
        s.dialog.confirm = true;
    }),
];

const TERMS: &[&str] = &[
    "Notra drafts changelog entries, posts and release notes from the work your team ships. You review every draft before it is published.",
    "Connected repositories are read to find merged pull requests and tagged releases. Notra never writes to a repository.",
    "Drafts and published posts are stored in the region your workspace was created in, and are removed 30 days after you delete the workspace.",
    "You can export every post as Markdown at any time from Settings, and disconnect a repository without losing the posts written from it.",
    "Usage is counted in published posts per month. Drafts you discard are free.",
    "We send one email when a scheduled post is published and one if publishing fails. Both can be turned off per workspace.",
];

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let d = &s.dialog;

    Dialog::new("invite")
        .open(d.invite)
        .title("Invite a teammate")
        .description("They get an email with a link to join this workspace.")
        .body(
            Field::new(
                "Email",
                Input::new(&d.email)
                    .label("Email")
                    .placeholder("lena@acme.com")
                    .on_edit(|s: &mut State| &mut s.dialog.email)
                    .build(t),
            )
            .build(t),
        )
        .action(Button::new("Cancel").variant(ButtonVariant::Outline).on_press(|s: &mut State| s.dialog.invite = false).build(t))
        .action(Button::new("Send invite").on_press(|s: &mut State| s.dialog.invite = false).build(t).key("send-invite"))
        .on_close(|s: &mut State| s.dialog.invite = false)
        .build(t, layer);

    let mut terms = col().w_full().gap(12.0);
    for (i, p) in TERMS.iter().cycle().take(12).enumerate() {
        terms = terms.child(text(*p).key(format!("terms-{i}")).font(t.ty.sm).color(t.c.muted_foreground).wrap());
    }
    Dialog::new("terms")
        .open(d.terms)
        .title("Terms of use")
        .description("Read these before you connect a repository.")
        .scroll_body(true)
        .width(448.0)
        .body(terms)
        .action(Button::new("Decline").variant(ButtonVariant::Outline).on_press(|s: &mut State| s.dialog.terms = false).build(t))
        .action(Button::new("Accept").on_press(|s: &mut State| s.dialog.terms = false).build(t))
        .on_close(|s: &mut State| s.dialog.terms = false)
        .build(t, layer);

    Dialog::new("delete")
        .open(d.delete)
        .pushed_back(d.confirm)
        .title("Delete workspace")
        .description("Acme and its 42 posts will be removed for everyone. Published posts stay online until their links expire.")
        .action(Button::new("Cancel").variant(ButtonVariant::Outline).on_press(|s: &mut State| s.dialog.delete = false).build(t))
        .action(
            Button::new("Continue")
                .variant(ButtonVariant::Destructive)
                .on_press(|s: &mut State| s.dialog.confirm = true)
                .build(t)
                .key("delete-continue"),
        )
        .on_close(|s: &mut State| s.dialog.delete = false)
        .build(t, layer);
    Dialog::alert("confirm")
        .open(d.confirm)
        .in_front(true)
        .title("Are you sure?")
        .description("This can't be undone.")
        .action(Button::new("Back").variant(ButtonVariant::Outline).on_press(|s: &mut State| s.dialog.confirm = false).build(t))
        .action(
            Button::new("Delete workspace")
                .variant(ButtonVariant::Destructive)
                .on_press(|s: &mut State| {
                    s.dialog.confirm = false;
                    s.dialog.delete = false;
                    s.dialog.deleted = true;
                })
                .build(t)
                .key("delete-confirm"),
        )
        .on_close(|s: &mut State| s.dialog.confirm = false)
        .build(t, layer);

    let open = |label: &str, key: &str, f: fn(&mut State)| {
        Button::new(label).variant(ButtonVariant::Outline).on_press(f).build(t).key(key.to_owned())
    };
    page(t, "Dialog", "A modal in the dualtone frame, with a scrolling body and a stacked variant where a second step pushes the first one back.")
        .child(section(t, "Default").child(specimen(t, open("Invite a teammate", "open-invite", |s| s.dialog.invite = true))))
        .child(section(t, "Long content").child(specimen(t, open("Read the terms", "open-terms", |s| s.dialog.terms = true))))
        .child(section(t, "Stacked steps").child(specimen(
            t,
            row().gap(12.0).center().child(open("Delete workspace", "open-delete", |s| s.dialog.delete = true)).child(
                text(if d.deleted { "Workspace deleted." } else { "" }).font(t.ty.sm).color(t.c.muted_foreground),
            ),
        )))
}
