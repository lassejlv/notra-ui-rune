//! The page chrome every gallery page shares: a title, sections and the framed specimens the
//! components sit in.

#![allow(dead_code)] // pages pick the helpers they need

use notra_ui::{Theme, medium, mix};
use rune::{El, col, row, text};

/// A page: its title and one line about it, with sections below.
pub fn page(t: &Theme, title: &str, description: &str) -> El {
    col().key("page").w_full().gap(28.0).padding(32.0).child(
        col()
            .gap(6.0)
            .child(text(title.to_owned()).key("page-title").font(medium(t.ty.xl2)).color(t.c.foreground))
            .child(
                text(description.to_owned())
                    .key("page-description")
                    .font(t.ty.sm)
                    .color(t.c.muted_foreground)
                    .wrap()
                    .max_w(620.0),
            ),
    )
}

/// A named group of specimens.
pub fn section(t: &Theme, title: &str) -> El {
    col().w_full().gap(10.0).child(text(title.to_owned()).font(medium(t.ty.sm)).color(t.c.foreground))
}

/// A framed stage with `content` centred in it.
pub fn specimen(t: &Theme, content: El) -> El {
    stage(t).center().child(content)
}

/// A framed stage that lays its children out in a wrapping row.
pub fn specimen_row(t: &Theme) -> El {
    stage(t).child(row().gap(12.0).center().flex_wrap().w_full())
}

/// The empty frame: fill it with `.child(..)`.
pub fn stage(t: &Theme) -> El {
    let fill = if t.dark { mix(t.c.background, t.c.foreground, 0.02) } else { mix(t.c.background, t.c.muted, 0.5) };
    row().w_full().min_h(96.0).padding(24.0).radius(14.0).fill(fill).border(1.0, t.c.border)
}

/// A muted caption under or beside a specimen.
pub fn caption(t: &Theme, s: &str) -> El {
    text(s.to_owned()).font(t.ty.xs).color(t.c.muted_foreground)
}
