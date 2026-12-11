//! Gallery page: Emoji Picker.

use notra_ui::{
    Button, ButtonSize, ButtonVariant, EmojiPicker, EmojiPickerChip, EmojiPickerPopover, EmojiPickerReactions,
    EmojiPickerStage, EmojiPickerState, EmojiPickerSuggestState, EmojiPickerSuggestions, Placement, Textarea, Theme,
    icons, medium,
};
use rune::{El, TextEdit, col, row, text};

use crate::frame::{caption, page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub picker: EmojiPickerState,
    pub picked: Option<String>,
    pub reactions: Vec<(String, u32, bool)>,
    pub stage: EmojiPickerStage,
    pub reaction_picker: EmojiPickerState,
    pub note: TextEdit,
    pub suggest: EmojiPickerSuggestState,
    pub field_picker: EmojiPickerState,
    pub field_open: bool,
}

impl Default for Demo {
    fn default() -> Self {
        Demo {
            picker: EmojiPickerState::default(),
            picked: None,
            reactions: vec![("🔥".into(), 3, true), ("🎉".into(), 1, false)],
            stage: EmojiPickerStage::Closed,
            reaction_picker: EmojiPickerState::default(),
            note: TextEdit::new(""),
            suggest: EmojiPickerSuggestState::default(),
            field_picker: EmojiPickerState::default(),
            field_open: false,
        }
    }
}

pub const SCENES: &[Scene] = &[
    ("emoji_picker_reactions", |s| {
        s.page = "emoji_picker";
        s.emoji_picker.stage = EmojiPickerStage::Pill;
    }),
    ("emoji_picker_reactions_full", |s| {
        s.page = "emoji_picker";
        s.emoji_picker.stage = EmojiPickerStage::Picker;
        s.emoji_picker.reaction_picker.reset();
    }),
    ("emoji_picker_suggestions", |s| {
        s.page = "emoji_picker";
        s.emoji_picker.note = TextEdit::new(":fi");
        s.emoji_picker.note.set_selection(3, 3);
        s.emoji_picker.note.focused = true;
    }),
    ("emoji_picker_popover", |s| {
        s.page = "emoji_picker";
        s.emoji_picker.field_open = true;
        s.emoji_picker.field_picker.reset();
    }),
];

const QUICK: &[(&str, &str)] = &[("❤️", "Heart"), ("🔥", "Fire"), ("👍", "Thumbs up"), ("👀", "Eyes")];

