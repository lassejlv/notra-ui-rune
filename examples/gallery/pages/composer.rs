//! Gallery page: Composer.
//!
//! The first composer plays a whole conversation: send starts a reply that streams for a few
//! seconds, a message typed meanwhile is queued, and stop winds the reply down. The reply ends
//! through [`poll`], which the gallery's `AppSpec` has to call.

use notra_ui::{
    Button, ButtonSize, ButtonVariant, Composer, ComposerAddToChat, ComposerAttachment, ComposerNudge,
    ComposerQueueItem, ComposerQuote, ComposerState, Theme, icons,
};
use rune::{El, Pixels, TextEdit, Tx, col, text};

use crate::frame::{caption, page, section, stage};
use crate::{Scene, State};

/// Seconds a pretend reply streams for.
const REPLY_SECS: f64 = 4.0;
/// Seconds a stopped reply takes to wind down.
const STOP_SECS: f64 = 0.8;

const REPLY: &str = "Linear sync ships on Thursday. Issues you close in Linear show up in the next changelog draft, grouped by project, with the pull requests that closed them.";

pub struct File {
    pub id: u32,
    pub name: &'static str,
    pub meta: &'static str,
    pub pending: bool,
}

pub struct Demo {
    // The conversation in "Overview".
    pub draft: TextEdit,
    pub state: ComposerState,
    pub reply_until: Option<f64>,
    pub stop_until: Option<f64>,
    pub queue: Vec<(u32, String)>,
    pub sent: Vec<String>,
    pub next_id: u32,
    // "Queue and attachments".
    pub qa_draft: TextEdit,
    pub qa_queue: Vec<(u32, String)>,
    pub qa_files: Vec<File>,
    pub qa_image: bool,
    pub previewed: Option<&'static str>,
    pub picture: Pixels,
    // "Add to chat".
    pub chat_draft: TextEdit,
    pub quotes: Vec<(u32, String)>,
    pub selected: Option<String>,
    // "States": one draft per specimen.
    pub drafts: [TextEdit; 10],
    pub state_queue: Vec<(u32, String)>,
    pub replying: bool,
}

/// A small bar chart, so the image attachment has something to show without a file on disk.
fn picture(width: u32, height: u32) -> Pixels {
    const BARS: [f32; 7] = [0.52, 0.72, 0.56, 0.6, 0.63, 0.24, 0.86];
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let (u, v) = (x as f32 / width as f32, y as f32 / height as f32);
            // Seven bars standing on a baseline, the last one darker, on a near-white ground.
            let slot = ((u - 0.08) / 0.12).floor();
            let in_bar = (0.0..7.0).contains(&slot) && (u - 0.08) % 0.12 < 0.08;
            let top = if in_bar { 0.88 - BARS[slot as usize] * 0.7 } else { 1.0 };
            let g: u8 = if in_bar && (top..0.88).contains(&v) {
                if slot as usize == 6 { 96 } else { 198 }
            } else if (0.88..0.89).contains(&v) && (0.06..0.94).contains(&u) {
                170
            } else {
                250
            };
            rgba.extend_from_slice(&[g, g, g.saturating_add(4), 255]);
        }
    }
    Pixels::from_rgba(width, height, rgba)
}

impl Default for Demo {
    fn default() -> Self {
        let draft = |s: &str| TextEdit::new(s);
        Demo {
            draft: draft(""),
            state: ComposerState::Idle,
            reply_until: None,
            stop_until: None,
            queue: Vec::new(),
            sent: Vec::new(),
            next_id: 10,
            qa_draft: draft("What changed on Sunday?"),
            qa_queue: vec![
                (1, "Add a comparison table for the pricing page".into()),
                (2, "Keep the intro under 80 words".into()),
            ],
            qa_files: vec![File { id: 1, name: "linear-sync-changelog.pdf", meta: "PDF, 61.6 KB", pending: false }],
            qa_image: true,
            previewed: None,
            picture: picture(410, 240),
            chat_draft: draft(""),
            quotes: vec![(1, "Linear sync ships on Thursday".into())],
            selected: None,
            drafts: [
                draft(""),
                draft("Draft release notes for the October launch"),
                draft(""),
                draft(""),
                draft("Add a comparison table too"),
                draft("Now shorten it to a tweet"),
                draft("Summarize these files"),
                draft("Write a changelog entry"),
                draft(""),
                draft(""),
            ],
            state_queue: vec![(1, "Keep the intro under 80 words".into())],
            replying: true,
        }
    }
}

