//! Gallery page: Toast.
//!
//! Toasts close themselves through [`poll`]: the gallery's `AppSpec` needs
//! `poll: Some(pages::toast::poll)` for their timers to run.

use notra_ui::{
    Button, ButtonVariant, Theme, Toast, ToastEvent, ToastKind, ToastRegion, ToastStack, toast_dismiss, toast_hover,
    toast_show, toast_tick,
};
use rune::{El, Tx, row};

use crate::frame::{page, section, stage};
use crate::{Scene, State};

/// What one toast shows.
#[derive(Clone)]
pub struct Note {
    pub kind: ToastKind,
    pub title: &'static str,
    pub description: Option<&'static str>,
    pub undo: bool,
}

#[derive(Default)]
pub struct Demo {
    pub stack: ToastStack<Note>,
    pub restored: u32,
}

const NOTES: [(&str, Note); 6] = [
    ("Default", Note { kind: ToastKind::Default, title: "Changelog saved as a draft", description: None, undo: false }),
    (
        "Success",
        Note {
            kind: ToastKind::Success,
            title: "Changelog published",
            description: Some("v2.4.0 is live on your changelog page."),
            undo: false,
        },
    ),
    (
        "Info",
        Note {
            kind: ToastKind::Info,
            title: "A new version is available",
            description: Some("Reload to get the latest editor."),
            undo: false,
        },
    ),
    (
        "Warning",
        Note {
            kind: ToastKind::Warning,
            title: "GitHub access expires in 3 days",
            description: Some("Reconnect to keep changelogs generating."),
            undo: false,
        },
    ),
    (
        "Error",
        Note {
            kind: ToastKind::Error,
            title: "The last sync failed",
            description: Some("Check your GitHub connection."),
            undo: false,
        },
    ),
    ("Loading", Note { kind: ToastKind::Loading, title: "Publishing changelog...", description: None, undo: false }),
];

const TRASHED: Note = Note { kind: ToastKind::Default, title: "Post moved to trash", description: None, undo: true };

fn seed(s: &mut State, notes: &[Note]) {
    s.page = "toast";
    for note in notes {
        let _ = s.toast.stack.step(ToastEvent::Shown { key: note.title.into(), options: note.clone(), secs: None, now: 0.0 });
    }
}

pub const SCENES: &[Scene] = &[
    ("toast_stack", |s| seed(s, &[NOTES[1].1.clone(), NOTES[3].1.clone(), NOTES[4].1.clone()])),
    ("toast_action", |s| seed(s, &[NOTES[5].1.clone(), TRASHED])),
    ("toast_expanded", |s| {
        seed(s, &[NOTES[1].1.clone(), NOTES[3].1.clone(), NOTES[4].1.clone()]);
        let _ = s.toast.stack.step(ToastEvent::PointerOver { now: 0.0 });
    }),
];

/// Closes the toasts whose time is up. Meant for `AppSpec::poll`, which runs it every frame.
#[allow(dead_code)] // until main.rs wires it
pub fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    toast_tick(&mut s.toast.stack, now, tx)
}

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let mut types = row().gap(12.0).center().flex_wrap();
    for (label, note) in NOTES {
        types = types.child(
            Button::new(label)
                .variant(ButtonVariant::Outline)
                .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                    // A loading toast stays until the work ends; the rest close after four seconds.
                    let secs = (note.kind != ToastKind::Loading).then_some(4.0);
                    toast_show(&mut s.toast.stack, note.title, note.clone(), secs, tx);
                })
                .build(t)
                .key(format!("show-{label}")),
        );
    }
    let action = row()
        .gap(12.0)
        .center()
        .child(
            Button::new("Move to trash")
                .variant(ButtonVariant::Outline)
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    toast_show(&mut s.toast.stack, TRASHED.title, TRASHED, Some(6.0), tx)
                })
                .build(t)
                .key("trash"),
        )
        .child(
            Button::new("Dismiss all")
                .variant(ButtonVariant::Ghost)
                .on_press_tx(|s: &mut State, tx: &mut Tx| toast_dismiss(&mut s.toast.stack, None, tx))
                .build(t)
                .key("dismiss-all"),
        );

    let mut region = ToastRegion::new().on_hover_change(|s: &mut State, over, tx| toast_hover(&mut s.toast.stack, over, tx));
    for entry in s.toast.stack.entries() {
        let id = entry.id;
        let note = &entry.options;
        let mut toast = Toast::new(format!("toast-{id}"), note.title)
            .kind(note.kind)
            .stacked_in(&s.toast.stack, id)
            .on_close(move |s: &mut State, tx: &mut Tx| toast_dismiss(&mut s.toast.stack, Some(id), tx));
        if let Some(d) = note.description {
            toast = toast.description(d);
        }
        if note.undo {
            toast = toast.action("Undo", move |s: &mut State, tx: &mut Tx| {
                s.toast.restored += 1;
                toast_dismiss(&mut s.toast.stack, Some(id), tx);
            });
        }
        region = region.toast(toast.build(t));
    }
    layer.push(region.build(t));

    page(t, "Sonner", "Toasts on the Depth surface of the buttons, with tinted status icons. The newest sits in front; put the pointer on the stack to open it.")
        .child(section(t, "Types").child(stage(t).center().child(types)))
        .child(section(t, "Actions").child(stage(t).center().child(action)))
}
