//! Feedback: a message field, four optional faces and a send button that carries its shortcut.

use std::rc::Rc;

use rune::{Color, El, Icon, TextEdit, Transition, Tx, TxHandler, el, icon, row};
use rune_headless::{self as headless, EditActs};

use super::button::{Button, ButtonSize};
use super::textarea::Textarea;
use crate::theme::{Theme, black, css, ease, out_spring, shadow};

/// How the person feels, from worst to best.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FeedbackSentiment {
    SadCrying,
    Sad,
    Happy,
    Excited,
}

impl FeedbackSentiment {
    /// All four, in the order the faces are drawn.
    pub const ALL: [FeedbackSentiment; 4] =
        [FeedbackSentiment::SadCrying, FeedbackSentiment::Sad, FeedbackSentiment::Happy, FeedbackSentiment::Excited];

    /// The name assistive technology reads for the face.
    pub fn label(self) -> &'static str {
        match self {
            FeedbackSentiment::SadCrying => "Very unhappy",
            FeedbackSentiment::Sad => "Unhappy",
            FeedbackSentiment::Happy => "Happy",
            FeedbackSentiment::Excited => "Excited",
        }
    }

    fn key(self) -> &'static str {
        match self {
            FeedbackSentiment::SadCrying => "face-sad-crying",
            FeedbackSentiment::Sad => "face-sad",
            FeedbackSentiment::Happy => "face-happy",
            FeedbackSentiment::Excited => "face-excited",
        }
    }

    fn ink(self, t: &Theme) -> Color {
        match self {
            FeedbackSentiment::SadCrying => t.c.destructive,
            FeedbackSentiment::Sad => t.c.warning,
            FeedbackSentiment::Happy => t.c.success,
            FeedbackSentiment::Excited => t.c.primary,
        }
    }

    fn face(self) -> &'static Icon {
        match self {
            FeedbackSentiment::SadCrying => &FACE_SAD_CRYING,
            FeedbackSentiment::Sad => &FACE_SAD,
            FeedbackSentiment::Happy => &FACE_HAPPY,
            FeedbackSentiment::Excited => &FACE_EXCITED,
        }
    }
}

macro_rules! face {
    ($NAME:ident, $name:literal, $features:literal) => {
        static $NAME: Icon = Icon {
            name: concat!("notra-feedback-", $name),
            view: 20.0,
            body: concat!(
                r#"<g fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><circle cx="10" cy="10" r="8.25"/>"#,
                $features,
                "</g>"
            ),
        };
    };
}

face!(
    FACE_SAD_CRYING,
    "sad-crying",
    r#"<path d="M5.9 7.7 8 6.8M14.1 7.7 12 6.8" stroke-width="1.4"/><circle cx="7.25" cy="9.1" r="0.95" fill="currentColor" stroke="none"/><circle cx="12.75" cy="9.1" r="0.95" fill="currentColor" stroke="none"/><path d="M7 14.6c.7-1.15 1.75-1.75 3-1.75s2.3.6 3 1.75"/><path d="M5.6 10.3c-.6.85-.85 1.4-.85 1.8a.85.85 0 0 0 1.7 0c0-.4-.25-.95-.85-1.8Z" fill="currentColor" stroke="none"/>"#
);
face!(
    FACE_SAD,
    "sad",
    r#"<circle cx="7.25" cy="8.4" r="0.95" fill="currentColor" stroke="none"/><circle cx="12.75" cy="8.4" r="0.95" fill="currentColor" stroke="none"/><path d="M7.1 13.9c.75-.85 1.7-1.3 2.9-1.3s2.15.45 2.9 1.3"/>"#
);
face!(
    FACE_HAPPY,
    "happy",
    r#"<circle cx="7.25" cy="8.4" r="0.95" fill="currentColor" stroke="none"/><circle cx="12.75" cy="8.4" r="0.95" fill="currentColor" stroke="none"/><path d="M6.9 12.1c.75 1.2 1.8 1.85 3.1 1.85s2.35-.65 3.1-1.85"/>"#
);
face!(
    FACE_EXCITED,
    "excited",
    r#"<path d="M6.1 9c.35-.9.75-1.35 1.15-1.35S8.05 8.1 8.4 9M11.6 9c.35-.9.75-1.35 1.15-1.35s.8.45 1.15 1.35"/><path d="M6.4 11.3h7.2c0 2.15-1.55 3.6-3.6 3.6s-3.6-1.45-3.6-3.6Z" fill="currentColor" stroke-linejoin="round"/>"#
);

type Pick = Box<dyn Fn(Option<FeedbackSentiment>) -> TxHandler>;

/// A feedback form with optional sentiment faces and a message box.
///
/// ```
/// use notra_ui::{Feedback, Theme};
/// use rune::TextEdit;
///
/// let t = Theme::notra(false);
/// let edit = TextEdit::new("");
/// let _el = Feedback::new(&edit).build(&t);
/// ```
#[must_use]
pub struct Feedback {
    edit: TextEdit,
    sentiment: Option<FeedbackSentiment>,
    sending: bool,
    placeholder: String,
    message_label: String,
    send_label: String,
    max_len: usize,
    edits: EditActs,
    pick: Option<Pick>,
    send: Option<TxHandler>,
}