pub const SCENES: &[Scene] = &[
    ("composer_streaming", |s| {
        s.page = "composer";
        s.composer.state = ComposerState::Streaming;
        s.composer.sent = vec!["Draft release notes for the October launch".into()];
        s.composer.queue = vec![(11, "Keep the intro under 80 words".into())];
        s.composer.draft = TextEdit::new("Add a comparison table too");
    }),
    ("composer_selected", |s| {
        s.page = "composer";
        s.composer.selected = Some("Issues you close in Linear show up in the next changelog draft".into());
    }),
];

/// Ends the pretend reply in "Overview": the next queued message goes out, or the composer
/// returns to idle. True when something on screen changed.
pub fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    let d = &mut s.composer;
    let mut changed = false;
    if d.stop_until.is_some_and(|due| clock >= due) {
        d.stop_until = None;
        d.state = ComposerState::Idle;
        changed = true;
    }
    if d.reply_until.is_some_and(|due| clock >= due) {
        d.reply_until = None;
        if d.queue.is_empty() {
            d.state = ComposerState::Idle;
        } else {
            let (_, message) = d.queue.remove(0);
            d.sent.push(message);
            start_reply(d, tx);
        }
        changed = true;
    }
    changed
}

fn start_reply(d: &mut Demo, tx: &mut Tx) {
    d.state = ComposerState::Streaming;
    let due = tx.clock() + REPLY_SECS;
    d.reply_until = Some(due);
    tx.wake_at(due);
}

fn send(s: &mut State, tx: &mut Tx) {
    let d = &mut s.composer;
    let message = d.draft.text.trim().to_owned();
    if message.is_empty() {
        return;
    }
    d.draft.clear();
    if d.state == ComposerState::Streaming {
        d.next_id += 1;
        d.queue.push((d.next_id, message));
    } else {
        d.sent.push(message);
        start_reply(d, tx);
    }
}

fn stop(s: &mut State, tx: &mut Tx) {
    let d = &mut s.composer;
    d.reply_until = None;
    d.queue.clear();
    d.state = ComposerState::Stopping;
    let due = tx.clock() + STOP_SECS;
    d.stop_until = Some(due);
    tx.wake_at(due);
}

/// The model picker and the attach button every card composer on the page carries.
fn tools(composer: Composer, t: &Theme, disabled: bool) -> Composer {
    composer
        .tool(Composer::tool_button("Auto").trailing_icon(&icons::CHEVRON_DOWN).disabled(disabled).build(t))
        .trailing_tool(Composer::icon_tool_button(&icons::PLUS, "Attach files").disabled(disabled).build(t))
}

fn queue_items(queue: &[(u32, String)]) -> Vec<ComposerQueueItem> {
    queue.iter().map(|(id, message)| ComposerQueueItem::new(id.to_string(), message.clone())).collect()
}

fn id_of(id: &str) -> u32 {
    id.parse().unwrap_or(0)
}

fn upgrade(t: &Theme) -> El {
    Button::new("Upgrade").variant(ButtonVariant::Outline).size(ButtonSize::Xs).build(t)
}

