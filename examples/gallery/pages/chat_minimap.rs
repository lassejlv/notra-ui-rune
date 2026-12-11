//! Gallery page: Chat Minimap.

use notra_ui::{ChatMinimap, ChatMinimapSide, ChatMinimapTurn, Theme, medium};
use rune::{El, Tx, col, row, text};

use crate::frame::{page, section, stage};
use crate::{Scene, State};

pub struct Demo {
    pub active: usize,
    pub hovered: Option<usize>,
    pub left_active: usize,
    pub left_hovered: Option<usize>,
    pub long_active: usize,
    pub long_hovered: Option<usize>,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { active: 2, hovered: None, left_active: 4, left_hovered: None, long_active: 17, long_hovered: None }
    }
}

pub const SCENES: &[Scene] = &[("chat_minimap_hover", |s| {
    s.page = "chat_minimap";
    s.chat_minimap.hovered = Some(4);
    s.chat_minimap.left_hovered = Some(1);
})];

const TURNS: [(&str, &str); 8] = [
    ("Draft the launch changelog", "Pull the merged PRs since v2.3 and group them by area."),
    ("Which PRs were breaking?", "Two: the auth middleware rename and the removed v1 webhooks."),
    ("Rewrite the intro", "Shorter, and lead with the new workflow builder."),
    ("Add a migration note", "Explain how to move from v1 webhooks to events, with one example."),
    ("Tone check", "Plain words, no hype. Keep the second person."),
    ("Translate to Danish", "Keep product names in English."),
    ("Schedule the post", "Tuesday 09:00 CET on the blog and in the newsletter."),
    ("Summarise for Slack", "Three bullets and a link to the full entry."),
];

fn turns(count: usize) -> Vec<ChatMinimapTurn> {
    (0..count)
        .map(|i| {
            let (title, description) = TURNS[i % TURNS.len()];
            ChatMinimapTurn::new(format!("turn-{i}"), title).description(description)
        })
        .collect()
}

/// The thread a rail sits beside: the current turn's title and text.
fn thread(t: &Theme, active: usize) -> El {
    let (title, description) = TURNS[active % TURNS.len()];
    col()
        .grow(1.0)
        .min_w(0.0)
        .gap(4.0)
        .child(text(format!("Turn {}", active + 1)).font(t.ty.xs).color(t.c.muted_foreground))
        .child(text(title).font(medium(t.ty.sm)).color(t.c.foreground))
        .child(text(description).font(t.ty.sm).color(t.c.muted_foreground).wrap())
}

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let d = &s.chat_minimap;
    let rail = ChatMinimap::new("map", turns(8))
        .active(d.active)
        .hovered(d.hovered)
        .nav(true)
        .on_hover(|s: &mut State, i, over| {
            let d = &mut s.chat_minimap;
            if over {
                d.hovered = Some(i);
            } else if d.hovered == Some(i) {
                d.hovered = None;
            }
        })
        .on_select(|s: &mut State, i, _: &mut Tx| s.chat_minimap.active = i)
        .build(t, layer);

    let left = ChatMinimap::new("map-left", turns(8))
        .side(ChatMinimapSide::Left)
        .active(d.left_active)
        .hovered(d.left_hovered)
        .on_hover(|s: &mut State, i, over| {
            let d = &mut s.chat_minimap;
            if over {
                d.left_hovered = Some(i);
            } else if d.left_hovered == Some(i) {
                d.left_hovered = None;
            }
        })
        .on_select(|s: &mut State, i, _: &mut Tx| s.chat_minimap.left_active = i)
        .build(t, layer);

    // A scroll spy lights every turn in view: here the current one and the two after it.
    let long = ChatMinimap::new("map-long", turns(50))
        .active_many(d.long_active..(d.long_active + 3).min(50))
        .hovered(d.long_hovered)
        .nav(true)
        .on_hover(|s: &mut State, i, over| {
            let d = &mut s.chat_minimap;
            if over {
                d.long_hovered = Some(i);
            } else if d.long_hovered == Some(i) {
                d.long_hovered = None;
            }
        })
        .on_select(|s: &mut State, i, _: &mut Tx| s.chat_minimap.long_active = i)
        .build(t, layer);

    page(t, "Chat Minimap", "A rail of lines that maps a conversation, one line per turn. Hover a line to preview its turn and press it to jump there.")
        .child(section(t, "Beside a thread").child(stage(t).child(row().w_full().gap(24.0).center_y().child(rail).child(thread(t, d.active)))))
        .child(section(t, "Left side").child(stage(t).child(row().w_full().gap(24.0).center_y().child(thread(t, d.left_active)).child(left))))
        .child(section(t, "Long thread").child(stage(t).child(row().w_full().gap(24.0).center_y().child(long).child(thread(t, d.long_active)))))
}