/// Adds the viewer's reaction, or takes it back.
fn react(reactions: &mut Vec<(String, u32, bool)>, emoji: &str) {
    match reactions.iter().position(|(e, _, _)| e == emoji) {
        Some(i) if reactions[i].2 => {
            reactions[i].1 -= 1;
            reactions[i].2 = false;
            if reactions[i].1 == 0 {
                reactions.remove(i);
            }
        }
        Some(i) => {
            reactions[i].1 += 1;
            reactions[i].2 = true;
        }
        None => reactions.push((emoji.to_owned(), 1, true)),
    }
}

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let d = &s.emoji_picker;

    let picker = EmojiPicker::new("emoji", &d.picker, |s: &mut State| &mut s.emoji_picker.picker)
        .on_select(|s: &mut State, emoji| s.emoji_picker.picked = Some(emoji.to_owned()))
        .build(t);
    let card = col().radius(16.0).fill(t.c.background).border(1.0, t.c.border).clip_rounded(16.0).child(picker);
    let picked = match &d.picked {
        Some(emoji) => format!("Picked {emoji}"),
        None => "Try “hand”, then “heart”.".to_owned(),
    };
    let overview = col().gap(12.0).center().child(card).child(text(picked).font(t.ty.sm).color(t.c.muted_foreground));

    // A message with its reactions, and the pill that adds one.
    let mut chips = row().gap(4.0).center_y();
    for (emoji, count, mine) in &d.reactions {
        let pressed = emoji.clone();
        chips = chips.child(
            EmojiPickerChip::new(emoji.clone(), *count)
                .pressed(*mine)
                .on_press(move |s: &mut State| react(&mut s.emoji_picker.reactions, &pressed))
                .build(t)
                .key(format!("chip-{emoji}")),
        );
    }
    let add = EmojiPickerReactions::new("react", QUICK.iter().copied(), &d.reaction_picker, |s: &mut State| {
        &mut s.emoji_picker.reaction_picker
    })
    .selected(d.reactions.iter().filter(|(_, _, mine)| *mine).map(|(e, _, _)| e.clone()))
    .stage(d.stage)
    .trigger(
        Button::icon_only(&icons::SMILE_PLUS, "Add reaction")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .on_press(|s: &mut State| {
                s.emoji_picker.stage = match s.emoji_picker.stage {
                    EmojiPickerStage::Closed => EmojiPickerStage::Pill,
                    _ => EmojiPickerStage::Closed,
                }
            })
            .build(t)
            .key("add-reaction"),
    )
    .on_select(|s: &mut State, emoji| {
        react(&mut s.emoji_picker.reactions, emoji);
        s.emoji_picker.stage = EmojiPickerStage::Closed;
    })
    .on_stage(|s: &mut State, stage| s.emoji_picker.stage = stage)
    .build(t, layer);
    let message = t.lifted(
        col()
            .w(384.0)
            .padding(16.0)
            .gap(4.0)
            .radius(12.0)
            .fill(t.c.card)
            .border(1.0, t.c.border)
            .child(text("Dominik").font(medium(t.ty.sm)).color(t.c.foreground))
            .child(
                text("The changelog for this week is ready for review.")
                    .font(t.ty.sm)
                    .color(t.c.muted_foreground)
                    .wrap(),
            )
            .child(chips.child(add).mt(8.0)),
    );

    // A text field with :shortcode: suggestions and a picker button.
    let note = Textarea::new(&d.note)
        .label("Note")
        .placeholder("Type : to add an emoji, like :tada:")
        .min_height(96.0)
        .on_edit(|s: &mut State| &mut s.emoji_picker.note)
        .on_key(|s: &mut State, ev, _| {
            let d = &mut s.emoji_picker;
            EmojiPickerSuggestions::handle_key(&mut d.note, &mut d.suggest, &mut d.field_picker, ev)
        })
        .on_change(|s: &mut State, _| {
            let d = &mut s.emoji_picker;
            EmojiPickerSuggestions::handle_change(&mut d.note, &mut d.suggest, &mut d.field_picker);
        })
        .build(t)
        .key("emoji-note");
    EmojiPickerSuggestions::new("emoji-suggest", "emoji-note", &d.note, &d.suggest, |s: &mut State| {
        (&mut s.emoji_picker.note, &mut s.emoji_picker.suggest)
    })
    .picker(&d.field_picker)
    .build(t, layer);
    let insert = EmojiPickerPopover::new(
        EmojiPicker::new("field-emoji", &d.field_picker, |s: &mut State| &mut s.emoji_picker.field_picker).on_select(
            |s: &mut State, emoji| {
                let d = &mut s.emoji_picker;
                d.note.insert(emoji);
                d.note.focused = true;
                d.field_open = false;
            },
        ),
    )
    .open(d.field_open)
    .placement(Placement::TopEnd)
    .trigger(
        Button::icon_only(&icons::SMILE, "Add emoji")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .on_press(|s: &mut State| {
                s.emoji_picker.field_open = !s.emoji_picker.field_open;
                if s.emoji_picker.field_open {
                    s.emoji_picker.field_picker.reset();
                }
            })
            .build(t)
            .key("add-emoji"),
    )
    .on_close(|s: &mut State| s.emoji_picker.field_open = false)
    .build(t, layer);
    let field = col()
        .w(384.0)
        .gap(8.0)
        .child(note)
        .child(row().w_full().center_y().justify_between().child(caption(t, "Return or Tab picks the highlighted emoji.")).child(insert));

    page(
        t,
        "Emoji Picker",
        "A searchable emoji grid with a picker popover, quick reactions and :shortcode: suggestions for text fields.",
    )
    .child(section(t, "Overview").child(specimen(t, overview)))
    .child(section(t, "Reactions").child(specimen(t, message)))
    .child(section(t, "In a text field").child(specimen(t, field)))
}
