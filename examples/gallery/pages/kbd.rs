//! Gallery page: Kbd.

use notra_ui::{Button, Kbd, KbdSize, KbdTone, Theme};
use rune::{El, col, row, text};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

#[derive(Default)]
pub struct Demo {}

pub const SCENES: &[Scene] = &[];

pub fn view(_s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let big = ["⌘K", "⇧⌘P", "⌥⇧⌘S", "⌃C", "↵", "⌫", "⇥"];
    let small = ["⌘K", "Ctrl K", "Esc", "↑", "↓", "←", "→", "F12"];
    let mut top = row().gap(12.0).center();
    for k in big {
        top = top.child(Kbd::new(k).size(KbdSize::Xl).build(t));
    }
    let mut mid = row().gap(10.0).center();
    for k in small {
        mid = mid.child(Kbd::new(k).size(KbdSize::Lg).build(t));
    }
    let mut low = row().gap(8.0).center();
    for k in small {
        low = low.child(Kbd::new(k).build(t));
    }
    let overview = col().gap(16.0).center().child(top).child(mid).child(low);

    let hint = row()
        .gap(6.0)
        .center()
        .child(text("Press").font(t.ty.sm).color(t.c.muted_foreground))
        .child(Kbd::new("⌘K").build(t))
        .child(text("to search, or").font(t.ty.sm).color(t.c.muted_foreground))
        .child(Kbd::new("Esc").build(t))
        .child(text("to close.").font(t.ty.sm).color(t.c.muted_foreground));
    let on_surfaces = row()
        .gap(16.0)
        .center()
        .child(
            row()
                .gap(8.0)
                .center()
                .h(32.0)
                .px(12.0)
                .radius(8.0)
                .fill(t.c.primary)
                .child(text("Send").font(notra_ui::medium(t.ty.sm)).color(t.c.primary_foreground))
                .child(Kbd::new("⌘↵").tone(KbdTone::OnPrimary).build(t)),
        )
        .child(
            row()
                .gap(8.0)
                .center()
                .h(28.0)
                .px(10.0)
                .radius(8.0)
                .fill(t.c.foreground)
                .child(text("Toggle sidebar").font(t.ty.xs).color(t.c.background))
                .child(Kbd::new("⌘B").tone(KbdTone::OnInverse).build(t)),
        )
        .child(Button::new("Save").build(t));
    let context = col().gap(20.0).center().child(hint).child(on_surfaces);

    page(t, "Kbd", "A keycap that draws modifier symbols on the cap height of the label, so a shortcut reads as one key.")
        .child(section(t, "Overview").child(specimen(t, overview)))
        .child(section(t, "In context").child(specimen(t, context)))
}
