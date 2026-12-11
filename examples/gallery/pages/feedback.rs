//! Gallery page: Feedback.

use notra_ui::{Feedback, FeedbackSentiment, Theme, medium};
use rune::{El, TextEdit, Tx, col, text};

use crate::frame::{caption, page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub draft: TextEdit,
    pub sentiment: Option<FeedbackSentiment>,
    pub sent: u32,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { draft: TextEdit::new(""), sentiment: None, sent: 0 }
    }
}

pub const SCENES: &[Scene] = &[("feedback_filled", |s| {
    s.page = "feedback";
    s.feedback.draft = TextEdit::new("The scheduled-post picker is exactly what I needed.");
    s.feedback.sentiment = Some(FeedbackSentiment::Happy);
})];

fn form(s: &State, t: &Theme) -> El {
    Feedback::new(&s.feedback.draft)
        .sentiment(s.feedback.sentiment)
        .on_edit(|s: &mut State| &mut s.feedback.draft)
        .on_sentiment(|s: &mut State, next| s.feedback.sentiment = next)
        .on_submit(|s: &mut State, _: &mut Tx| {
            s.feedback.sent += 1;
            s.feedback.draft.clear();
            s.feedback.sentiment = None;
        })
        .build(t)
}

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let popover = t.floating(col().w(448.0).radius(10.0)).child(form(s, t));
    let note = match s.feedback.sent {
        0 => "Nothing sent yet.".to_owned(),
        1 => "1 message sent.".to_owned(),
        n => format!("{n} messages sent."),
    };
    let card = t.lifted(
        col()
            .w(448.0)
            .radius(12.0)
            .fill(t.c.card)
            .border(1.0, t.c.border)
            .child(
                col()
                    .px(14.0)
                    .pt(12.0)
                    .pb(4.0)
                    .gap(2.0)
                    .child(text("Tell us what you think").font(medium(t.ty.sm)).color(t.c.foreground))
                    .child(text("We read every message.").font(t.ty.compact).color(t.c.muted_foreground)),
            )
            .child(form(s, t).key("card-form")),
    );
    page(t, "Feedback", "A message field, four optional faces and a send button that carries its shortcut.")
        .child(section(t, "Overview").child(specimen(t, col().gap(10.0).center().child(popover).child(caption(t, &note)))))
        .child(section(t, "In a card").child(specimen(t, card)))
}