impl Feedback {
    /// A feedback form over the app's draft. The app keeps the draft, the chosen face and
    /// whether a send is in flight.
    pub fn new(edit: &TextEdit) -> Feedback {
        Feedback {
            edit: edit.clone(),
            sentiment: None,
            sending: false,
            placeholder: "Ideas, bugs, anything…".into(),
            message_label: "Your feedback".into(),
            send_label: "Send feedback".into(),
            max_len: 4000,
            edits: EditActs::default(),
            pick: None,
            send: None,
        }
    }

    /// The face that is picked, if any.
    pub fn sentiment(mut self, sentiment: Option<FeedbackSentiment>) -> Self {
        self.sentiment = sentiment;
        self
    }

    /// A send is in flight: the form ignores input and the button shows its loading dots.
    pub fn sending(mut self, sending: bool) -> Self {
        self.sending = sending;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The send button's text.
    pub fn send_label(mut self, label: impl Into<String>) -> Self {
        self.send_label = label.into();
        self
    }

    /// The most characters the message takes: 4000 by default.
    pub fn max_len(mut self, max_len: usize) -> Self {
        self.max_len = max_len;
        self
    }

    /// Where the draft lives in the app's state.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static) -> Self {
        self.edits.edit(f);
        self
    }

    /// Called with the new choice when a face is pressed: `None` when the picked face is
    /// pressed again.
    pub fn on_sentiment<S: 'static>(mut self, f: impl Fn(&mut S, Option<FeedbackSentiment>) + 'static) -> Self {
        let f = Rc::new(f);
        self.pick = Some(Box::new(move |next| {
            let f = f.clone();
            TxHandler::new(move |s: &mut S, _: &mut Tx| f(s, next))
        }));
        self
    }

    /// Called by the send button and by ⌘ or Ctrl Return in the field, when the message isn't
    /// blank. Clear the draft and the face there once the message is on its way.
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        let key = f.clone();
        self.edits.submit(move |s: &mut S, tx: &mut Tx| key(s, tx));
        self.send = Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, tx)));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let can_send = !self.edit.text.trim().is_empty() && !self.sending;
        let mut edits = self.edits;
        let max_len = self.max_len;
        edits.visual(move |e| e.max_len(max_len));
        let field = Textarea::new(&self.edit)
            .label(self.message_label)
            .placeholder(self.placeholder)
            .min_height(112.0)
            .disabled(self.sending)
            .with_edits(edits)
            .build(t)
            .key("message");

        // A recessed pill of four faces with a raised tile under the picked one. The tile is there
        // only while a face is picked: it fades in where it is needed (150 ms), slides between
        // faces (200 ms) and fades out in place, as Notra's indicator does.
        let slot = self.sentiment.and_then(|s| FeedbackSentiment::ALL.iter().position(|o| *o == s));
        let mut faces =
            row().key("sentiment").role("group").label("How do you feel?").padding(3.0).gap(2.0).focus_group();
        faces = t.corner(t.recessed(faces), 12.0);
        if let Some(slot) = slot {
            faces = faces.child(
                el().key("indicator")
                    .absolute(3.0 + slot as f32 * 30.0, 3.0)
                    .size(28.0, 28.0)
                    .radius(6.0)
                    .fill(if t.dark { c.input.alpha(0.6) } else { c.background })
                    .box_shadow(shadow(1.0, 2.0, 0.0, black(0.05)))
                    .frame_motion(css(200.0, ease::OUT))
                    .transition(Transition::opacity())
                    .transition_motion(css(150.0, ease::OUT), css(200.0, ease::OUT))
                    .a11y_hidden(),
            );
        }
        let tint = css(150.0, ease::OUT);
        for option in FeedbackSentiment::ALL {
            let active = self.sentiment == Some(option);
            let ink = if active { option.ink(t) } else { c.muted_foreground };
            let mut face = el().size(18.0, 18.0);
            // The tint behind a picked face: the SVG's disc at 14%, fading over 200 ms.
            face = face.child(
                el().absolute(1.575, 1.575)
                    .size(14.85, 14.85)
                    .radius(7.425)
                    .fill(option.ink(t).alpha(0.14))
                    .opacity(if active { 1.0 } else { 0.0 })
                    .opacity_motion(css(200.0, ease::OUT)),
            );
            // The face's colour eases over 150 ms, picked or under the pointer.
            let mut glyph = icon(option.face(), 18.0).absolute(0.0, 0.0).color(ink).motion(out_spring(150.0));
            if !active {
                glyph = glyph.group_color(c.foreground);
            }
            let cell = el()
                .size(28.0, 28.0)
                .center()
                .radius(6.0)
                .hover_group_pointer()
                .hover_motion(tint, tint)
                .child(face.child(glyph));
            let cell = t.focus_ring(cell);
            let mut toggle = headless::Toggle::new(active, cell).label(option.label()).disabled(self.sending);
            if let Some(pick) = &self.pick {
                toggle = toggle.on_toggle_handler(pick(if active { None } else { Some(option) }));
            }
            faces = faces.child(toggle.build().key(option.key()));
        }

        let shortcut = if cfg!(target_os = "macos") { "⌘↵" } else { "Ctrl ↵" };
        let mut send = Button::new(self.send_label)
            .size(ButtonSize::Sm)
            .kbd(shortcut)
            .loading(self.sending)
            .disabled(!can_send && !self.sending)
            .build_with(t, self.send.filter(|_| can_send));
        send = send.key("send");

        rune::col()
            .w_full()
            .child(rune::col().w_full().px(6.0).pt(6.0).child(field))
            .child(row().w_full().padding(6.0).center_y().justify_between().gap(8.0).child(faces).child(send))
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Runtime, TextEdit, col};

    use crate::{Feedback, FeedbackSentiment, Theme};

    struct App {
        draft: TextEdit,
        sentiment: Option<FeedbackSentiment>,
        sent: Vec<(String, Option<FeedbackSentiment>)>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col().w_full().padding(12.0).child(
            Feedback::new(&s.draft)
                .sentiment(s.sentiment)
                .on_edit(|s: &mut App| &mut s.draft)
                .on_sentiment(|s: &mut App, next| s.sentiment = next)
                .on_submit(|s: &mut App, _| {
                    s.sent.push((s.draft.text.trim().to_owned(), s.sentiment));
                    s.draft.clear();
                    s.sentiment = None;
                })
                .build(&t),
        )
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..20 {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn a_face_toggles_and_send_delivers_the_message_with_it() {
        let app = App { draft: TextEdit::new("The new editor is great"), sentiment: None, sent: Vec::new() };
        let mut rt = Runtime::new(app, view, (480.0, 220.0), Env::new(false, 2.0));
        rt.frame(0.0);
        tap(&mut rt, "face-happy");
        assert_eq!(rt.state.sentiment, Some(FeedbackSentiment::Happy));
        tap(&mut rt, "face-happy");
        assert_eq!(rt.state.sentiment, None, "pressing the picked face clears it");
        tap(&mut rt, "face-excited");
        tap(&mut rt, "send");
        assert_eq!(rt.state.sent, [("The new editor is great".to_owned(), Some(FeedbackSentiment::Excited))]);
        assert!(rt.state.draft.text.is_empty());
    }

    #[test]
    fn the_tile_fades_in_where_it_is_needed_and_slides_between_faces() {
        let app = App { draft: TextEdit::new(""), sentiment: None, sent: Vec::new() };
        let mut rt = Runtime::new(app, view, (480.0, 220.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let curve = crate::ease::OUT;
        let press = |rt: &mut Runtime<App>, key: &str, frames: usize| {
            let (x, y) = rt.find(key).unwrap();
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            for _ in 0..frames {
                rt.frame(1.0 / 60.0);
            }
        };
        assert!(rt.find("indicator").is_none(), "no face is picked, so there is no tile");

        // From nothing: it appears under the face, fading in over 150 ms, without travelling.
        press(&mut rt, "face-happy", 3);
        let (tile, opacity) = rt.presented("indicator").unwrap();
        let happy = rt.presented("face-happy").unwrap().0;
        assert!((tile[0] - happy[0]).abs() < 0.01, "the tile starts under the picked face: {tile:?} vs {happy:?}");
        let want = curve.eval(50.0 / 150.0);
        assert!((opacity - want).abs() < 0.03, "50 ms in its opacity is {opacity}, expected {want}");
        for _ in 0..20 {
            rt.frame(1.0 / 60.0);
        }

        // Between faces: it slides, 200 ms on the ease-out.
        let to = rt.presented("face-sad-crying").unwrap().0[0];
        press(&mut rt, "face-sad-crying", 3);
        let x = rt.presented("indicator").unwrap().0[0];
        let got = (x - happy[0]) / (to - happy[0]);
        let want = curve.eval(50.0 / 200.0);
        assert!((got - want).abs() < 0.02, "50 ms in the tile is {got} of the way, Notra's curve says {want}");
        for _ in 0..20 {
            rt.frame(1.0 / 60.0);
        }

        // Unpicked: it fades out in place.
        press(&mut rt, "face-sad-crying", 3);
        let (tile, opacity) = rt.presented("indicator").unwrap();
        assert!((tile[0] - to).abs() < 0.01, "it stays put while it fades");
        assert!(opacity < 1.0 && opacity > 0.0);
        for _ in 0..20 {
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.find("indicator").is_none());
    }

    #[test]
    fn a_blank_message_cannot_be_sent() {
        let app = App { draft: TextEdit::new("   "), sentiment: None, sent: Vec::new() };
        let mut rt = Runtime::new(app, view, (480.0, 220.0), Env::new(false, 2.0));
        rt.frame(0.0);
        tap(&mut rt, "send");
        assert!(rt.state.sent.is_empty());
    }
}