/// A composer at the width Notra's demos use, under a title and a line about it.
fn state_block(t: &Theme, title: &str, note: &str, composer: El) -> El {
    col()
        .w(528.0)
        .gap(8.0)
        .child(
            col()
                .gap(2.0)
                .child(text(title.to_owned()).font(notra_ui::medium(t.ty.sm)).color(t.c.foreground))
                .child(text(note.to_owned()).font(t.ty.compact).color(t.c.muted_foreground).wrap()),
        )
        .child(composer)
}

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.composer;

    // Overview: a working conversation.
    let overview = tools(
        Composer::new(&d.draft)
            .state(d.state)
            .nudge((!d.queue.is_empty()).then(|| ComposerNudge::queue(queue_items(&d.queue))))
            .on_edit(|s: &mut State| &mut s.composer.draft)
            .on_send(send)
            .on_stop(stop)
            .on_queue_send(|s: &mut State, id: &str| {
                // Steering: the queued message goes out now, ahead of the reply.
                let d = &mut s.composer;
                if let Some(i) = d.queue.iter().position(|(q, _)| *q == id_of(id)) {
                    let (_, message) = d.queue.remove(i);
                    d.sent.push(message);
                }
            })
            .on_queue_edit(|s: &mut State, id: &str| {
                let d = &mut s.composer;
                if let Some(i) = d.queue.iter().position(|(q, _)| *q == id_of(id)) {
                    let (_, message) = d.queue.remove(i);
                    d.draft = TextEdit::new(message);
                    d.draft.focused = true;
                }
            })
            .on_queue_remove(|s: &mut State, id: &str| s.composer.queue.retain(|(q, _)| *q != id_of(id))),
        t,
        false,
    )
    .build(t)
    .key("overview");
    let status = match (d.state, d.sent.last()) {
        (ComposerState::Streaming, Some(last)) => format!("Replying to \u{201c}{last}\u{201d}..."),
        (ComposerState::Stopping, _) => "Stopping...".to_owned(),
        (_, Some(_)) => format!("{} sent. Send another, or type while a reply streams to queue one.", d.sent.len()),
        _ => "Send a message to start a reply, then type while it streams.".to_owned(),
    };
    let overview = col().w(528.0).gap(10.0).child(overview).child(caption(t, &status).key("overview-status"));

    // Queue and attachments.
    let mut attachments = Vec::new();
    if d.qa_image {
        attachments.push(ComposerAttachment::image("image", "Changelog page screenshot", &d.picture, 410.0, 240.0));
    }
    for f in &d.qa_files {
        attachments.push(ComposerAttachment::file(format!("file-{}", f.id), f.name).meta(f.meta).pending(f.pending));
    }
    let queue_demo = tools(
        Composer::new(&d.qa_draft)
            .nudge((!d.qa_queue.is_empty()).then(|| ComposerNudge::queue(queue_items(&d.qa_queue))))
            .attachments(attachments)
            .on_edit(|s: &mut State| &mut s.composer.qa_draft)
            .on_send(|s: &mut State, _: &mut Tx| {
                let d = &mut s.composer;
                d.qa_draft.clear();
                d.qa_files.clear();
                d.qa_image = false;
            })
            .on_queue_send(|s: &mut State, id: &str| s.composer.qa_queue.retain(|(q, _)| *q != id_of(id)))
            .on_queue_edit(|s: &mut State, id: &str| {
                let d = &mut s.composer;
                if let Some(i) = d.qa_queue.iter().position(|(q, _)| *q == id_of(id)) {
                    d.qa_draft = TextEdit::new(d.qa_queue.remove(i).1);
                }
            })
            .on_queue_remove(|s: &mut State, id: &str| s.composer.qa_queue.retain(|(q, _)| *q != id_of(id)))
            .on_remove_attachment(|s: &mut State, id: &str| {
                let d = &mut s.composer;
                if id == "image" {
                    d.qa_image = false;
                } else {
                    d.qa_files.retain(|f| format!("file-{}", f.id) != id);
                }
            })
            .on_preview_attachment(|s: &mut State, id: &str| {
                let d = &mut s.composer;
                d.previewed = d.qa_files.iter().find(|f| format!("file-{}", f.id) == id).map(|f| f.name);
            }),
        t,
        false,
    )
    .build(t)
    .key("queue-demo");
    let preview_note = match d.previewed {
        Some(name) => format!("Preview asked for {name}."),
        None => "Press the file card to preview it; hover the image to remove it.".to_owned(),
    };
    let queue_demo = col().w(528.0).gap(10.0).child(queue_demo).child(caption(t, &preview_note));

    // Add to chat.
    let reply = text(REPLY).key("reply").font(t.ty.sm.lh(24.0)).color(t.c.foreground).wrap().selectable(true);
    let selectable = ComposerAddToChat::new(reply)
        .selected(d.selected.as_deref())
        .on_select(|s: &mut State, picked: Option<String>| s.composer.selected = picked)
        .on_add(|s: &mut State, picked: &str, _: &mut Tx| {
            let d = &mut s.composer;
            d.next_id += 1;
            d.quotes.push((d.next_id, picked.to_owned()));
            d.selected = None;
            d.chat_draft.focused = true;
        })
        .build(t);
    let quote_composer = tools(
        Composer::new(&d.chat_draft)
            .placeholder(if d.quotes.is_empty() { "Send a message..." } else { "Ask about the quote..." })
            .quotes(d.quotes.iter().map(|(id, quote)| ComposerQuote::new(id.to_string(), quote.clone())))
            .on_edit(|s: &mut State| &mut s.composer.chat_draft)
            .on_send(|s: &mut State, _: &mut Tx| {
                s.composer.chat_draft.clear();
                s.composer.quotes.clear();
            })
            .on_remove_quote(|s: &mut State, id: &str| s.composer.quotes.retain(|(q, _)| *q != id_of(id))),
        t,
        false,
    )
    .build(t)
    .key("quote-demo");
    let add_to_chat = col()
        .w(528.0)
        .gap(16.0)
        .pt(28.0)
        .child(selectable)
        .child(quote_composer)
        .child(caption(t, "Select part of the reply, then press Add to chat."));

    // States: every state the composer goes through, each on a draft of its own.
    let base = |i: usize| {
        Composer::new(&d.drafts[i])
            .on_edit(move |s: &mut State| &mut s.composer.drafts[i])
            .on_send(move |s: &mut State, _: &mut Tx| s.composer.drafts[i].clear())
    };
    let nothing = |_: &mut State, _: &mut Tx| {};

    let empty = tools(base(0), t, false).build(t);
    let ready = tools(base(1), t, false).build(t);
    let streaming = tools(base(2).state(ComposerState::Streaming).on_stop(nothing), t, false).build(t);
    let stopping = tools(base(3).state(ComposerState::Stopping), t, false).build(t);
    let queued = tools(
        base(4)
            .state(ComposerState::Streaming)
            .working(false)
            .nudge((!d.state_queue.is_empty()).then(|| ComposerNudge::queue(queue_items(&d.state_queue))))
            .on_queue_send(|s: &mut State, id: &str| s.composer.state_queue.retain(|(q, _)| *q != id_of(id)))
            .on_queue_edit(|s: &mut State, id: &str| s.composer.state_queue.retain(|(q, _)| *q != id_of(id)))
            .on_queue_remove(|s: &mut State, id: &str| s.composer.state_queue.retain(|(q, _)| *q != id_of(id))),
        t,
        false,
    )
    .build(t);
    let waiting = tools(base(5).state(ComposerState::Waiting).on_cancel(nothing), t, true).build(t);
    let uploading = tools(
        base(6).attachments([
            ComposerAttachment::image("shot", "Launch screenshot", &d.picture, 160.0, 93.7).pending(true),
            ComposerAttachment::file("notes", "pricing-notes.pdf").meta("PDF, 1.2 MB"),
            ComposerAttachment::file("zip", "launch-screenshots.zip").meta("Uploading...").pending(true),
        ]),
        t,
        false,
    )
    .build(t);
    let notice = tools(
        base(7).nudge(Some(
            ComposerNudge::notice("2 chat messages left this month").icon(&icons::INFO, t.c.info).action(upgrade(t)),
        )),
        t,
        false,
    )
    .build(t);
    let limit = tools(
        base(8).state(ComposerState::Blocked).nudge(Some(
            ComposerNudge::notice("You used all chat messages").icon(&icons::TRIANGLE_ALERT, t.c.warning).action(upgrade(t)),
        )),
        t,
        false,
    )
    .build(t);
    let flat = base(9)
        .flat(true)
        .placeholder("Write a reply...")
        .nudge(d.replying.then(|| {
            ComposerNudge::notice("Replying to Dominik").action(
                Composer::icon_tool_button(&icons::X, "Stop replying to Dominik")
                    .size(ButtonSize::Xs)
                    .on_press(|s: &mut State| s.composer.replying = false)
                    .build(t),
            )
        }))
        .build(t);

    let states = col()
        .gap(28.0)
        .child(state_block(t, "Empty", "Nothing to send yet, so the send button is muted.", empty).key("state-empty"))
        .child(state_block(t, "Ready", "Text in the input turns send on.", ready).key("state-ready"))
        .child(
            state_block(t, "Streaming", "An empty composer turns send into stop, and a light runs round the card.", streaming)
                .key("state-streaming"),
        )
        .child(
            state_block(t, "Stopping", "Stop was pressed and the reply is winding down.", stopping).key("state-stopping"),
        )
        .child(
            state_block(t, "Queued", "Typing while a reply streams queues the message as a row above the input.", queued)
                .key("state-queued"),
        )
        .child(
            state_block(t, "Waiting to send", "The message waits for the reply to finish. The input is locked and send cancels it.", waiting)
                .key("state-waiting"),
        )
        .child(
            state_block(t, "Uploading", "Send waits until every upload is done.", uploading).key("state-uploading"),
        )
        .child(state_block(t, "Notice", "A line and an action above the card.", notice).key("state-notice"))
        .child(
            state_block(t, "Limit reached", "Sending is blocked until the limit resets or the plan changes.", limit)
                .key("state-limit"),
        )
        .child(
            state_block(t, "Flat reply", "A pill for inline composers. It shows a tray only while there is a nudge.", flat)
                .key("state-flat"),
        );

    page(t, "Composer", "The chat composer from the Notra dashboard, a dualtone input card.")
        .child(section(t, "Overview").child(stage(t).center().child(overview)))
        .child(section(t, "Queue and attachments").child(stage(t).center().child(queue_demo)))
        .child(section(t, "Add to chat").child(stage(t).center().child(add_to_chat)))
        .child(section(t, "States").child(stage(t).center().child(states)))
}
